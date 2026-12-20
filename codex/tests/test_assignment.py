"""Process tests for the installed workflow's local assignment transaction."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

SCRIPT = Path(__file__).resolve().parents[1] / "skills/agentic-engineering-workflow/scripts/assignment.py"


def route(root, request):
    return dict(request=request, agent="agent-" + request, socket="/tmp/test.sock",
                workspace="w2", tab="w2:t1", pane="w2:p1", terminal="term_1",
                cwd=str(root), revision="plan-v1")


class Assignments(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.record = self.root / ".task/tasks/T1/task.json"
        self.git("init", "-q")
        self.exclude = self.root / ".git/info/exclude"
        self.exclude.write_text("/.task/\n")

    def git(self, *args):
        return subprocess.check_output(["git", "-C", self.root, *args], text=True)

    def call(self, op, version, body, *, task="T1", cwd=None, actor="start", work=None):
        command = [sys.executable, "-I", SCRIPT, self.root, task, op, str(version), actor]
        if work:
            command.append(work)
        return subprocess.run(command, cwd=cwd or self.root, input=json.dumps(body),
                              capture_output=True, text=True, timeout=10)

    def ok(self, *args, **kw):
        result = self.call(*args, **kw)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout), json.loads(self.record.read_bytes()))
        return json.loads(result.stdout)

    def race(self, version, **kw):
        barrier = Barrier(2)

        def claim(request):
            barrier.wait(timeout=5)
            return self.call("claim", version, route(self.root, request), **kw)

        with ThreadPoolExecutor(2) as pool:
            results = sorted(pool.map(claim, ["one", "two"]), key=lambda r: r.returncode)
        self.assertEqual([r.returncode for r in results], [0, 3], [r.stderr for r in results])
        saved = json.loads(self.record.read_bytes())
        self.assertEqual([json.loads(r.stdout) for r in results], [saved, saved])
        self.assertEqual(saved["version"], version + 1)
        return saved

    def test_two_initial_coordinators_only_one_can_launch(self):
        saved = self.race(0)
        self.assertIn(saved["lead"]["request"], ("one", "two"))
        self.assertNotIn("thread", saved["lead"])

    def test_interrupted_claim_one_sender_then_no_replay(self):
        lead = route(self.root, "lead")
        self.ok("claim", 0, lead)
        with ThreadPoolExecutor(2) as pool:
            results = list(pool.map(lambda _: self.call("send", 1, lead), range(2)))
        self.assertEqual(sorted(r.returncode for r in results), [0, 3])
        pending = self.record.read_bytes()
        self.assertTrue(json.loads(pending)["lead"]["sending"])
        self.assertNotEqual(self.call("send", 2, lead).returncode, 0)
        self.assertEqual(self.record.read_bytes(), pending)

    def test_receipt_requires_matching_dispatched_request(self):
        lead = route(self.root, "lead")
        self.ok("claim", 0, lead)
        receipt = dict(lead, thread="actual")
        self.assertNotEqual(self.call("ack", 1, receipt).returncode, 0)
        self.ok("send", 1, lead)
        before = self.record.read_bytes()
        for field in lead:
            with self.subTest(field=field):
                bad = dict(receipt, **{field: "other"})
                self.assertNotEqual(self.call("ack", 2, bad).returncode, 0)
                self.assertEqual(self.record.read_bytes(), before)
        saved = self.ok("ack", 2, receipt)
        self.assertEqual(saved["lead"], receipt)
        self.assertNotEqual(self.call("ack", 3, dict(receipt, thread="late")).returncode, 0)

    def accept_lead(self):
        lead = route(self.root, "lead")
        self.ok("claim", 0, lead)
        self.ok("send", 1, lead)
        self.ok("ack", 2, dict(lead, thread="actual"))

    def test_one_writer_per_work_other_work_can_start_during_wait(self):
        self.accept_lead()
        saved = self.race(3, actor="lead", work="W1")
        other = self.ok("claim", 4, route(self.root, "other"), actor="lead", work="W2")
        self.assertEqual(other["works"]["W1"], saved["works"]["W1"])
        self.assertEqual(other["works"]["W2"]["lead"]["request"], "other")

    def test_stale_progress_and_late_receipt_cannot_replace_new_writer(self):
        self.accept_lead()
        work = dict(work="W1", actor="lead")
        old = route(self.root, "old")
        self.ok("claim", 3, old, **work)
        self.ok("send", 4, old, **work)
        self.ok("claim", 5, route(self.root, "new"), **work)
        before = self.record.read_bytes()
        for op, version, body in [
            ("ack", 6, dict(old, thread="late")),
            ("save", 5, dict(request="old", status="accepted")),
            ("save", 6, dict(request="old", status="accepted")),
        ]:
            self.assertEqual(self.call(op, version, body, **work).returncode, 3)
            self.assertEqual(self.record.read_bytes(), before)

    def test_replaced_coordinator_cannot_save_or_assign_with_fresh_version(self):
        self.accept_lead()
        self.ok("save", 3, dict(status="in_progress", phase="execution"), actor="lead")
        saved = self.ok("claim", 4, route(self.root, "replacement"))
        self.assertEqual(saved["phase"], "execution")
        for op, body, work in [("save", dict(status="completed"), None),
                               ("claim", route(self.root, "writer"), "W1")]:
            result = self.call(op, 5, body, actor="lead", work=work)
            self.assertEqual(result.returncode, 3)
            self.assertEqual(json.loads(result.stdout), saved)
        self.assertEqual(json.loads(self.record.read_bytes()), saved)


    def test_linked_checkout_updates_only_the_coordination_copy(self):
        self.git("-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", "base", "--allow-empty")
        other = self.root / "linked"
        self.git("worktree", "add", "-q", "--detach", str(other))
        self.ok("save", 0, dict(phase="planning", status="waiting"), cwd=other)
        self.assertFalse((other / ".task").exists())
        self.assertEqual(self.git("ls-files", ".task"), "")
        self.assertIn("/.task/", self.git("check-ignore", "-v", ".task/tasks/T1/task.json"))
        self.assertEqual(self.record.stat().st_mode & 0o777, 0o600)

    def test_unignored_directory_is_not_created(self):
        self.exclude.write_text("/other/\n")
        result = self.call("claim", 0, route(self.root, "lead"))
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse((self.root / ".task").exists())
        self.assertEqual(self.exclude.read_text(), "/other/\n")

    def test_existing_unrelated_directory_is_untouched(self):
        directory = self.root / ".task"
        directory.mkdir()
        (directory / "unrelated").write_text("keep")
        result = self.call("claim", 0, route(self.root, "lead"))
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(list(directory.iterdir()), [directory / "unrelated"])

    def test_git_tracked_namespace_holds_updates(self):
        self.accept_lead()
        self.git("add", "-f", str(self.record))
        before = self.record.read_bytes()
        self.assertNotEqual(self.call("save", 3, dict(phase="delivery"), actor="lead").returncode, 0)
        self.assertEqual(self.record.read_bytes(), before)

    def test_links_and_path_components_cannot_redirect_writes(self):
        outside = self.root / "other"
        outside.mkdir()
        (self.root / ".task").symlink_to(outside)
        for task in ["T1", "../outside", str(outside), ".", "bad name"]:
            with self.subTest(task=task):
                self.assertNotEqual(self.call("claim", 0, route(self.root, "lead"), task=task).returncode, 0)
        self.assertEqual(list(outside.iterdir()), [])

    def test_duplicate_record_in_linked_checkout_blocks_changes(self):
        self.git("-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", "base", "--allow-empty")
        self.accept_lead()
        other = self.root / "linked"
        self.git("worktree", "add", "-q", "--detach", str(other))
        duplicate = other / ".task/tasks/T1/task.json"
        duplicate.parent.mkdir(parents=True)
        before = self.record.read_bytes()
        duplicate.write_bytes(before)
        self.assertNotEqual(self.call("save", 3, dict(phase="delivery"), actor="lead").returncode, 0)
        self.assertEqual(self.record.read_bytes(), before)

    def test_invalid_record_and_unexpected_fields_fail_closed_without_echo(self):
        self.accept_lead()
        secret = "dummy-secret-45"
        before = self.record.read_bytes()
        for body in [dict(terminal_output=secret), dict(status=secret)]:
            result = self.call("save", 3, body, actor="lead")
            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn(secret, result.stderr + result.stdout)
            self.assertEqual(self.record.read_bytes(), before)
        for data in [b"{", b'{"version":3}', before.replace(b'"T1"', b'"other"')]:
            self.record.write_bytes(data)
            self.assertNotEqual(self.call("save", 3, dict(phase="delivery"), actor="lead").returncode, 0)
            self.assertEqual(self.record.read_bytes(), data)

    def test_failed_save_leaves_old_record_intact(self):
        import resource
        self.accept_lead()
        before = self.record.read_bytes()
        # Enforce a real write failure only on the child process.
        command = [sys.executable, "-I", SCRIPT, self.root, "T1", "save", "3", "lead"]
        result = subprocess.run(command, input='{"phase":"delivery"}', text=True,
                                capture_output=True, cwd=self.root,
                                preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_FSIZE, (1, 1)))
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.record.read_bytes(), before)

    def test_rejected_request_cannot_reserve_a_new_task(self):
        bad = self.call("claim", 0, {"request": "missing-route"})
        self.assertNotEqual(bad.returncode, 0)
        self.assertFalse(self.record.parent.exists())
        self.ok("claim", 0, route(self.root, "valid"))

    def test_conflict_returns_exact_record_without_phantom_work(self):
        self.accept_lead()
        saved = self.record.read_bytes()
        conflict = self.call("send", 3, route(self.root, "missing"), actor="lead", work="W2")
        self.assertEqual(conflict.returncode, 3)
        self.assertEqual(json.loads(conflict.stdout), json.loads(saved))
        self.assertEqual(self.record.read_bytes(), saved)

    def test_stopped_work_retains_phase_question_and_remaining_action(self):
        self.accept_lead()
        args = dict(work="W2", actor="lead")
        body = route(self.root, "writer")
        self.ok("claim", 3, body, **args)
        self.ok("send", 4, body, **args)
        receipt = dict(body, thread="work-thread")
        self.ok("ack", 5, receipt, **args)
        progress = dict(phase="review", status="waiting", questions="Q1", reason="design",
                        next="ask", evidence="review.md")
        state = self.ok("save", 6, dict(progress, request="writer"), **args)
        self.assertEqual(state["works"]["W2"], dict(progress, lead=receipt))
        self.assertEqual(state["lead"]["request"], "lead")


if __name__ == "__main__":
    unittest.main()
