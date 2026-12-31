"""Check saved assessment evidence offline. Never start a process."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys


REFERENCES = Path(__file__).resolve().parents[1] / "references"


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def unique(pairs):
    values = dict(pairs)
    require(len(pairs) == len(values), "duplicate JSON key")
    return values


def parse(raw):
    return json.loads(raw, object_pairs_hook=unique)


def nonempty(value):
    return isinstance(value, str) and value.strip() and value.isprintable()


def check_launch(attempt, target, cwd, threads):
    expected = [
        "codex", "exec", "--sandbox", "read-only", "--model", "gpt-6.3-astra", "--effort", "xhigh",
        "-c", 'approval_policy="never"', "--disable", "multi_agent", "--disable", "multi_agent_v2",
        "--disable", "memories", "--no-subagents", "--no-read-memories", "--web-search", "disabled",
        "--output-schema", str(REFERENCES / "result.json"), "--json", "-",
    ]
    require(attempt.keys() == {"target", "cwd", "argv", "exit", "thread", "sha256"}, "bad attempt")
    require(attempt["target"] == target and attempt["cwd"] == cwd, "wrong launch context")
    require(attempt["argv"] == expected, "wrong invocation")
    require(type(attempt["exit"]) is int and attempt["exit"] == 0, "failed invocation")
    thread = attempt["thread"]
    require(nonempty(thread) and thread not in threads, "missing or reused thread")
    threads.add(thread)


def check_input(raw, attempt, finding, previous):
    require(hashlib.sha256(raw).hexdigest() == attempt["sha256"], "input hash mismatch")
    prefix = (REFERENCES / "assessor.md").read_bytes() + b"\n"
    require(raw.startswith(prefix), "wrong assessor instructions")
    request = parse(raw[len(prefix):])
    expected = {key: finding[key] for key in ("id", "source", "claim")}
    observations = request["observations"]
    expected.update(target=attempt["target"], cwd=attempt["cwd"], observations=observations)
    require(request == expected, "wrong assessment input")
    require(isinstance(observations, list) and all(nonempty(v) for v in observations),
            "bad observations")
    require(observations[:len(previous)] == previous and len(observations) > len(previous)
            and len(set(observations)) == len(observations), "missing fresh evidence")
    return observations


def check_events(raw, attempt, name):
    events = [parse(line) for line in raw.splitlines()]
    require([event["type"] for event in events] == [
        "thread.started", "turn.started", "item.completed", "turn.completed"
    ], "missing or ambiguous completion")
    require(events[0]["thread_id"] == attempt["thread"], "wrong thread")
    item = events[2]["item"]
    require(item["type"] == "agent_message", "missing final message")
    result = parse(item["text"])
    schema = parse((REFERENCES / "result.json").read_bytes())
    require(result.keys() == set(schema["required"]), "wrong result fields")
    for key, value in result.items():
        require(isinstance(value, str) and (key == "missing" or value.strip()), "empty result")
    require(result["id"] == name and result["target"] == attempt["target"], "wrong result")
    verdict = result["problem"]
    require(verdict in schema["properties"]["problem"]["enum"], "wrong verdict")
    require(bool(result["missing"].strip()) == (verdict == "needs_evidence"), "unresolved gap")
    return verdict


def check(directory, target, cwd):
    index = parse((directory / "index.json").read_bytes())
    require(index.keys() == {"target", "cwd", "findings", "prior_threads"}, "bad index")
    require(nonempty(target) and index["target"] == target, "target mismatch")
    require(Path(cwd).is_absolute() and index["cwd"] == cwd, "cwd mismatch")
    prior = index["prior_threads"]
    require(isinstance(prior, list) and all(nonempty(t) for t in prior), "invalid history")
    threads = set(prior)
    require(len(threads) == len(prior), "reused prior thread")
    findings = index["findings"]
    require(isinstance(findings, list), "missing inventory")
    results = {}
    for finding in findings:
        require(finding.keys() == {"id", "source", "claim", "attempts"}, "bad finding")
        name = finding["id"]
        require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,127}", name), "bad id")
        require(name not in results, "duplicate id")
        require(nonempty(finding["source"]) and nonempty(finding["claim"]), "missing finding")
        attempts = finding["attempts"]
        require(isinstance(attempts, list) and attempts, f"{name}: no assessment")
        observations = []
        for number, attempt in enumerate(attempts, 1):
            stem = f"{name}.{number}"
            check_launch(attempt, target, cwd, threads)
            raw = (directory / f"{stem}.input").read_bytes()
            observations = check_input(raw, attempt, finding, observations)
            events = (directory / f"{stem}.jsonl").read_bytes()
            results[name] = check_events(events, attempt, name)
        require(results[name] != "needs_evidence", f"{name}: needs evidence")
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=["check"])
    parser.add_argument("directory", type=Path)
    parser.add_argument("--target", required=True)
    parser.add_argument("--cwd", required=True)
    args = parser.parse_args()
    try:
        results = check(args.directory, args.target, args.cwd)
    except ValueError as error:
        print(f"BLOCKED: {error}", file=sys.stderr)
        return 2
    except (OSError, KeyError, TypeError, AttributeError, RecursionError):
        print("BLOCKED: unreadable or malformed evidence", file=sys.stderr)
        return 2
    print(json.dumps(results, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
