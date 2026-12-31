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


def progress(status="ready", phase="planning", **kwargs):
    return dict(status=status, phase=phase,
                checkpoint=dict(summary="aligned", pending=["R1"], decisions=[],
                                blockers=[], next="inspect"), **kwargs)


def delivery_intent():
    return progress("accepted", "delivery", target="main..abc123",
                    delivery="approved merge PR 1@abc123 to main, outcome unknown")


def recovery(action, base, session):
    return dict(request="lead", thread="actual", action=action, base=base, session=session)


def pending_open(request, base, session, delivery="unsent"):
    return dict(request=request, action="open", session=session, base=base,
                delivery=delivery, evidence="stopped attempts, verified edits and delivery at E1")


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

    def test_task_checkpoint_survives_interruption_and_resume(self):
        planning = progress(workflow="task-v1", authority="design+plans@v1")
        saved = self.ok("save", 0, planning)
        self.assertNotIn("works", saved)
        self.assertEqual(saved["checkpoint"], planning["checkpoint"])

        paused = progress("waiting", "exploration",
                          exploration="deadline=17:00 remaining=2",
                          outstanding="E-01", target="base+head+diff@sha256")
        paused["checkpoint"]["blockers"].append("budget")
        waiting = self.ok("save", 1, paused)
        resumed = self.ok("save", 2, progress("in_progress", "verification"))
        self.assertEqual(waiting["checkpoint"], paused["checkpoint"])
        self.assertEqual((resumed["exploration"], resumed["outstanding"], resumed["target"]),
                         (paused["exploration"], "E-01", paused["target"]))
        self.assertEqual(resumed["checkpoint"], planning["checkpoint"])

    def test_legacy_save_and_claim_never_create_a_task(self):
        for op, body in [("save", dict(phase="planning", next="discuss")),
                         ("claim", route(self.root, "lead"))]:
            with self.subTest(operation=op):
                result = self.call(op, 0, body, task=op)
                self.assertEqual(result.returncode, 2)
                self.assertFalse((self.record.parent.parent / op).exists())

    def prepare(self):
        self.ok("save", 0, progress(workflow="task-v1"))

    def accept_lead(self):
        self.prepare()
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        self.ok("ack", 3, dict(lead, thread="actual"))

    def test_delivery_intent_and_observed_result_survive_interruption_and_completion(self):
        self.accept_lead()
        intent = delivery_intent()
        self.ok("save", 4, intent, actor="lead")

        resumed = self.ok("probe", 5, {}, actor="lead")
        for field in intent:
            self.assertEqual(resumed[field], intent[field])

        outcome = progress("accepted", "delivery", delivery="merge of PR 1@abc123 confirmed, checks due")
        self.ok("save", 5, outcome, actor="lead")
        observed = self.ok("probe", 6, {}, actor="lead")
        self.assertEqual(observed["delivery"], outcome["delivery"])
        complete = progress("completed", "delivery",
                            delivery="PR 1@abc123 merged to main, post-merge checks passed, report sent")
        complete["checkpoint"].update(summary="handoff confirmed", pending=[], next="none")
        saved = self.ok("save", 6, complete, actor="lead")
        self.assertEqual((saved["status"], saved["phase"]), ("completed", "delivery"))
        self.assertEqual(saved["checkpoint"], complete["checkpoint"])
        self.assertEqual(saved["delivery"], complete["delivery"])
        self.assertEqual(saved["target"], intent["target"])

    def test_pending_open_has_one_winner_and_blocks_later_operations_until_settlement(self):
        initial = self.ok("save", 0, progress(workflow="task-v1", outstanding="E-07",
                                              git="parent=w1 child=w2"))
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        intents = [pending_open("lead", 2, name) for name in ("starter-a", "starter-b")]
        saved = self.race("recover", 2, intents)
        winner = saved["recovery"]
        intents.remove(winner)
        loser = intents[0]

        replacement = dict(route(self.root, "second"), previous="lead")
        hold = dict(request="lead", status="waiting", checkpoint=initial["checkpoint"])
        for operation, body in [("settle", loser), ("recover", dict(loser, base=3)),
                                ("replace", replacement), ("save", hold), ("send", lead)]:
            with self.subTest(operation=operation):
                blocked = self.call(operation, 3, body)
                self.assertEqual(blocked.returncode, 3)
                self.assertEqual(json.loads(blocked.stdout), saved)
        self.assertEqual(json.loads(self.record.read_bytes()), saved)
        self.assertEqual(saved["checkpoint"], initial["checkpoint"])
        self.assertEqual(saved["outstanding"], "E-07")
        self.assertEqual(saved["requests"], ["lead"])

        settled = self.ok("settle", 3, winner)
        self.assertNotIn("recovery", settled)
        self.assertEqual(self.call("send", 4, lead).returncode, 3)
        self.assertEqual(self.call("recover", 4, winner).returncode, 3)
        self.assertEqual(self.call("recover", 4, dict(winner, base=4, action="resume")).returncode, 3)
        self.ok("replace", 4, replacement)
        self.assertEqual(self.call("recover", 5, dict(winner, base=5)).returncode, 3)

        interrupted_again = pending_open("second", 5, "starter-c")
        self.ok("recover", 5, interrupted_again)
        self.assertEqual(self.call("settle", 6, winner).returncode, 3)
        self.ok("settle", 6, interrupted_again)
        third = route(self.root, "third")
        state = self.ok("replace", 7, dict(third, previous="second"))
        self.assertEqual(state["requests"], ["lead", "second", "third"])
        self.assertEqual(state["outstanding"], "E-07")
        self.ok("send", 8, third)
        self.ok("ack", 9, dict(third, thread="actual-third"))

    def test_pending_open_requires_matching_delivery_evidence_and_never_replays_a_send(self):
        self.prepare()
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        intent = pending_open("lead", 2, "starter-a")
        self.assertNotEqual(self.call("recover", 2, dict(intent, delivery="undelivered")).returncode, 0)
        self.assertEqual(self.call("recover", 2, intent, actor="lead").returncode, 3)
        sent = self.ok("send", 2, lead)
        intent = pending_open("lead", 3, "starter-a", "undelivered")
        for bad in (dict(intent, action="resume"), dict(intent, thread="invented"),
                    dict(intent, delivery="unsent"), dict(intent, delivery="unknown"),
                    dict(intent, request="other"), dict(intent, evidence="")):
            with self.subTest(intent=bad):
                self.assertNotEqual(self.call("recover", 3, bad).returncode, 0)
        self.assertEqual(self.call("replace", 3, dict(route(self.root, "next"),
                                                   previous="lead")).returncode, 3)
        self.assertEqual(json.loads(self.record.read_bytes()), sent)

        reserved = self.ok("recover", 3, intent)
        self.assertTrue(reserved["lead"]["sending"])
        self.assertEqual(self.call("ack", 4, dict(lead, thread="late")).returncode, 3)
        self.ok("settle", 4, intent)
        self.assertEqual(self.call("probe", 5, {}, actor="lead").returncode, 3)
        self.assertEqual(self.call("send", 5, lead).returncode, 3)
        self.assertEqual(self.call("ack", 5, dict(lead, thread="late")).returncode, 3)
        self.ok("replace", 5, dict(route(self.root, "next"), previous="lead"))

    def test_pending_open_and_replacement_cannot_both_win(self):
        self.prepare()
        self.ok("claim", 1, route(self.root, "lead"))
        intent = pending_open("lead", 2, "starter-a")
        replacement = dict(route(self.root, "second"), previous="lead")
        saved = self.compete(2, [("recover", intent), ("replace", replacement)])
        if "recovery" in saved:
            self.assertEqual(self.call("replace", 3, replacement).returncode, 3)
        else:
            self.assertEqual(saved["lead"]["request"], "second")
            self.assertEqual(self.call("recover", 3, dict(intent, base=3)).returncode, 3)

    def test_sent_assignment_in_open_child_requires_non_delivery_before_replacement(self):
        self.prepare()
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        replacement = dict(route(self.root, "second"), previous="lead")
        self.assertEqual(self.call("replace", 3, replacement).returncode, 3)
        self.ok("replace", 3, dict(replacement, delivery="undelivered", evidence="E-1"))

    def test_reopening_then_resuming_retains_the_receipt_owner_and_pending_work(self):
        self.accept_lead()
        before = self.ok("save", 4, progress("waiting", "review", outstanding="R-09",
                                               git="parent=w1 child=w2"), actor="lead")
        for version, action in [(5, "open"), (7, "resume")]:
            intent = recovery(action, version, "terminal-a")
            reserved = self.ok("recover", version, intent)
            self.assertEqual(reserved, dict(before, version=version + 1, recovery=intent))
            self.assertEqual(self.call("save", version + 1, progress()).returncode, 3)
            self.assertEqual(self.call("send", version + 1, route(self.root, "lead")).returncode, 3)
            if action == "resume":
                self.assertEqual(self.ok("probe", version + 1, {}, actor="lead"), reserved)
            settled = self.ok("settle", version + 1, intent)
            self.assertEqual(settled, dict(before, version=version + 2))
        self.assertEqual(self.call("save", 9, progress()).returncode, 3)
        updated = self.ok("save", 9, progress("in_progress", "review", current_route="child=w3"),
                          actor="lead")
        self.assertEqual(updated["current_route"], "child=w3")
        self.assertEqual(updated["lead"], before["lead"])
        self.assertEqual(updated["outstanding"], "R-09")

    def test_recovery_only_reserves_a_current_acknowledged_thread_and_operation(self):
        self.prepare()
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        self.assertEqual(self.call("recover", 3, recovery("open", 3, "a")).returncode, 3)
        receipt = self.ok("ack", 3, dict(lead, thread="actual"))
        intent = recovery("resume", 4, "a")
        for bad in [dict(intent, request="old"), dict(intent, thread="other"),
                    dict(intent, action="create"), dict(intent, base=3), dict(intent, session=""),
                    dict(intent, outstanding="lost")]:
            with self.subTest(body=bad):
                self.assertNotEqual(self.call("recover", 4, bad).returncode, 0)
        self.assertEqual(self.call("recover", 4, intent, actor="lead").returncode, 3)
        self.assertEqual(json.loads(self.record.read_bytes()), receipt)

    def test_competing_resumes_and_interruption_cannot_replay_or_replace_the_reservation(self):
        self.accept_lead()
        intents = [recovery("resume", 4, name) for name in ("a", "b")]
        saved = self.race("recover", 4, intents)
        winner = saved["recovery"]
        intents.remove(winner)
        loser = intents[0]

        replacement = dict(route(self.root, "next"), previous="lead")
        for op, body in [("settle", loser), ("recover", recovery("resume", 5, "other")),
                         ("recover", recovery("open", 5, "other")), ("replace", replacement),
                         ("ack", saved["lead"]), ("send", route(self.root, "lead"))]:
            with self.subTest(operation=op):
                result = self.call(op, 5, body)
                self.assertEqual(result.returncode, 3)
                self.assertEqual(json.loads(result.stdout), saved)
        self.assertEqual(self.call("save", 5, progress(), actor="lead").returncode, 3)
        self.assertEqual(self.call("settle", 5, winner, actor="lead").returncode, 3)
        self.assertEqual(self.ok("probe", 5, {}, actor="lead"), saved)

        self.ok("settle", 5, winner)
        self.assertEqual(self.call("recover", 6, winner).returncode, 3)
        restarted = recovery("resume", 6, "a")
        self.ok("recover", 6, restarted)
        self.assertEqual(self.call("settle", 7, winner).returncode, 3)
        self.ok("settle", 7, restarted)
        self.ok("replace", 8, replacement)
        self.assertEqual(self.call("recover", 9, recovery("open", 9, "b")).returncode, 3)

    def test_reopening_and_replacing_from_same_version_have_one_winner(self):
        self.accept_lead()
        replacement = dict(route(self.root, "next"), previous="lead")
        saved = self.compete(4, [("recover", recovery("open", 4, "a")), ("replace", replacement)])
        if "recovery" in saved:
            self.assertEqual(self.call("replace", 5, replacement).returncode, 3)
        else:
            self.assertEqual(saved["lead"]["request"], "next")
            self.assertEqual(self.call("recover", 5, recovery("open", 5, "a")).returncode, 3)

    def test_probes_storage_before_receipt_and_on_resume_without_updating(self):
        other = self.linked_checkout()
        self.prepare()
        lead = route(other, "lead")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        for version in (3, 4):
            with self.subTest(version=version):
                before = self.record.read_bytes()
                self.ok("probe", version, {}, actor="lead", cwd=other)
                self.assertEqual(self.record.read_bytes(), before)
                self.assertEqual(list(self.record.parent.iterdir()), [self.record])
                if version == 3:
                    self.ok("ack", 3, dict(lead, thread="actual"))

    def test_replacement_preserves_unfinished_requests_and_fences_previous_owner(self):
        self.accept_lead()
        self.ok("save", 4, progress("waiting", "review", outstanding="R-09"), actor="lead")
        new = route(self.root, "replacement")
        self.assertEqual(self.call("claim", 5, new).returncode, 3)
        self.assertEqual(self.call("replace", 5, dict(new, previous="stale")).returncode, 3)
        state = self.ok("replace", 5, dict(new, previous="lead"))
        self.assertEqual(state["outstanding"], "R-09")
        self.assertEqual(state["phase"], "review")
        self.assertEqual(state["requests"], ["lead", "replacement"])
        self.assertEqual(self.call("save", 6, progress(), actor="lead").returncode, 3)
        self.ok("send", 6, new)
        self.assertEqual(self.call("ack", 7, dict(route(self.root, "lead"), thread="late")).returncode, 3)
        saved = self.ok("ack", 7, dict(new, thread="new"))
        self.assertEqual(self.call("save", 8, progress(), actor="lead").returncode, 3)
        self.assertEqual(self.call("save", 8, progress()).returncode, 3)
        self.assertEqual(json.loads(self.record.read_bytes()), saved)
        self.ok("save", 8, progress("in_progress", "review"), actor="replacement")

    def test_moved_herdr_route_preserves_original_receipt(self):
        self.accept_lead()
        before = json.loads(self.record.read_bytes())
        current = "parent=w1 workspace=w3 tab=w3:t2 pane=w3:p2 terminal=term_1"
        result = self.ok("save", 4, progress("in_progress", "implementation",
                                              current_route=current), actor="lead")
        self.assertEqual(result["current_route"], current)
        self.assertEqual(result["lead"], before["lead"])
        self.assertEqual(result["requests"], before["requests"])

    def test_project_has_only_one_coordination_owner_even_across_tasks(self):
        other = self.linked_checkout()
        self.prepare()
        command = [sys.executable, "-I", SCRIPT, other, "T2", "save", "0", "start"]
        result = subprocess.run(command, cwd=other, env=self.env, text=True, capture_output=True,
                                input=json.dumps(progress(workflow="task-v1")))
        self.assertEqual(result.returncode, 2)
        self.assertFalse((other / ".task").exists())

    def race(self, op, version, bodies, actor="start"):
        return self.compete(version, [(op, body) for body in bodies], actor)

    def compete(self, version, operations, actor="start"):
        barrier = Barrier(2)

        def compete(operation):
            op, body = operation
            barrier.wait(timeout=5)
            return self.call(op, version, body, actor=actor)

        with ThreadPoolExecutor(2) as pool:
            results = sorted(pool.map(compete, operations), key=lambda r: r.returncode)
        self.assertEqual([r.returncode for r in results], [0, 3], [r.stderr for r in results])
        saved = json.loads(self.record.read_bytes())
        self.assertEqual([json.loads(r.stdout) for r in results], [saved, saved])
        self.assertEqual(saved["version"], version + 1)
        return saved

    def test_racing_create_claim_send_and_save_have_one_winner_each(self):
        self.race("save", 0, [progress(workflow="task-v1", authority=a) for a in ("one", "two")])
        winner = self.race("claim", 1, [route(self.root, name) for name in ("one", "two")])
        lead = winner["lead"]
        self.assertNotIn("thread", lead)
        sending = self.race("send", 2, [lead, lead])
        self.assertTrue(sending["lead"]["sending"])
        self.assertEqual(self.call("send", 3, lead).returncode, 3)
        self.ok("ack", 3, dict(lead, thread="actual"))
        self.race("save", 4, [progress("waiting", phase) for phase in ("review", "delivery")],
                  actor=lead["request"])

    def test_version_only_still_returns_the_full_winner_on_conflict(self):
        body = progress(workflow="task-v1")
        saved = self.call("save", 0, body, version_only=True)
        self.assertEqual(saved.returncode, 0, saved.stderr)
        self.assertEqual(json.loads(saved.stdout), {"version": 1})
        record = json.loads(self.record.read_bytes())
        conflict = self.call("save", 0, body, version_only=True)
        self.assertEqual(conflict.returncode, 3)
        self.assertEqual(json.loads(conflict.stdout), record)
        self.assertEqual(json.loads(self.record.read_bytes()), record)

    def test_receipt_requires_the_exact_sent_assignment(self):
        self.prepare()
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        receipt = dict(lead, thread="actual")
        self.assertEqual(self.call("ack", 2, receipt).returncode, 3)
        self.ok("send", 2, lead)
        before = self.record.read_bytes()
        for field in lead:
            with self.subTest(field=field):
                bad = dict(receipt, **{field: "other"})
                self.assertEqual(self.call("ack", 3, bad).returncode, 3)
                self.assertEqual(self.record.read_bytes(), before)
        saved = self.ok("ack", 3, receipt)
        self.assertEqual(saved["lead"], receipt)
        self.assertEqual(self.call("ack", 4, dict(receipt, thread="late")).returncode, 3)

    def test_starter_can_only_save_holds_until_ack(self):
        self.prepare()
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        hold = dict(request="lead", status="blocked", checkpoint=progress()["checkpoint"])
        blocked = self.ok("save", 2, hold)
        self.assertEqual(blocked["phase"], "planning")
        self.assertEqual(blocked["lead"], lead)
        self.ok("send", 3, lead)
        waiting = self.ok("save", 4, dict(hold, status="waiting"))
        self.assertTrue(waiting["lead"]["sending"])
        for wrong in (dict(hold, request="old"), dict(hold, status="accepted"),
                      dict(hold, evidence="premature"), dict(hold, phase="review")):
            self.assertNotEqual(self.call("save", 5, wrong).returncode, 0)
            self.assertEqual(json.loads(self.record.read_bytes()), waiting)
        self.assertEqual(self.call("save", 5, progress(), actor="lead").returncode, 3)
        self.ok("ack", 5, dict(lead, thread="actual"))
        self.assertEqual(self.call("save", 6, hold).returncode, 3)

    def test_pending_cancellation_blocks_late_ack(self):
        self.prepare()
        lead = route(self.root, "lead")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        stop = dict(request="lead", status="cancelled", checkpoint=progress()["checkpoint"])
        saved = self.ok("save", 3, stop)
        self.assertEqual(self.call("ack", 4, dict(lead, thread="late")).returncode, 3)
        self.assertEqual(self.call("save", 4, dict(stop, status="waiting")).returncode, 3)
        self.assertEqual(json.loads(self.record.read_bytes()), saved)

    def test_legacy_records_and_work_argument_are_read_only(self):
        self.prepare()
        saved = json.loads(self.record.read_bytes())
        legacy = dict(saved, works={})
        del legacy["workflow"]
        for record in (legacy, dict(saved, works={}), dict(saved, workflow="work-v1")):
            with self.subTest(record=record):
                before = json.dumps(record).encode()
                self.record.write_bytes(before)
                self.assertEqual(self.call("claim", 1, route(self.root, "lead")).returncode, 2)
                self.assertEqual(self.call("save", 1, progress()).returncode, 2)
                self.assertEqual(self.record.read_bytes(), before)
        self.record.write_text(json.dumps(saved))
        self.assertEqual(self.call("save", 1, progress(), work="W1").returncode, 2)
        self.assertEqual(json.loads(self.record.read_bytes()), saved)

    def test_malformed_progress_never_partially_updates(self):
        self.prepare()
        before = self.record.read_bytes()
        invalid = [dict(phase="review"), progress("done"), progress(phase="execution"),
                   progress(phase="integration"), dict(checkpoint=[])]
        for key in progress()["checkpoint"]:
            partial = progress()
            del partial["checkpoint"][key]
            invalid.append(partial)
        for body in invalid:
            with self.subTest(body=body):
                self.assertEqual(self.call("save", 1, body).returncode, 2)
                self.assertEqual(self.record.read_bytes(), before)

    def test_request_history_rejects_duplicate_and_unregistered_assignments(self):
        self.accept_lead()
        record = json.loads(self.record.read_bytes())
        for requests in (["lead", "lead"], ["other"], ["lead", "replacement"]):
            with self.subTest(requests=requests):
                before = json.dumps(dict(record, requests=requests)).encode()
                self.record.write_bytes(before)
                result = self.call("save", 4, progress(), actor="lead")
                self.assertEqual(result.returncode, 2)
                self.assertEqual(self.record.read_bytes(), before)

    def test_mismatched_owner_blocks_save_and_initialization(self):
        self.prepare()
        owner = self.root / ".task/owner.json"
        owner.write_text('{"project":"wrong","root":"elsewhere"}')
        before = self.record.read_bytes()
        self.assertEqual(self.call("save", 1, progress()).returncode, 2)
        self.assertEqual(self.call("save", 0, progress(workflow="task-v1"), task="T2").returncode, 2)
        self.assertFalse((self.record.parent.parent / "T2").exists())
        self.assertEqual(self.record.read_bytes(), before)

    def test_linked_record_is_never_replaced(self):
        self.prepare()
        before = self.record.read_bytes()
        other = self.root / "outside"
        self.record.rename(other)
        self.record.symlink_to(other)
        self.assertEqual(self.call("save", 1, progress()).returncode, 2)
        self.assertTrue(self.record.is_symlink())
        self.assertEqual(other.read_bytes(), before)

    def linked_checkout(self):
        self.git("-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", "base", "--allow-empty")
        other = self.root / "linked"
        self.git("worktree", "add", "-q", "--detach", str(other))
        return other

    def test_linked_checkout_updates_only_the_coordination_copy(self):
        other = self.linked_checkout()
        self.ok("save", 0, progress("waiting", workflow="task-v1"), cwd=other)
        self.assertFalse((other / ".task").exists())
        self.assertEqual(self.git("ls-files", ".task"), "")
        self.assertIn("/.task/", self.git("check-ignore", "-v", ".task/tasks/T1/task.json"))
        self.assertEqual(self.record.stat().st_mode & 0o777, 0o600)

    def test_other_checkout_link_cannot_hide_an_ambiguous_namespace(self):
        other = self.linked_checkout()
        self.accept_lead()
        before = self.record.read_bytes()
        outside = self.root / "unrelated"
        outside.mkdir()
        (other / ".task").mkdir()
        (other / ".task/tasks").symlink_to(outside)

        result = self.call("save", 4, progress("accepted", "delivery"), actor="lead")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(self.record.read_bytes(), before)
        self.assertEqual(list(outside.iterdir()), [])

    def test_unreadable_duplicate_check_is_not_absence(self):
        other = self.linked_checkout()
        self.accept_lead()
        before = self.record.read_bytes()
        (other / ".task").write_text("unrelated")

        result = self.call("save", 4, progress("accepted", "delivery"), actor="lead")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(self.record.read_bytes(), before)
        self.assertEqual((other / ".task").read_text(), "unrelated")

    def test_unignored_directory_is_not_created(self):
        self.exclude.write_text("/other/\n")
        result = self.call("save", 0, progress(workflow="task-v1"))
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse((self.root / ".task").exists())
        self.assertEqual(self.exclude.read_text(), "/other/\n")

    def test_existing_unrelated_directory_is_untouched(self):
        directory = self.root / ".task"
        directory.mkdir()
        (directory / "unrelated").write_text("keep")
        result = self.call("save", 0, progress(workflow="task-v1"))
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(list(directory.iterdir()), [directory / "unrelated"])

    def test_git_tracked_namespace_holds_updates(self):
        self.accept_lead()
        self.git("add", "-f", str(self.record))
        before = self.record.read_bytes()
        self.assertNotEqual(self.call("save", 4, progress("accepted", "delivery"), actor="lead").returncode, 0)
        self.assertEqual(self.record.read_bytes(), before)

    def test_link_cannot_redirect_writes(self):
        outside = self.root / "other"
        outside.mkdir()
        (self.root / ".task").symlink_to(outside)
        self.assertEqual(self.call("save", 0, progress(workflow="task-v1")).returncode, 2)
        self.assertEqual(list(outside.iterdir()), [])

    def test_invalid_ids_fail_under_a_valid_namespace(self):
        self.accept_lead()
        before = self.record.read_bytes()
        outside = self.root / "other"
        for task in ["../outside", str(outside), ".", "bad name", "x" * 129]:
            with self.subTest(task=task):
                self.assertEqual(self.call("save", 0, progress(workflow="task-v1"), task=task).returncode, 2)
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
        self.assertNotEqual(self.call("save", 4, progress("accepted", "delivery"), actor="lead").returncode, 0)
        self.assertEqual(self.record.read_bytes(), before)

    def test_invalid_record_and_unexpected_fields_fail_closed_without_echo(self):
        self.accept_lead()
        secret = "dummy-secret-45"
        before = self.record.read_bytes()
        for body in [dict(terminal_output=secret), dict(status=secret)]:
            result = self.call("save", 4, body, actor="lead")
            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn(secret, result.stderr + result.stdout)
            self.assertEqual(self.record.read_bytes(), before)
        for data in [b"{", b'{"version":3}', before.replace(b'"T1"', b'"other"')]:
            self.record.write_bytes(data)
            self.assertNotEqual(self.call("save", 4, progress("accepted", "delivery"), actor="lead").returncode, 0)
            self.assertEqual(self.record.read_bytes(), data)

    def test_failed_receiver_probe_keeps_send_unacknowledged(self):
        import resource
        other = self.linked_checkout()
        self.prepare()
        lead = route(other, "lead")
        self.ok("claim", 1, lead)
        self.ok("send", 2, lead)
        before = self.record.read_bytes()
        command = [sys.executable, "-I", SCRIPT, self.root, "T1", "probe", "3", "lead"]
        result = subprocess.run(command, input="{}", text=True, capture_output=True,
                                cwd=other, env=self.env,
                                preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_FSIZE, (1, 1)))
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.record.read_bytes(), before)
        self.assertTrue(json.loads(before)["lead"]["sending"])

    def test_failed_save_leaves_old_record_intact(self):
        import resource
        self.accept_lead()
        before = self.record.read_bytes()
        # Enforce a real write failure only on the child process.
        command = [sys.executable, "-I", SCRIPT, self.root, "T1", "save", "4", "lead"]
        result = subprocess.run(command, input=json.dumps(delivery_intent()), text=True,
                                capture_output=True, cwd=self.root, env=self.env,
                                preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_FSIZE, (1, 1)))
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.record.read_bytes(), before)



if __name__ == "__main__":
    unittest.main()
