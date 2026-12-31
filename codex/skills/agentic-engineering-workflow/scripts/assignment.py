"""Serialize one local Task record. The caller owns all dispatch decisions."""
import argparse
import fcntl
import json
import os
import re
import stat
import subprocess
import sys
import uuid
from contextlib import contextmanager
from pathlib import Path


ROUTE = set("request agent socket workspace tab pane terminal cwd revision".split())
WORKFLOW = "task-v1"
PROGRESS = set("status phase checkpoint authority git current_route outstanding target evidence exploration delivery".split())
STATUSES = "pending ready in_progress waiting blocked accepted completed cancelled".split()
PHASES = "design planning implementation verification review exploration acceptance delivery".split()


def require(condition):
    if not condition:
        raise ValueError("invalid record or operation")


def matches_recovery(intent, lead, base):
    common = {"request", "action", "session", "base"}
    require(intent.keys() in (common | {"thread"}, common | {"delivery", "evidence"}))
    require(type(intent["base"]) is int and intent["action"] in ("open", "resume"))
    identifier(intent["session"])
    if not lead or intent["request"] != lead["request"] or intent["base"] != base:
        return False
    if "thread" in lead:
        return intent.get("thread") == lead["thread"]
    if intent["action"] != "open" or "thread" in intent:
        return False
    summary(intent["evidence"])
    return intent["delivery"] == ("undelivered" if "sending" in lead else "unsent")


def change(record, args, body):
    lead = record.get("lead", {})
    if record.get("status") in ("cancelled", "completed"):
        return False
    if "recovery" in record:
        # Keep progress and appointments frozen until the exact attempt is
        # reconciled. A receiver can still probe storage during restoration.
        if args.operation != "settle" or args.actor != "start" or body != record["recovery"]:
            return False
        require(type(body["base"]) is int)
        del record["recovery"]
    elif args.operation == "settle":
        return False
    elif args.operation == "recover":
        if args.actor != "start" or not matches_recovery(body, lead, record["version"]):
            return False
        if "thread" not in lead:
            # This interrupted route cannot receive a prompt or a late receipt,
            # even after the child reopens and the reservation is settled.
            lead["stopped"] = body["evidence"]
        record["recovery"] = body
    elif args.operation == "save":
        owner = lead["request"] if "thread" in lead else "start"
        if args.actor != owner:
            return False
        if lead and "thread" not in lead:
            if body.pop("request", None) != lead["request"]:
                return False
            if body.get("status") not in ("waiting", "blocked", "cancelled"):
                return False
            require(body.keys() == {"status", "checkpoint"})
        require("checkpoint" in body and body.keys() <= PROGRESS)
        record.update(body)
    elif args.actor != "start":
        return False
    elif args.operation in ("claim", "replace"):
        if args.operation == "replace":
            if not lead or body.pop("previous") != lead["request"]:
                return False
            if "sending" in lead and "stopped" not in lead:
                if body.pop("delivery", None) != "undelivered":
                    return False
                summary(body.pop("evidence"))
        elif lead or record["status"] != "ready":
            return False
        require(body.keys() == ROUTE and body["request"] != "start")
        if body["request"] in record["requests"]:
            return False
        record["requests"].append(body["request"])
        record["lead"] = body
    elif args.operation == "send":
        require(body.keys() == ROUTE)
        if lead != body:
            return False
        lead["sending"] = True
    else:
        require(args.operation == "ack" and body.keys() == ROUTE | {"thread"})
        expected = dict(body)
        del expected["thread"]
        if lead != dict(expected, sending=True):
            return False
        record["lead"] = body
    record["version"] += 1
    return True


def git(root, *args):
    return subprocess.check_output(["git", "-C", root, *args], stderr=subprocess.DEVNULL)


def project(root):
    require(root.is_absolute() and root.resolve(strict=True) == root)
    require(git(root, "rev-parse", "--show-toplevel") == os.fsencode(root) + b"\n")
    common = git(root, "rev-parse", "--path-format=absolute", "--git-common-dir")
    return os.fsdecode(common[:-1])


def check_location(root, task):
    require(not git(root, "ls-files", "--", ".task"))
    git(root, "check-ignore", "-q", "--", ".task/")
    git(root, "check-ignore", "-q", "--", f".task/tasks/{task}/task.json")
    for item in git(root, "worktree", "list", "--porcelain", "-z").split(b"\0"):
        if item.startswith(b"worktree "):
            other = Path(os.fsdecode(item[9:]))
            if other != root:
                require(other.resolve(strict=True) == other)
                with directory(other) as checkout:
                    try:
                        with directory(".task", checkout) as local:
                            try:
                                os.stat("owner.json", dir_fd=local, follow_symlinks=False)
                            except FileNotFoundError:
                                with directory("tasks", local) as tasks:
                                    os.stat(task, dir_fd=tasks, follow_symlinks=False)
                    except FileNotFoundError:
                        continue
                    raise ValueError("duplicate Task directory")


@contextmanager
def directory(name, parent=None):
    fd = os.open(name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=parent)
    try:
        yield fd
    finally:
        os.close(fd)


def create(name, parent):
    try:
        os.mkdir(name, 0o700, dir_fd=parent)
        return True
    except FileExistsError:
        return False


def write(fd, name, value):
    handle = os.open(name, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600, dir_fd=fd)
    with os.fdopen(handle, "w") as file:
        json.dump(value, file, sort_keys=True)
        file.flush()
        os.fsync(file.fileno())


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs))
    return result


def read(fd, name):
    handle = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
    with os.fdopen(handle) as file:
        info = os.fstat(handle)
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1)
        return json.load(file, object_pairs_hook=unique)


def identifier(value):
    require(isinstance(value, str) and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,127}", value))


def summary(value):
    require(isinstance(value, str) and value.strip() and value.isprintable() and len(value) <= 1024)


def validate(record, args, common):
    require(record["workflow"] == WORKFLOW)
    require(record["root"] == str(args.root) and record["project"] == common)
    require(record["task"] == args.task and type(record["version"]) is int and record["version"] > 0)
    fields = {"root", "project", "task", "version", "workflow", "requests", "lead", "recovery"}
    require(record.keys() <= fields | PROGRESS)
    require(record["status"] in STATUSES and record["phase"] in PHASES)
    for field in (record.keys() & PROGRESS) - {"checkpoint"}:
        summary(record[field])
    checkpoint = record["checkpoint"]
    require(checkpoint.keys() == {"summary", "pending", "decisions", "blockers", "next"})
    summary(checkpoint["summary"])
    summary(checkpoint["next"])
    for key in ("pending", "decisions", "blockers"):
        require(isinstance(checkpoint[key], list))
        for value in checkpoint[key]:
            summary(value)

    if "recovery" in record:
        require(record["status"] not in ("completed", "cancelled"))
        require(matches_recovery(record["recovery"], record["lead"], record["version"] - 1))

    requests = record["requests"]
    require(isinstance(requests, list) and len(requests) == len(set(requests)))
    for request in requests:
        identifier(request)
        require(request != "start")
    require(bool(requests) == ("lead" in record))
    if requests:
        lead = record["lead"]
        pending = ROUTE | ({"sending"} if "sending" in lead else set())
        require(lead.keys() in (pending, pending | {"stopped"}, ROUTE | {"thread"}))
        if "recovery" in record and "thread" not in lead:
            require(lead["stopped"] == record["recovery"]["evidence"])
        require(lead.get("sending", True) is True and lead["request"] == requests[-1])
        for field in lead.keys() - {"sending"}:
            summary(lead[field])
        require(os.path.isabs(lead["cwd"]) and os.path.isabs(lead["socket"]))


def transact(fd, initial, args, body, common):
    fcntl.flock(fd, fcntl.LOCK_EX)
    if initial is None:
        record = read(fd, "task.json")
        validate(record, args, common)
        if args.version != record["version"]:
            return 3, record
        if args.operation == "probe":
            require(body == {})
            lead = record.get("lead", {})
            if (lead.get("request") != args.actor or "stopped" in lead
                    or not ("thread" in lead or "sending" in lead)
                    or record["status"] in ("completed", "cancelled")):
                return 3, record
            # Exercise the receiving process's directory permissions without
            # advancing the version or writing progress before acknowledgement.
            source, destination = uuid.uuid4().hex, uuid.uuid4().hex
            write(fd, source, {})
            write(fd, destination, {})
            os.replace(source, destination, src_dir_fd=fd, dst_dir_fd=fd)
            os.unlink(destination, dir_fd=fd)
            return 0, record
        if not change(record, args, body):
            return 3, record
        validate(record, args, common)
    else:
        record = initial
    temp = uuid.uuid4().hex
    write(fd, temp, record)
    os.replace(temp, "task.json", src_dir_fd=fd, dst_dir_fd=fd)
    return 0, record


def update(args, body):
    identifier(args.task)
    require(isinstance(body, dict) and args.version >= 0)
    require(not any(k in os.environ for k in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR")))
    common = project(args.root)
    require(project(Path(os.fsdecode(git(".", "rev-parse", "--show-toplevel")[:-1]))) == common)
    initial = None
    if args.version == 0:
        require(args.operation == "save" and body.pop("workflow") == WORKFLOW)
        initial = dict(root=str(args.root), project=common, task=args.task,
                       version=0, workflow=WORKFLOW, requests=[])
        require(change(initial, args, body))
        validate(initial, args, common)
    # Serialize initial namespace reservation across linked checkouts. Normal
    # updates lock only the stable Task directory, never the replaced inode.
    with directory(common) as repo, directory(args.root) as root:
        if args.version == 0:
            fcntl.flock(repo, fcntl.LOCK_EX)
        check_location(args.root, args.task)
        fresh = args.version == 0 and create(".task", root)
        with directory(".task", root) as local:
            owner = dict(project=common, root=str(args.root))
            if fresh:
                write(local, "owner.json", owner)
                os.mkdir("tasks", 0o700, dir_fd=local)
            require(read(local, "owner.json") == owner)
            with directory("tasks", local) as tasks:
                new = args.version == 0 and create(args.task, tasks)
                with directory(args.task, tasks) as fd:
                    return transact(fd, initial if new else None, args, body, common)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("task")
    parser.add_argument("operation", choices=["claim", "replace", "send", "ack", "save", "probe",
                                               "recover", "settle"])
    parser.add_argument("version", type=int)
    parser.add_argument("actor")
    parser.add_argument("--version-only", action="store_true", help="short output on successful save")
    args = parser.parse_args()
    try:
        require(not args.version_only or args.operation == "save")
        code, record = update(args, json.load(sys.stdin, object_pairs_hook=unique))
    except (ValueError, OSError, KeyError, TypeError, AttributeError, subprocess.CalledProcessError):
        print("Blocked: expected task-v1. Check project, exclusion, operation and record. Preserve legacy records.", file=sys.stderr)
        return 2
    print(json.dumps({"version": record["version"]} if args.version_only and code == 0 else record))
    return code


if __name__ == "__main__":
    sys.exit(main())
