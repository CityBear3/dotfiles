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
        home = Path(tmp.name).resolve()
        self.root = home / "repo"
        self.root.mkdir()
        self.env = {"HOME": str(home), "PATH": os.environ["PATH"],
                    "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull}
        self.record = self.root / ".task/tasks/T1/task.json"
        self.git("init", "-q", "--template=")
        self.exclude = self.root / ".git/info/exclude"
        self.exclude.parent.mkdir(exist_ok=True)
        with self.exclude.open("x") as stream:
            stream.write("/.task/\n")

    def git(self, *args):
        return subprocess.check_output(["git", "-C", self.root, *args], env=self.env, text=True)

    def call(self, op, version, body, *, task="T1", cwd=None, actor="start", work=None,
             version_only=False):
        command = [sys.executable, "-I", SCRIPT, self.root, task, op, str(version), actor]
        if work:
            command.append(work)
        if version_only:
            command.append("--version-only")
        return subprocess.run(command, cwd=cwd or self.root, env=self.env, input=json.dumps(body),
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

    def new_task(self):
        checkpoint = dict(summary="設計", pending=[], decisions=["one branch"],
                          blockers=[], next="plan")
        return self.ok("save", 0, dict(workflow="task-v2", status="in_progress",
                                       phase="design", checkpoint=checkpoint))

    def test_task_checkpoint_and_phase_change_together(self):
        state = self.new_task()
        self.assertNotIn("works", state)
        self.assertEqual(state["workflow"], "task-v2")
        for phase in ("planning", "implementation", "verification", "review",
                      "exploration", "acceptance", "delivery"):
            checkpoint = dict(state["checkpoint"], summary=phase, pending=["E-01"])
            state = self.ok("save", state["version"], dict(phase=phase, checkpoint=checkpoint))
            self.assertEqual((state["phase"], state["checkpoint"]), (phase, checkpoint))

    def test_task_lead_is_the_only_writer_after_receipt(self):
        self.new_task()
        lead = route(self.root, "owner")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        state = self.ok("ack", 3, dict(lead, thread="thread-1"))
        self.assertEqual(self.call("save", 4, dict(reason="stale")).returncode, 3)
        self.assertNotEqual(self.call("claim", 4, route(self.root, "other"),
                                      work="W1", actor="owner").returncode, 0)
        self.assertEqual(json.loads(self.record.read_bytes()), state)
        saved = self.ok("save", 4, dict(evidence="review/F1"), actor="owner")
        self.assertEqual(saved["checkpoint"], state["checkpoint"])

    def test_task_rejects_partial_checkpoint_and_legacy_phase_without_mutation(self):
        state = self.new_task()
        checkpoint = state["checkpoint"]
        for delta in (dict(checkpoint={"summary": "missing"}),
                      dict(checkpoint=dict(checkpoint, pending="item")),
                      dict(checkpoint=dict(checkpoint, decisions=[{}])),
                      dict(phase="execution", checkpoint=checkpoint), dict(phase="delivery"),
                      dict(workflow="other"), dict(works={})):
            with self.subTest(delta=delta):
                self.assertEqual(self.call("save", 1, delta).returncode, 2)
                self.assertEqual(json.loads(self.record.read_bytes()), state)

    def test_task_race_preserves_the_winning_checkpoint(self):
        initial = self.new_task()
        self.race(initial["version"])
        result = self.call("save", 1, dict(checkpoint=dict(initial["checkpoint"], next="stale")))
        self.assertEqual(result.returncode, 3)
        self.assertEqual(json.loads(result.stdout)["checkpoint"], initial["checkpoint"])

    def test_task_hold_preserves_the_sent_request_and_resume_point(self):
        state = self.new_task()
        lead = route(self.root, "owner")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        checkpoint = dict(state["checkpoint"], blockers=["no receipt"], next="inspect terminal")
        hold = dict(status="waiting", reason="no receipt", checkpoint=checkpoint)
        self.assertEqual(self.call("save", 3, dict(hold, request="other")).returncode, 3)

        saved = self.ok("save", 3, dict(hold, request="owner"))

        self.assertEqual(saved["checkpoint"], checkpoint)
        self.assertEqual(saved["lead"], dict(lead, sending=True))
        self.assertEqual(self.call("send", 4, lead).returncode, 3)
        self.ok("ack", 4, dict(lead, thread="thread-1"))

    def test_record_formats_cannot_be_switched_by_a_progress_save(self):
        original = self.ok("save", 0, dict(phase="planning", next="check plan"))
        checkpoint = dict(summary="resume", next="check", pending=[], decisions=[], blockers=[])
        result = self.call("save", 1, dict(workflow="task-v2", checkpoint=checkpoint))
        self.assertEqual(result.returncode, 2)
        self.assertEqual(json.loads(self.record.read_bytes()), original)

    def test_two_initial_coordinators_only_one_can_launch(self):
        saved = self.race(0)
        self.assertIn(saved["lead"]["request"], ("one", "two"))
        self.assertNotIn("thread", saved["lead"])

    def test_version_only_save_still_returns_the_full_winner_on_conflict(self):
        body = dict(phase="planning", next="discuss")
        saved = self.call("save", 0, body, version_only=True)
        self.assertEqual(saved.returncode, 0, saved.stderr)
        self.assertEqual(json.loads(saved.stdout), {"version": 1})
        record = json.loads(self.record.read_bytes())
        self.assertEqual(record["next"], "discuss")

        conflict = self.call("save", 0, dict(next="other"), version_only=True)
        self.assertEqual(conflict.returncode, 3)
        self.assertEqual(json.loads(conflict.stdout), record)
        self.assertEqual(json.loads(self.record.read_bytes()), record)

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

    def test_starter_can_record_interruption_until_task_receipt(self):
        lead = route(self.root, "lead")
        self.ok("save", 0, dict(phase="planning"))
        self.ok("claim", 1, lead)
        hold = dict(request="lead", status="blocked", reason="startup", next="inspect")

        blocked = self.ok("save", 2, hold)
        self.assertEqual(blocked["phase"], "planning")
        self.assertEqual(blocked["lead"], lead)
        self.ok("send", 3, lead)
        waiting = self.ok("save", 4, dict(hold, status="waiting", reason="reply"))
        self.assertTrue(waiting["lead"]["sending"])
        self.assertEqual(waiting["reason"], "reply")
        self.ok("ack", 5, dict(lead, thread="actual"))
        self.assertEqual(self.call("save", 6, hold).returncode, 3)

    def test_pending_work_records_hold_without_accepting_a_report(self):
        self.accept_lead()
        work = dict(work="W1", actor="lead")
        writer = route(self.root, "writer")
        self.ok("claim", 3, writer, **work)
        hold = dict(request="writer", status="waiting", reason="reply", next="check")
        self.ok("save", 4, hold, **work)
        self.ok("send", 5, writer, **work)

        saved = self.ok("save", 6, dict(hold, status="blocked"), **work)
        self.assertEqual(saved["works"]["W1"]["lead"], dict(writer, sending=True))
        for wrong in (dict(hold, request="old"), dict(hold, status="accepted"),
                      dict(hold, evidence="premature"), dict(hold, phase="review")):
            self.assertNotEqual(self.call("save", 7, wrong, **work).returncode, 0)
            self.assertEqual(json.loads(self.record.read_bytes()), saved)
        self.ok("ack", 7, dict(writer, thread="worker"), **work)

    def test_pending_cancellation_does_not_turn_a_late_reply_into_receipt(self):
        lead = route(self.root, "lead")
        self.ok("claim", 0, lead)
        self.ok("send", 1, lead)
        stop = dict(request="lead", status="cancelled", reason="cancel", next="retain")

        saved = self.ok("save", 2, stop)
        self.assertEqual(saved["status"], "cancelled")
        self.assertEqual(self.call("ack", 3, dict(lead, thread="late")).returncode, 3)
        delayed = dict(stop, status="waiting", reason="reply")
        self.assertEqual(self.call("save", 3, delayed).returncode, 3)
        self.assertEqual(json.loads(self.record.read_bytes()), saved)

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

        new = route(self.root, "new")
        self.ok("send", 6, new, **work)
        current = self.ok("ack", 7, dict(new, thread="new-thread"), **work)
        late = self.call("save", 8, dict(request="old", status="accepted"), **work)
        self.assertEqual(late.returncode, 3)
        self.assertEqual(json.loads(late.stdout), current)
        self.assertEqual(json.loads(self.record.read_bytes()), current)
        self.ok("save", 8, dict(request="new", status="in_progress"), **work)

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

        new = route(self.root, "replacement")
        self.ok("send", 5, new)
        current = self.ok("ack", 6, dict(new, thread="replacement-thread"))
        late = self.call("save", 7, dict(status="completed"), actor="lead")
        self.assertEqual(late.returncode, 3)
        self.assertEqual(json.loads(late.stdout), current)
        self.assertEqual(json.loads(self.record.read_bytes()), current)
        self.ok("save", 7, dict(status="in_progress"), actor="replacement")

    def test_request_history_rejects_duplicate_and_unregistered_assignments(self):
        self.accept_lead()
        record = json.loads(self.record.read_bytes())
        for requests in (["lead", "lead"], ["other"]):
            with self.subTest(requests=requests):
                before = json.dumps(dict(record, requests=requests)).encode()
                self.record.write_bytes(before)
                result = self.call("save", 3, dict(status="accepted"), actor="lead")
                self.assertEqual(result.returncode, 2)
                self.assertEqual(self.record.read_bytes(), before)

    def linked_checkout(self):
        self.git("-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", "base", "--allow-empty")
        other = self.root / "linked"
        self.git("worktree", "add", "-q", "--detach", str(other))
        return other

    def test_linked_checkout_updates_only_the_coordination_copy(self):
        other = self.linked_checkout()
        self.ok("save", 0, dict(phase="planning", status="waiting"), cwd=other)
        self.assertFalse((other / ".task").exists())
        self.assertEqual(self.git("ls-files", ".task"), "")
        self.assertIn("/.task/", self.git("check-ignore", "-v", ".task/tasks/T1/task.json"))
        self.assertEqual(self.record.stat().st_mode & 0o777, 0o600)

    def test_local_work_evidence_allows_another_work_to_progress(self):
        other = self.linked_checkout()
        self.accept_lead()
        report = other / ".task/evidence/T1/W1/review.md"
        report.parent.mkdir(parents=True)
        report.write_text("retained")

        saved = self.ok("claim", 3, route(other, "second"), actor="lead", work="W2")
        self.assertEqual(saved["works"]["W2"]["lead"]["request"], "second")
        self.assertEqual(report.read_text(), "retained")
        self.assertFalse((other / ".task/tasks").exists())

    def test_other_checkout_link_cannot_hide_an_ambiguous_namespace(self):
        other = self.linked_checkout()
        self.accept_lead()
        before = self.record.read_bytes()
        outside = self.root / "unrelated"
        outside.mkdir()
        (other / ".task").mkdir()
        (other / ".task/tasks").symlink_to(outside)

        result = self.call("save", 3, dict(phase="delivery"), actor="lead")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(self.record.read_bytes(), before)
        self.assertEqual(list(outside.iterdir()), [])

    def test_unreadable_duplicate_check_is_not_absence(self):
        other = self.linked_checkout()
        self.accept_lead()
        before = self.record.read_bytes()
        (other / ".task").write_text("unrelated")

        result = self.call("save", 3, dict(phase="delivery"), actor="lead")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(self.record.read_bytes(), before)
        self.assertEqual((other / ".task").read_text(), "unrelated")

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

    def test_link_cannot_redirect_writes(self):
        outside = self.root / "other"
        outside.mkdir()
        (self.root / ".task").symlink_to(outside)
        self.assertEqual(self.call("claim", 0, route(self.root, "lead")).returncode, 2)
        self.assertEqual(list(outside.iterdir()), [])

    def test_invalid_ids_fail_under_a_valid_namespace(self):
        self.accept_lead()
        before = self.record.read_bytes()
        outside = self.root / "other"
        for task in ["../outside", str(outside), ".", "bad name", "x" * 129]:
            with self.subTest(task=task):
                self.assertEqual(self.call("claim", 0, route(self.root, "lead"), task=task).returncode, 2)
                self.assertEqual(self.record.read_bytes(), before)
                self.assertFalse(outside.exists())
                self.assertFalse((self.root / ".task/outside").exists())
                self.assertEqual(list(self.record.parent.parent.iterdir()), [self.record.parent])

    def test_duplicate_record_in_linked_checkout_blocks_changes(self):
        other = self.linked_checkout()
        self.accept_lead()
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
                                capture_output=True, cwd=self.root, env=self.env,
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
