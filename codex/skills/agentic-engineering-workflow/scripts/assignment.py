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
PROGRESS = set("status phase authority git dependencies questions reason next evidence exploration delivery".split())
TASK_WORKFLOW = "task-v2"
TASK_PHASES = "design planning implementation verification review exploration acceptance delivery".split()


def require(condition):
    if not condition:
        raise ValueError("invalid record or operation")


def change(record, args, body):
    task_only = "workflow" in record
    require(not (task_only and args.work))
    coordinator = record.get("lead", {})
    if args.work:
        if "thread" not in coordinator or args.actor != coordinator["request"]:
            return False
    elif args.operation == "save":
        owner = coordinator["request"] if "thread" in coordinator else "start"
        if args.actor != owner:
            return False
    else:
        require(args.actor == "start")

    target = record if not args.work else record["works"].get(args.work, {})
    lead = target.get("lead", {})
    if "cancelled" in (record.get("status"), target.get("status")):
        if args.operation != "save" or body.get("status", "cancelled") != "cancelled":
            return False
    if args.operation == "claim":
        require(body.keys() == ROUTE and body["request"] != "start")
        if body["request"] in record["requests"]:
            return False
        record["requests"].append(body["request"])
        target["lead"] = body
    elif args.operation == "send":
        if body.keys() != ROUTE or lead != body:
            return False
        lead["sending"] = True
    elif args.operation == "ack":
        require(body.keys() == ROUTE | {"thread"})
        expected = dict(body)
        del expected["thread"]
        if lead != dict(expected, sending=True):
            return False
        target["lead"] = body
    else:
        if lead and "thread" not in lead:
            # Only the assigning side can record a hold. Delivery stays unresolved.
            if body.pop("request", None) != lead["request"]:
                return False
            if body.get("status") not in ("waiting", "blocked", "cancelled"):
                return False
            if task_only:
                require({"reason", "checkpoint"} <= body.keys() <=
                        {"status", "reason", "checkpoint", "questions"})
            else:
                require({"reason", "next"} <= body.keys() <= {"status", "reason", "next", "questions"})
        elif args.work and body.pop("request", None) != lead.get("request"):
            return False
        if task_only:
            require(body and body.keys() <= (PROGRESS - {"next"}) | {"checkpoint"})
            if "phase" in body and body["phase"] != record.get("phase"):
                require("checkpoint" in body)
        else:
            require(body and body.keys() <= PROGRESS)
        target.update(body)
    if args.work:
        record["works"][args.work] = target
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
                        with directory(".task", checkout) as local, directory("tasks", local) as tasks:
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


def validate_text(value):
    require(isinstance(value, str) and value.strip() and value.isprintable() and len(value) <= 1024)


def validate_checkpoint(checkpoint):
    require(isinstance(checkpoint, dict))
    require(checkpoint.keys() == {"summary", "pending", "decisions", "blockers", "next"})
    validate_text(checkpoint["summary"])
    validate_text(checkpoint["next"])
    for key in ("pending", "decisions", "blockers"):
        require(isinstance(checkpoint[key], list))
        for item in checkpoint[key]:
            validate_text(item)


def validate(record, args, common):
    require(record["root"] == str(args.root) and record["project"] == common)
    require(record["task"] == args.task and type(record["version"]) is int and record["version"] > 0)
    task_only = "workflow" in record
    if task_only:
        require(record["workflow"] == TASK_WORKFLOW and "works" not in record and "next" not in record)
        require("status" in record and record["phase"] in TASK_PHASES)
        validate_checkpoint(record["checkpoint"])
        works = {}
    else:
        works = record["works"]
    require(isinstance(works, dict) and isinstance(record["requests"], list))
    for request in record["requests"]:
        identifier(request)
    requests = set(record["requests"])
    require(len(requests) == len(record["requests"]))
    for work in works:
        identifier(work)
    for entry in [record, *works.values()]:
        fields = {"root", "project", "task", "version", "requests"} if entry is record else set()
        if entry is record:
            fields.update({"workflow", "checkpoint"} if task_only else {"works"})
        require(entry.keys() <= fields | PROGRESS | {"lead"})
        lead = entry.get("lead")
        if "lead" in entry:
            require(lead.keys() in (ROUTE, ROUTE | {"thread"}, ROUTE | {"sending"}))
            require(lead.get("sending", True) is True and lead["request"] in requests)
            require(os.path.isabs(lead["cwd"]) and os.path.isabs(lead["socket"]))
        for field in (entry.keys() & PROGRESS) | (set(lead or {}) - {"sending"}):
            validate_text(entry[field] if field in PROGRESS else lead[field])
        if "status" in entry:
            require(entry["status"] in "pending ready in_progress waiting blocked accepted completed cancelled".split())
        if not task_only and "phase" in entry:
            phases = ("design planning execution integration exploration delivery" if entry is record
                      else "implementation verification review triage correction")
            require(entry["phase"] in phases.split())


def transact(fd, initial, args, body, common):
    fcntl.flock(fd, fcntl.LOCK_EX)
    if initial is None:
        record = read(fd, "task.json")
        validate(record, args, common)
        if args.version != record["version"] or not change(record, args, body):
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
    if args.work is not None:
        identifier(args.work)
    require(isinstance(body, dict) and args.version >= 0)
    require(not any(k in os.environ for k in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR")))
    common = project(args.root)
    require(project(Path(os.fsdecode(git(".", "rev-parse", "--show-toplevel")[:-1]))) == common)
    initial = None
    if args.version == 0:
        initial = dict(root=str(args.root), project=common, task=args.task, version=0, requests=[])
        if "workflow" in body:
            require(args.operation == "save" and body["workflow"] == TASK_WORKFLOW)
            initial["workflow"] = body.pop("workflow")
        else:
            # Preserve the unversioned invocation contract of pinned Work plans.
            initial["works"] = {}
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
    parser.add_argument("operation", choices=["claim", "send", "ack", "save"])
    parser.add_argument("version", type=int)
    parser.add_argument("actor")
    parser.add_argument("work", nargs="?")
    parser.add_argument("--version-only", action="store_true", help="short output on successful save")
    args = parser.parse_args()
    try:
        require(not args.version_only or args.operation == "save")
        code, record = update(args, json.load(sys.stdin, object_pairs_hook=unique))
    except (ValueError, OSError, KeyError, TypeError, AttributeError, subprocess.CalledProcessError):
        print("Blocked: check project, exclusion, assignment input and record integrity.", file=sys.stderr)
        return 2
    print(json.dumps({"version": record["version"]} if args.version_only and code == 0 else record))
    return code


if __name__ == "__main__":
    sys.exit(main())
