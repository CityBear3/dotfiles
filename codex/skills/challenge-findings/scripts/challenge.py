"""Check saved assessment records offline. Never start or resume an agent."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

REFERENCES = Path(__file__).resolve().parents[1] / "references"
SCHEMA = REFERENCES / "result.json"
COMMAND = ["codex", "exec", "--sandbox", "read-only", "--model", "gpt-6.3-astra",
           "--effort", "xhigh", "-c", 'approval_policy="never"',
           "-c", "features.multi_agent=false", "-c", "features.multi_agent_v2=false",
           "-c", "features.memories=false", "--web-search", "disabled", "--json",
           "--output-schema", str(SCHEMA), "-"]


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def unique(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs), "duplicate JSON field")
    return obj


def parse(data):
    return json.loads(data, object_pairs_hook=unique)


def read(path):
    require(not path.is_symlink() and path.is_file(), "expected regular evidence file")
    return path.read_bytes()


def text(value):
    return isinstance(value, str) and bool(value.strip())


def check_events(path, thread):
    events = [parse(line) for line in read(path).splitlines()]
    require(len(events) >= 4 and all(isinstance(e, dict) for e in events), "incomplete events")
    require(events[0].get("type") == "thread.started" and events[0].get("thread_id") == thread,
            "thread mismatch")
    require(events[1].get("type") == "turn.started" and events[-1].get("type") == "turn.completed",
            "expected one completed turn")
    answers = []
    for event in events[2:-1]:
        require(event["type"] in ("item.started", "item.updated", "item.completed"),
                "unexpected event or failed turn")
        item = event["item"]
        require(item["type"] not in ("collab_tool_call", "web_search", "file_change"),
                "prohibited activity")
        if item["type"] == "agent_message" and event["type"] == "item.completed":
            if item.get("phase") != "commentary":
                require(item.get("phase", "final_answer") == "final_answer", "invalid response phase")
                answers.append(parse(item["text"]))
    require(len(answers) == 1, "expected one final answer")
    return answers[0]


def check_attempt(directory, finding, cwd, target, threads, schema, previous):
    key = finding["id"]
    run = parse(read(directory / "run.json"))
    require((run["id"], run["target"], run["cwd"]) == (key, target, cwd), "wrong launch context")
    require(run["argv"] == COMMAND and type(run["exit_code"]) is int and run["exit_code"] == 0,
            "unexpected command or unsuccessful exit")
    thread = run["thread_id"]
    require(text(thread) and thread.strip() == thread and thread not in threads, "missing or reused thread")
    threads.add(thread)

    data = read(directory / "input.txt")
    require(hashlib.sha256(data).hexdigest() == run["input_sha256"], "input hash mismatch")
    prefix = read(REFERENCES / "assessor.md")
    require(data.startswith(prefix), "wrong instructions")
    payload = parse(data[len(prefix):])
    require(payload.keys() == {"id", "target", "finding", "evidence"}
            and payload["id"] == key and payload["target"] == target
            and payload["finding"] == finding["finding"], "wrong finding or revision")
    require(text(payload["evidence"]) and payload["evidence"] != previous, "missing fresh evidence")

    result = check_events(directory / "events.jsonl", thread)
    require(result.keys() == set(schema["required"]) and
            all(isinstance(v, str) and (k == "missing" or v.strip()) for k, v in result.items()),
            "invalid assessment fields")
    require((result["id"], result["target"]) == (key, target), "wrong result identity")
    verdict = result["verdict"]
    require(verdict in schema["properties"]["verdict"]["enum"], "invalid verdict")
    require(text(result["missing"]) == (verdict == "needs_evidence"), "inconsistent missing evidence")
    return verdict, payload["evidence"]


def check(batch, cwd, target):
    require(batch.resolve(strict=True) == batch and batch.is_dir(), "invalid evidence directory")
    require(Path(cwd).resolve(strict=True) == Path(cwd) and Path(cwd).is_dir() and text(target),
            "expected a canonical working directory and target")
    schema = parse(read(SCHEMA))
    findings = parse(read(batch / "findings.json"))
    require(isinstance(findings, list), "expected original finding list")
    threads, results = set(), {}
    for finding in findings:
        key = finding["id"]
        require(finding.keys() == {"id", "finding"} and text(finding["finding"])
                and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,127}", key)
                and key not in results, "invalid or duplicate finding")
        folder = batch / key
        require(not folder.is_symlink() and folder.is_dir(), f"{key}: missing assessment")
        attempts = sorted(folder.iterdir(), key=lambda p: int(p.name))
        verdict, previous = "needs_evidence", None
        for number, directory in enumerate(attempts, 1):
            require(directory.name == str(number) and directory.is_dir() and not directory.is_symlink()
                    and verdict == "needs_evidence", f"{key}: invalid attempt history")
            verdict, previous = check_attempt(directory, finding, cwd, target, threads, schema, previous)
        require(verdict != "needs_evidence", f"{key}: needs_evidence")
        results[key] = verdict
    require({p.name for p in batch.iterdir()} == set(results) | {"findings.json"},
            "unexpected assessment or missing original")
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=["check"])
    parser.add_argument("batch", type=Path)
    parser.add_argument("--cwd", required=True)
    parser.add_argument("--target", required=True)
    args = parser.parse_args()
    try:
        results = check(args.batch.absolute(), args.cwd, args.target)
    except (OSError, ValueError, KeyError, AttributeError, TypeError, RecursionError) as exc:
        reason = str(exc) if type(exc) is ValueError else "invalid or unreadable record"
        print("BLOCKED:", reason, file=sys.stderr)
        return 2
    print(json.dumps(results, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
