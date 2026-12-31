"""Offline evidence checks. No Codex process or imitation of one is needed."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SKILL = Path(__file__).resolve().parents[1] / "skills/challenge-findings"
CHECK = SKILL / "scripts/challenge.py"
TARGET = "base..head+dirty:abc"
INVOCATION = ["codex", "exec", "--sandbox", "read-only", "--model", "gpt-6.3-astra",
              "--effort", "xhigh", "-c", 'approval_policy="never"',
              "-c", "features.multi_agent=false", "-c", "features.multi_agent_v2=false",
              "-c", "features.memories=false", "--web-search", "disabled", "--json",
              "--output-schema", str(SKILL / "references/result.json"), "-"]


class AssessmentRecords(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.batch = Path(tmp.name).resolve()
        self.cwd = str(self.batch)
        self.findings = [{"id": "R1", "finding": "Wrong read path"},
                         {"id": "R2", "finding": "Duplicate path report"}]
        self.index = self.batch / "findings.json"
        self.index.write_text(json.dumps(self.findings))
        self.attempt("R1", "t1", "supported")
        self.attempt("R2", "t2", "refuted")

    def attempt(self, key, thread, verdict, number=1):
        directory = self.batch / key / str(number)
        directory.mkdir(parents=True, exist_ok=True)
        finding = next(f for f in self.findings if f["id"] == key)
        payload = dict(finding, target=TARGET, evidence="path observation " + str(number))
        prompt = (SKILL / "references/assessor.md").read_bytes() + json.dumps(payload).encode()
        (directory / "input.txt").write_bytes(prompt)
        record = dict(id=key, target=TARGET, cwd=self.cwd, argv=INVOCATION,
                      input_sha256=hashlib.sha256(prompt).hexdigest(), exit_code=0, thread_id=thread)
        (directory / "run.json").write_text(json.dumps(record))
        result = dict(id=key, target=TARGET, verdict=verdict, evidence="file exists",
                      counterevidence="lookup differs", missing="trace" if verdict == "needs_evidence" else "",
                      cause="save succeeded", remedy="align paths")
        events = [{"type": "thread.started", "thread_id": thread}, {"type": "turn.started"},
                  {"type": "item.completed", "item": {"type": "agent_message", "phase": "final_answer",
                                                       "text": json.dumps(result)}},
                  {"type": "turn.completed"}]
        (directory / "events.jsonl").write_text("".join(json.dumps(e) + "\n" for e in events))

    def check(self):
        result = subprocess.run(
            [sys.executable, "-I", CHECK, "check", self.batch, "--cwd", self.cwd, "--target", TARGET],
            capture_output=True, text=True, timeout=10)
        if result.returncode == 2:
            self.assertIn("BLOCKED", result.stderr)
        return result

    def test_all_original_findings_have_independent_results(self):
        result = self.check()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout), {"R1": "supported", "R2": "refuted"})

    def test_no_findings_needs_no_threads(self):
        empty = self.batch / "empty"
        empty.mkdir()
        (empty / "findings.json").write_text("[]")
        self.batch = empty
        self.assertEqual(self.check().returncode, 0)

    def test_missing_assessment_and_unlisted_assessment_block(self):
        (self.batch / "R2").rename(self.batch / "R3")
        self.assertEqual(self.check().returncode, 2)
        self.index.write_text(json.dumps(self.findings[:1]))
        self.assertEqual(self.check().returncode, 2)

    def test_reused_thread_is_not_independent(self):
        self.attempt("R2", "t1", "refuted")
        self.assertEqual(self.check().returncode, 2)

    def test_index_must_preserve_unique_original_ids(self):
        self.index.write_text(json.dumps(self.findings + [self.findings[0]]))
        self.assertEqual(self.check().returncode, 2)

    def test_commentary_is_not_a_final_assessment(self):
        path = self.batch / "R1/1/events.jsonl"
        lines = path.read_text().splitlines()
        commentary = lines[2].replace("final_answer", "commentary")
        path.write_text("\n".join(lines[:2] + [commentary] + lines[2:]))
        self.assertEqual(self.check().returncode, 0)
        path.write_text("\n".join(lines[:2] + [commentary, lines[-1]]))
        self.assertEqual(self.check().returncode, 2)

    def test_needs_evidence_only_resolves_in_fresh_session(self):
        self.attempt("R1", "t1", "needs_evidence")
        self.assertEqual(self.check().returncode, 2)
        self.attempt("R1", "t1", "supported", 2)
        self.assertEqual(self.check().returncode, 2)
        self.attempt("R1", "fresh", "supported", 2)
        self.assertEqual(self.check().returncode, 0)

    def test_wrong_launch_context_or_unrestricted_command_blocks(self):
        path = self.batch / "R2/1/run.json"
        run = json.loads(path.read_text())
        for delta in [dict(cwd="/"), dict(target="old"), dict(thread_id="wrong"),
                      dict(argv=INVOCATION + ["resume"]), dict(exit_code=1), dict(exit_code=False),
                      dict(input_sha256="wrong"), dict(id="R1")]:
            with self.subTest(delta=delta):
                path.write_text(json.dumps(dict(run, **delta)))
                self.assertEqual(self.check().returncode, 2)

    def test_tampered_prompt_blocks_even_when_rehashed(self):
        attempt = self.batch / "R1/1"
        path = attempt / "input.txt"
        data = path.read_bytes().replace(b"Wrong read path", b"Different claim")
        path.write_bytes(data)
        self.assertEqual(self.check().returncode, 2)
        record = attempt / "run.json"
        run = json.loads(record.read_text())
        record.write_text(json.dumps(dict(run, input_sha256=hashlib.sha256(data).hexdigest())))
        self.assertEqual(self.check().returncode, 2)

    def test_rejects_partial_failed_or_replayed_turn(self):
        path = self.batch / "R1/1/events.jsonl"
        events = path.read_text().splitlines()
        for lines in [events[:-1], events + events, events[1:], events[::-1],
                      events[:-1] + ['{"type":"turn.failed"}', events[-1]],
                      events[:2] + [events[2]] + events[2:]]:
            with self.subTest(lines=lines):
                path.write_text("\n".join(lines))
                self.assertEqual(self.check().returncode, 2)

    def test_wrong_or_incomplete_results_do_not_count(self):
        path = self.batch / "R1/1/events.jsonl"
        events = [json.loads(line) for line in path.read_text().splitlines()]
        result = json.loads(events[2]["item"]["text"])
        for delta in [dict(id="R2"), dict(target="before"), dict(verdict="pass"),
                      dict(evidence=" "), dict(remedy=None), dict(cause=[])]:
            with self.subTest(delta=delta):
                events[2]["item"]["text"] = json.dumps(dict(result, **delta))
                path.write_text("\n".join(json.dumps(e) for e in events))
                self.assertEqual(self.check().returncode, 2)


if __name__ == "__main__":
    unittest.main()
