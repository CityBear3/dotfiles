"""Offline checks on stored evidence only. No real or simulated Codex process."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SKILL = Path(__file__).resolve().parents[1] / "skills/challenge-findings"
SCRIPT = SKILL / "scripts/challenge.py"
REFERENCES = SKILL / "references"
ARGV = [
    "codex", "exec", "--sandbox", "read-only", "--model", "gpt-6.3-astra", "--effort", "xhigh",
    "-c", 'approval_policy="never"', "--disable", "multi_agent", "--disable", "multi_agent_v2",
    "--disable", "memories", "--no-subagents", "--no-read-memories", "--web-search", "disabled",
    "--output-schema", str(REFERENCES / "result.json"), "--json", "-",
]
TARGET = "base=abc head=def snapshot=123"
CWD = "/private/tmp/checkout"
EVENTS = [
    {"type": "thread.started", "thread_id": "t1"},
    {"type": "turn.started"},
    {"type": "item.completed", "item": {"type": "agent_message", "id": "item_3", "text": ""}},
    {"type": "turn.completed"},
]


class Challenge(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.directory = Path(tmp.name)
        self.index = dict(target=TARGET, cwd=CWD, prior_threads=[], findings=[])

    def finding(self, name):
        finding = dict(id=name, source="review/01.md#1", claim="Missing preferences", attempts=[])
        self.index["findings"].append(finding)
        return finding

    def attempt(self, finding, thread, verdict, observations):
        number = len(finding["attempts"]) + 1
        base = self.directory / f"{finding['id']}.{number}"
        assessor = (REFERENCES / "assessor.md").read_bytes()
        body = dict(target=TARGET, cwd=CWD, id=finding["id"], source=finding["source"],
                    claim=finding["claim"], observations=observations)
        stdin = assessor + b"\n" + json.dumps(body).encode()
        Path(str(base) + ".input").write_bytes(stdin)
        result = dict(id=finding["id"], target=TARGET, problem=verdict,
                      cause="refuted: stored bytes intact", remedy="inspect path before changing writes",
                      evidence="settings.py:12 reads cwd", counterexample="same cwd retained state",
                      missing="compare paths" if verdict == "needs_evidence" else "")
        events = json.loads(json.dumps(EVENTS))
        events[0]["thread_id"] = thread
        events[2]["item"]["text"] = json.dumps(result)
        Path(str(base) + ".jsonl").write_text("".join(json.dumps(e) + "\n" for e in events))
        attempt = dict(target=TARGET, cwd=CWD, argv=list(ARGV), exit=0, thread=thread,
                       sha256=hashlib.sha256(stdin).hexdigest())
        finding["attempts"].append(attempt)
        return attempt

    def check(self, expected, *, target=TARGET, cwd=CWD):
        (self.directory / "index.json").write_text(json.dumps(self.index))
        result = subprocess.run(
            [sys.executable, "-I", SCRIPT, "check", self.directory, "--target", target, "--cwd", cwd],
            capture_output=True, text=True, timeout=5,
        )
        self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
        if expected:
            self.assertIn("BLOCKED", result.stderr)
        else:
            return json.loads(result.stdout)

    def test_zero_recorded_findings(self):
        self.assertEqual(self.check(0), {})

    def test_reject_coherent_evidence_from_another_target_or_directory(self):
        for count in (0, 1):
            if count:
                self.attempt(self.finding("E-01"), "t1", "supported", ["observed"])
            with self.subTest(findings=count):
                self.assertEqual(len(self.check(0)), count)
                self.check(2, target="base=abc head=def snapshot=456")
                self.check(2, cwd="/private/tmp/other")

    def test_mixed_findings_and_fresh_reassessment(self):
        first = self.finding("E-01")
        self.attempt(first, "t1", "needs_evidence", ["symptom reproduced"])
        self.attempt(first, "t2", "supported", ["symptom reproduced", "paths differ"])
        self.attempt(self.finding("R-02"), "t3", "refuted", ["unchanged path"])
        self.assertEqual(self.check(0), {"E-01": "supported", "R-02": "refuted"})

    def test_single_result_retains_symptom_when_cause_refuted(self):
        self.attempt(self.finding("E-01"), "t1", "supported", ["path differs"])
        self.assertEqual(self.check(0), {"E-01": "supported"})

    def test_missing_or_duplicate_finding(self):
        self.attempt(self.finding("E-01"), "t1", "supported", ["path differs"])
        self.finding("R-02")
        self.check(2)
        self.index["findings"][1] = self.index["findings"][0]
        self.check(2)

    def test_reject_launch_or_input_mismatch(self):
        finding = self.finding("E-01")
        attempt = self.attempt(finding, "t1", "supported", ["observed"])
        for change in (dict(target="other"), dict(cwd="/tmp"), dict(exit=1), dict(exit=False),
                       dict(thread="t2"), dict(sha256="bogus"), dict(argv=["wrapper"] + ARGV),
                       dict(argv=ARGV[:-2] + ["resume", "t1", "-"]), dict(argv=ARGV[:-5])):
            with self.subTest(change=change):
                finding["attempts"] = [dict(attempt, **change)]
                self.check(2)
        finding["attempts"] = [attempt]
        path = self.directory / "E-01.1.input"
        data = path.read_bytes()
        path.write_bytes(data + b" ")
        self.check(2)
        for original in (b"E-01", TARGET.encode(), CWD.encode(), b"review/01.md", b"preferences"):
            with self.subTest(original=original):
                changed = data.replace(original, b"other")
                path.write_bytes(changed)
                attempt["sha256"] = hashlib.sha256(changed).hexdigest()
                self.check(2)

    def test_reject_missing_results_incomplete_or_abnormal_completion(self):
        self.attempt(self.finding("E-01"), "t1", "supported", ["observed"])
        path = self.directory / "E-01.1.jsonl"
        lines = path.read_bytes().splitlines(keepends=True)
        path.unlink()
        self.check(2)
        for bad in (lines[:-1], lines[1:], lines[:2] + lines[-1:], lines + lines,
                    lines[:2] + [b'{"type":"error"}\n'] + lines[2:],
                    lines[:-1] + [b'{"type":"turn.failed"}']):
            with self.subTest(events=bad):
                path.write_bytes(b"".join(bad))
                self.check(2)

    def test_reject_misbound_or_incomplete_result(self):
        self.attempt(self.finding("E-01"), "t1", "supported", ["observed"])
        path = self.directory / "E-01.1.jsonl"
        events = [json.loads(line) for line in path.read_bytes().splitlines()]
        result = json.loads(events[2]["item"]["text"])
        for change in (dict(id="other"), dict(target="other"), dict(problem="unknown"),
                       dict(missing="more data"), dict(evidence=" "), dict(cause=False),
                       dict(extra="field"), dict(remedy=None), dict(counterexample="")):
            with self.subTest(change=change):
                events[2]["item"]["text"] = json.dumps(dict(result, **change))
                path.write_text("".join(json.dumps(e) + "\n" for e in events))
                self.check(2)

    def test_reject_reused_threads_within_and_across_phases(self):
        self.attempt(self.finding("R-01"), "t1", "supported", ["observed"])
        self.index["prior_threads"] = ["t1"]
        self.check(2)
        self.index["prior_threads"] = []
        self.attempt(self.finding("R-02"), "t1", "refuted", ["counterexample"])
        self.check(2)

    def test_reassessment_requires_new_observation_and_thread(self):
        finding = self.finding("E-01")
        self.attempt(finding, "t1", "needs_evidence", ["observed"])
        self.check(2)
        self.attempt(finding, "t1", "supported", ["observed", "new"])
        self.check(2)
        finding["attempts"].pop()
        self.attempt(finding, "t2", "supported", ["observed"])
        self.check(2)

    def test_missing_attempt(self):
        self.finding("E-01")
        self.check(2)


if __name__ == "__main__":
    unittest.main()
