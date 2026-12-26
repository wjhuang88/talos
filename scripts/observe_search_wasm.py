#!/usr/bin/env python3
"""I417 Linux-only test evidence driver. Not a production sandbox or parser loader."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import resource
import shutil
import stat
import subprocess
import tempfile

PREFIX = "wasm::language_execution::search_offline::"
CASES = tuple(PREFIX + name for name in (
    "reject_before_instantiation",
    "replay_local_and_invalid_with_fresh_state",
    "bound_copies_and_memory_growth",
    "separate_fuel_and_absolute_deadline",
    "cancellation_stops_only_its_own_store_and_releases_worker",
    "contract::reject_corpus_drift",
    "contract::reject_payloads_on_bare_terminal_tags",
))
# All syscalls are traced. Unknown calls/path categories are not silently ignored.
NETWORK = set("socket socketpair connect bind listen accept accept4 getsockname getpeername "
              "send sendto sendmsg sendmmsg recv recvfrom recvmsg recvmmsg shutdown "
              "setsockopt getsockopt".split())
MUTATION = set("creat unlink unlinkat rename renameat renameat2 mkdir mkdirat rmdir link linkat "
               "symlink symlinkat chmod fchmod fchmodat chown fchown fchownat lchown truncate "
               "ftruncate utime utimes utimensat futimesat mknod mknodat mount umount2 "
               "setxattr lsetxattr fsetxattr removexattr lremovexattr fremovexattr fallocate "
               "fsync fdatasync sync syncfs sync_file_range".split())
OPEN = {"open", "openat", "openat2"}
OPEN_MUTATION_FLAGS = {"O_WRONLY", "O_RDWR", "O_CREAT", "O_TRUNC", "O_APPEND", "O_TMPFILE"}
# Exact symbolic flags seen in/reviewed for read-only opens. Other named flags
# and numeric bits are not made safe by an O_RDONLY token or an allowed path.
OPEN_READ_FLAGS = {"O_RDONLY", "O_PATH", "O_CLOEXEC", "O_DIRECTORY", "O_NOFOLLOW",
                   "O_NONBLOCK", "O_NOCTTY", "O_LARGEFILE"}
# No dirfd-rooted resolution semantics: an absolute pathname is not evidence
# of a host path if IN_ROOT reinterprets it relative to a directory descriptor.
# BENEATH likewise takes the dirfd as a path boundary and is outside this
# fixed absolute-path receipt contract. Do not infer their effective targets,
# even for denied calls or apparently allowlisted returned descriptors.
OPEN_RESOLVE_FLAGS = {"RESOLVE_NO_XDEV", "RESOLVE_NO_MAGICLINKS", "RESOLVE_NO_SYMLINKS",
                      "RESOLVE_CACHED"}
# The fixed GNU/Linux runner uses ordinary pthread creation. Accept only
# reviewed pthread sharing/TLS/TID flags, not process, cgroup, PID selection,
# tracing or namespace options. Even rejected kernel attempts must fail.
THREAD_FLAGS = {"CLONE_VM", "CLONE_FS", "CLONE_FILES", "CLONE_SYSVSEM", "CLONE_SIGHAND",
                "CLONE_THREAD", "CLONE_SETTLS", "CLONE_PARENT_SETTID", "CLONE_CHILD_CLEARTID"}
THREAD_REQUIRED = {"CLONE_VM", "CLONE_SIGHAND", "CLONE_THREAD"}
# Only reviewed non-mutating memory advice. MADV_REMOVE punches holes in
# file backing storage; hardware/offlining and unknown advice fail closed.
LOCAL_ADVICE = {"MADV_NORMAL", "MADV_RANDOM", "MADV_SEQUENTIAL", "MADV_WILLNEED",
                "MADV_DONTNEED", "MADV_FREE", "MADV_HUGEPAGE", "MADV_NOHUGEPAGE",
                "MADV_DONTDUMP", "MADV_DODUMP"}
TRACE_ADDRESS = r"(?:NULL|0x[0-9a-f]+)"
TRACE_TID_POINTER = rf"(?:{TRACE_ADDRESS}|\[[1-9][0-9]*\])"
PATH_READ = set("access faccessat faccessat2 stat lstat newfstatat statx readlink readlinkat "
                "statfs".split())
FD_READ = set("read readv pread64 preadv preadv2 fstat fstatfs getdents getdents64 lseek".split())
WRITE = set("write writev pwrite64 pwritev pwritev2 sendfile splice tee vmsplice "
            "copy_file_range".split())
# These may operate on process-local memory or scheduling, not access external resources.
LOCAL = set("brk munmap mprotect mremap mincore msync arch_prctl set_tid_address "
            "set_robust_list rseq futex futex_waitv getpid gettid getppid getuid geteuid getgid "
            "getegid getgroups uname sysinfo sched_getaffinity sched_yield sched_getparam "
            "sched_getscheduler getrusage getrlimit clock_gettime clock_getres "
            "clock_nanosleep nanosleep gettimeofday time getrandom rt_sigaction "
            "rt_sigprocmask rt_sigreturn rt_sigpending sigaltstack restart_syscall "
            "exit exit_group close close_range fcntl ioctl dup dup2 dup3 "
            "pipe pipe2 poll ppoll select pselect6 epoll_create1 epoll_ctl epoll_wait "
            "eventfd eventfd2 getcwd".split())
SYSTEM_EXACT = {"/etc/ld.so.cache", "/etc/ld.so.preload", "/dev/null", "/dev/urandom",
                "/proc/cpuinfo", "/proc/meminfo", "/proc/self/maps", "/proc/self/status",
                "/proc/self/auxv", "/proc/thread-self/status", "/proc/sys/vm/mmap_min_addr"}
CALL = re.compile(r"^([a-zA-Z_][a-zA-Z_0-9]*)\((.*)\)\s+=\s+(.*)$")
# strace -yy includes a nested device annotation on character devices. Match
# the complete descriptor, not just the inner '>'; never accept arbitrary nesting.
FD_ANNOTATION = r"<[^<>]+(?:<char [0-9]+:[0-9]+>)?>"
FD_PATH = re.compile(r"\d+<([^<>]+)(?:<char [0-9]+:[0-9]+>)?>")
PATH_AT = {'openat', 'openat2', 'newfstatat', 'statx', 'faccessat', 'faccessat2', 'readlinkat'}
DIRFD = rf'(?:AT_FDCWD(?:{FD_ANNOTATION})?|-?\d+(?:{FD_ANNOTATION})?),\s*'
QUOTED_PATH = r'"([^"\\]*)"(?=,|$)'
SAFE_IOCTL = {'TCGETS', 'TCGETS2', 'TIOCGWINSZ', 'FIONREAD'}
SAFE_FCNTL = {'F_GETFD', 'F_GETFL', 'F_GETLK', 'F_GETLK64', 'F_GETOWN', 'F_GETSIG', 'F_GETPIPE_SZ', 'F_GET_SEALS'}
OUTPUT_FD = re.compile(r"^[12]<(?:pipe:\[\d+\]|/dev/null(?:<char 1:3>)?)>,")


class InvalidObservation(Exception):
    """The observation is not qualifying; never include raw trace content."""


def require(condition, label):
    if not condition:
        raise InvalidObservation(label)


def traversal(path):
    return any(part in {".", ".."} for part in path.split("/"))


def path_category(path, executable, output_paths=()):
    if traversal(path):
        return None
    if path in output_paths:
        return "test-output-file"
    if path == str(executable):
        return "executable"
    if path in SYSTEM_EXACT or re.fullmatch(r"/proc/\d+/(maps|status|auxv)", path):
        return "host-runtime"
    if path.startswith(("/lib/", "/lib64/", "/usr/lib/", "/usr/lib64/")):
        return "host-library"
    if path.startswith("/sys/devices/system/cpu/"):
        return "host-cpu"
    if re.fullmatch(r"pipe:\[\d+\]", path):
        return "test-pipe"
    return None


def open_flag_category(name, args):
    # Match the exact flag field, never a substring in the path or other fields.
    # strace 6.8 decodes open/openat as flags[, mode] and openat2 as
    # {flags=..., [mode=..., ]resolve=...}, size. Only the known 24-byte how
    # layout qualifies; extension bytes, pointers, truncation and unknown bits fail.
    path = re.match((DIRFD if name in PATH_AT else "") + QUOTED_PATH, args)
    if not path:
        return "unsafe-open-flags"
    tail = args[path.end():]
    if name == "openat2":
        fields = re.fullmatch(r",\s*\{flags=([^,{}]+)(?:,\s*mode=([0-7]+))?,\s*resolve=([^,{}]+)\},\s*24", tail)
        if not fields:
            return "unsafe-open-flags"
        flag_text, mode, resolution = fields.groups()
    else:
        fields = re.fullmatch(r",\s*([^,{}]+)(?:,\s*([0-7]+))?", tail)
        if not fields:
            return "unsafe-open-flags"
        flag_text, mode = fields.groups()
        resolution = "0"
    flags = flag_text.split("|")
    if set(flags) & OPEN_MUTATION_FLAGS:
        return "filesystem-mutation"
    if (len(flags) != len(set(flags)) or not set(flags) <= OPEN_READ_FLAGS or
            not set(flags) & {"O_RDONLY", "O_PATH"} or
            (mode is not None and (name != "openat2" or any(ch != "0" for ch in mode)))):
        return "unsafe-open-flags"
    resolve = resolution.split("|")
    if resolution != "0" and (len(resolve) != len(set(resolve)) or
                              not set(resolve) <= OPEN_RESOLVE_FLAGS):
        return "unsafe-open-flags"
    return None


# I417 redacted lexical provenance helper. Diagnostic only; never changes
# the original classifier or acceptance.
PROVENANCE_CALLS = frozenset({"open", "openat", "openat2", "statx", "newfstatat",
                              "stat", "lstat", "fstat", "read", "lseek"})
PROVENANCE_FD = r'[0-9]+<(/[^<>"\\\x00-\x20\x7f]+)>'
PROVENANCE_STAT_FLAGS = {"AT_EMPTY_PATH", "AT_SYMLINK_NOFOLLOW", "AT_NO_AUTOMOUNT"}
PROVENANCE_STATX_FLAGS = PROVENANCE_STAT_FLAGS | {
    "AT_STATX_SYNC_AS_STAT", "AT_STATX_FORCE_SYNC", "AT_STATX_DONT_SYNC"}
PROVENANCE_STATX_MASK = {"STATX_TYPE", "STATX_MODE", "STATX_NLINK", "STATX_UID",
                         "STATX_GID", "STATX_ATIME", "STATX_MTIME", "STATX_CTIME",
                         "STATX_INO", "STATX_SIZE", "STATX_BLOCKS", "STATX_BASIC_STATS",
                         "STATX_BTIME", "STATX_ALL", "STATX_MNT_ID", "STATX_DIOALIGN"}
PROVENANCE_PAYLOAD = r"(?:\{[^\r\n]*\}|NULL|0x[0-9a-f]+)"


def parse_membership(raw):
    """Strict single unified snapshot; no path normalization or mount lookup."""
    if len(raw) > 4096:
        return None
    match = re.fullmatch(rb"0::(/(?:[A-Za-z0-9._-]+(?:/[A-Za-z0-9._-]+)*)?)\n?", raw)
    if not match:
        return None
    group = match.group(1).decode("ascii")
    if group != "/" and (len(group[1:].split("/")) > 16 or traversal(group)):
        return None
    return group


def membership_snapshot():
    try:
        with open("/proc/self/cgroup", "rb") as source:
            return parse_membership(source.read(4097))
    except OSError:
        return None


def provenance_candidates(before, after, root_tid):
    """Private lexical dictionary only, unavailable if the snapshot changed."""
    if (before is None or before != after or type(root_tid) is not int or
            not 0 < root_tid <= 2**31 - 1):
        return None
    # Constrain even synthetic callers to the same bounded snapshot grammar.
    if not before.isascii() or parse_membership(("0::" + before).encode("ascii")) != before:
        return None
    group = "/sys/fs/cgroup" + ("" if before == "/" else before)
    labels = {"/proc/self/cgroup": "self-cgroup", group + "/cgroup.controllers": "v2-controllers"}
    while True:
        labels[group + "/cpu.max"] = "v2-cpu-max"
        if group == "/sys/fs/cgroup":
            break
        group = group.rsplit("/", 1)[0]
    return labels, f"/proc/{root_tid}/cgroup"


def provenance_stat_path(name, args):
    """Return (request, descriptor), requiring exact reviewed stat flags."""
    if name == "fstat":
        fd = re.fullmatch(PROVENANCE_FD + r",\s*" + PROVENANCE_PAYLOAD, args)
        return (None, fd.group(1)) if fd else (None, None)
    path = re.match((DIRFD if name in PATH_AT else "") + QUOTED_PATH, args)
    if not path:
        return None, None
    requested, tail = path.group(1), args[path.end():]
    if name in {"stat", "lstat"}:
        return ((requested, None) if requested.startswith("/") and
                re.fullmatch(r",\s*" + PROVENANCE_PAYLOAD, tail) else (None, None))
    if name == "statx":
        flags = re.fullmatch(r",\s*([^,]+),\s*([^,]+),\s*" + PROVENANCE_PAYLOAD, tail)
        allowed = PROVENANCE_STATX_FLAGS
        if flags:
            mask = flags.group(2).split("|")
            if len(mask) != len(set(mask)) or not set(mask) <= PROVENANCE_STATX_MASK:
                return None, None
    else:
        flags = re.fullmatch(r",\s*" + PROVENANCE_PAYLOAD + r",\s*([^,]+)", tail)
        allowed = PROVENANCE_STAT_FLAGS
    if not flags:
        return None, None
    tokens = flags.group(1).split("|")
    if flags.group(1) != "0" and (len(tokens) != len(set(tokens)) or not set(tokens) <= allowed):
        return None, None
    if len(set(tokens) & {"AT_STATX_SYNC_AS_STAT", "AT_STATX_FORCE_SYNC",
                          "AT_STATX_DONT_SYNC"}) > 1:
        return None, None
    if requested.startswith("/"):
        return requested, None
    if requested == "" and "AT_EMPTY_PATH" in tokens:
        fd = re.match(PROVENANCE_FD + r',\s*""(?=,)', args)
        return (None, fd.group(1)) if fd else (None, None)
    return None, None


def provenance_row(name, args, result, candidates):
    """Return only fixed enums for an already-unexpected unclassified event."""
    denied = re.fullmatch(r"-1 [A-Z][A-Z0-9_]*(?: \([^\r\n]*\))?", result)
    if name not in PROVENANCE_CALLS:
        return None
    requested = descriptor = None
    outcome = "denied" if denied else "unavailable"
    if name in OPEN:
        if open_flag_category(name, args) is not None:
            return None
        path = re.match((DIRFD if name in PATH_AT else "") + QUOTED_PATH, args)
        if path and path.group(1).startswith("/"):
            requested = path.group(1)
        returned = re.fullmatch(PROVENANCE_FD, result)
        if returned:
            descriptor, outcome = returned.group(1), "success"
    elif name in {"read", "lseek"}:
        if name == "read":
            fd = re.fullmatch(PROVENANCE_FD + r',\s*(?:""(?:\.\.\.)?|NULL|0x[0-9a-f]+),\s*[0-9]+', args)
        else:
            fd = re.fullmatch(PROVENANCE_FD + r",\s*-?[0-9]+,\s*SEEK_(?:SET|CUR|END|DATA|HOLE)", args)
        if fd:
            descriptor = fd.group(1)
        if re.fullmatch(r"[0-9]+", result):
            outcome = "success"
    else:
        requested, descriptor = provenance_stat_path(name, args)
        if result == "0":
            outcome = "success"
    if candidates is None or outcome == "unavailable":
        return (name, "unavailable", "unavailable", outcome, "unavailable")
    labels, root_alias = candidates
    # Only the verified initial root's resolved descriptor can be the numeric
    # self alias; a literal numeric requested pathname is never a self request.
    actual = "/proc/self/cgroup" if descriptor == root_alias else descriptor
    request_label = labels.get(requested, "other") if requested is not None else "unavailable"
    descriptor_label = labels.get(actual, "other") if actual is not None else "unavailable"
    if requested is not None and traversal(requested):
        request_label = "other"
    match = "unavailable"
    if name in OPEN and outcome == "success" and requested is not None and actual is not None:
        match = "match" if requested == actual else "mismatch"
    return name, request_label, descriptor_label, outcome, match


def reviewed_quota_read(name, args, result, candidates):
    """Only source-backed read shapes in the fixed synthetic receipt contract.

    This is a per-event disposition, not evidence of exact stack or mount
    identity; it is never a production sandbox permission.
    """
    if candidates is None:
        return False
    labels, root_alias = candidates

    def quota_fd(path):
        return path == root_alias or labels.get(path) == "v2-cpu-max"

    if name == "openat":
        match = re.fullmatch(DIRFD + QUOTED_PATH + r",\s*(O_RDONLY\|O_CLOEXEC|O_CLOEXEC\|O_RDONLY)", args)
        if not match or open_flag_category(name, args) is not None:
            return False
        requested = match.group(1)
        category = labels.get(requested)
        if category not in {"self-cgroup", "v2-cpu-max"}:
            return False
        returned = re.fullmatch(PROVENANCE_FD, result)
        if returned:
            expected = root_alias if category == "self-cgroup" else requested
            return returned.group(1) == expected
        return category == "v2-cpu-max" and bool(
            re.fullmatch(r"-1 [A-Z][A-Z0-9_]*(?: \([^\r\n]*\))?", result))
    if name == "read":
        matched = re.fullmatch(PROVENANCE_FD + r',\s*(?:""(?:\.\.\.)?|NULL|0x[0-9a-f]+),\s*([0-9]+)', args)
        return bool(matched and quota_fd(matched.group(1)) and re.fullmatch(r"[0-9]+", result)
                    and int(result) <= int(matched.group(2)))
    if name == "lseek":
        matched = re.fullmatch(PROVENANCE_FD + r",\s*-?[0-9]+,\s*SEEK_(?:SET|CUR|END)", args)
        return bool(matched and quota_fd(matched.group(1)) and re.fullmatch(r"[0-9]+", result))
    if name == "statx" and result == "0":
        requested, descriptor = provenance_stat_path(name, args)
        return (labels.get(requested) == "v2-controllers" and descriptor is None or
                requested is None and quota_fd(descriptor))
    return False


def redacted_provenance_summary(rows, unexpected_categories):
    """Validate counts against actual unexpected events; no input keys escape."""
    expected = {name: unexpected_categories.get(name + ":unclassified", 0)
                for name in PROVENANCE_CALLS}
    counts = Counter()
    observed = Counter()
    labels = {"self-cgroup", "v2-controllers", "v2-cpu-max", "other", "unavailable"}
    for row in rows:
        if (row is None or len(row) != 5 or row[0] not in PROVENANCE_CALLS or
                row[1] not in labels or row[2] not in labels or
                row[3] not in {"success", "denied", "unavailable"} or
                row[4] not in {"match", "mismatch", "unavailable"}):
            raise InvalidObservation("provenance-row-invalid")
        counts[row] += 1
        observed[row[0]] += 1
        require(observed[row[0]] <= expected[row[0]], "provenance-count-drift")
    require(all(observed[name] == count for name, count in expected.items()),
            "provenance-count-drift")
    residual = sum(unexpected_categories.values()) - sum(expected.values())
    return {"rows": [{"syscall": name, "requested": req, "descriptor": fd, "outcome": outcome,
                      "match": match, "count": count}
                     for (name, req, fd, outcome, match), count in sorted(counts.items())],
            "residual": residual}



def ordinary_thread(name, args):
    # strace 6.8 renders legacy clone fields and the clone3 input struct,
    # followed by a possible changed parent_tid output. Reject unknown fields,
    # nonzero exit signals and sizes past the known clone_args layouts.
    if name == "clone":
        match = re.fullmatch(
            rf"child_stack={TRACE_ADDRESS},\s*flags=([^,{{}}]+)"
            rf"(?:,\s*parent_tid={TRACE_TID_POINTER})?"
            rf"(?:,\s*tls={TRACE_ADDRESS})?"
            rf"(?:,\s*child_tidptr={TRACE_ADDRESS})?", args)
    else:
        match = re.fullmatch(
            rf"\{{flags=([^,{{}}]+)"
            rf"(?:,\s*child_tid={TRACE_ADDRESS})?"
            rf"(?:,\s*parent_tid={TRACE_ADDRESS})?"
            rf",\s*exit_signal=0,\s*stack={TRACE_ADDRESS},\s*stack_size=(?:0x[0-9a-f]+|[0-9]+)"
            rf"(?:,\s*tls={TRACE_ADDRESS})?\}}"
            rf"(?:\s*=>\s*\{{parent_tid={TRACE_TID_POINTER}\}})?,\s*(?:64|80|88)", args)
    if not match:
        return False
    flags = match.group(1).split("|")
    return (len(flags) == len(set(flags)) and THREAD_REQUIRED <= set(flags) <= THREAD_FLAGS)


def classify(name, args, executable, count, output_paths=(), result=None, control=False):
    if name in NETWORK:
        return "network-attempt"
    if name in MUTATION:
        return "filesystem-mutation"
    if name in OPEN:
        flag_category = open_flag_category(name, args)
        if flag_category is not None:
            return flag_category
    if name in OPEN or name in PATH_READ:
        matched = re.match((DIRFD if name in PATH_AT else "") + QUOTED_PATH, args)
        if not matched:
            return "unexpected-path"
        path = matched.group(1)
        if path == "":
            annotated = FD_PATH.match(args)
            path = (annotated.group(1) if name in PATH_AT and annotated and
                    "AT_EMPTY_PATH" in args else None)
        elif not path.startswith("/"):
            # A pathname that looks like a strace pipe annotation is still a
            # relative filename. Only actual FD annotations may name test pipes.
            # Do not resolve arbitrary relative requests against a directory FD.
            return "unexpected-path"
        if path is None or traversal(path):
            return "unexpected-path"
        category = path_category(path, executable, output_paths)
        # A successful read-open from a reviewed path must also have an annotated,
        # reviewed descriptor destination. Do not infer it from the supplied name.
        if name in OPEN and result is not None and not result.startswith("-1 "):
            descriptor = FD_PATH.match(result)
            if not descriptor:
                return "unexpected-path"
            actual = descriptor.group(1)
            if traversal(actual) or (category and not path_category(actual, executable, output_paths)):
                return "unexpected-path"
        return category or "unclassified"
    if name in FD_READ:
        match = FD_PATH.match(args)
        return (path_category(match.group(1), executable, output_paths) or "unclassified"
                if match else "unclassified")
    if name in WRITE:
        match = FD_PATH.match(args)
        output = OUTPUT_FD.match(args) or (
            args.startswith(("1<", "2<")) and match and match.group(1) in output_paths)
        return "test-output" if name in {"write", "writev"} and output else "filesystem-mutation"
    if name == "madvise":
        advice = re.fullmatch(rf"{TRACE_ADDRESS},\s*[0-9]+,\s*([A-Z0-9_]+)", args)
        if not advice:
            return "unclassified"
        if advice.group(1) == "MADV_REMOVE":
            return "filesystem-mutation"
        return "local" if advice.group(1) in LOCAL_ADVICE else "unclassified"
    if name == "mmap":
        mapping = re.fullmatch(rf"[^,]+,\s*[^,]+,\s*[^,]+,\s*([^,]+),\s*(-?\d+(?:{FD_ANNOTATION})?),\s*[^,]+", args)
        if not mapping:
            return "unclassified"
        flags, descriptor = mapping.groups()
        flags = {flag.strip() for flag in flags.split("|")}
        # Reject the shared-file mapping itself, even if read-only or denied. Thus
        # no accepted receipt can later enable writes on such a mapping via mprotect,
        # regardless of per-thread trace ordering or subsequent address reuse.
        if flags & {"MAP_ANONYMOUS", "MAP_ANON"}:
            return "local-memory" if descriptor == "-1" else "unclassified"
        if flags & {"MAP_SHARED", "MAP_SHARED_VALIDATE"}:
            return "filesystem-mutation"
        match = FD_PATH.fullmatch(descriptor)
        return (path_category(match.group(1), executable, output_paths) or "unclassified"
                if "MAP_PRIVATE" in flags and match else "unclassified")
    if name == "execve":
        return ("initial-exec" if count == 1 and args.startswith(f'"{executable}",')
                and result in {None, "0"}
                else "unexpected-process")
    if name in {"clone", "clone3"}:
        return "thread" if ordinary_thread(name, args) else "unexpected-process"
    if name == "prctl":
        return "thread-name" if args.startswith("PR_SET_NAME,") else "unclassified"
    if name == "prlimit64":
        # PID 0, new-limit NULL is a self query only. Even denied setters or
        # queries targeting another process are not local test effects.
        return ("self-limit-query" if re.fullmatch(r"0,\s*RLIMIT_[A-Z0-9_]+,\s*NULL,\s*.+", args)
                else "unsafe-process-control")
    # An allowlisted FD is not authorization for an arbitrary ioctl/fcntl operation.
    # The positive control may inspect its own Python startup or AF_UNIX control FD,
    # but even there an unknown or mutating control is rejected.
    if name in {"fcntl", "ioctl", "dup", "dup2", "dup3"}:
        match = FD_PATH.match(args)
        if name in {"fcntl", "ioctl"}:
            operation = re.match(rf"-?\d+(?:{FD_ANNOTATION})?,\s*([A-Z0-9_]+)(?:,\s*(.*))?$", args)
            if not operation:
                return "unsafe-fd-control"
            command, argument = operation.groups()
            safe = (command in SAFE_IOCTL if name == "ioctl" else
                    command in SAFE_FCNTL or (command == "F_SETFD" and argument in {"FD_CLOEXEC", "0"}))
            if not safe:
                return "unsafe-fd-control"
        return ("local-fd-control" if match and (control or path_category(match.group(1), executable, output_paths))
                else "unclassified")
    if name in LOCAL:
        return "local"
    return "unclassified"


EFFECT_KEYS = ("memfd_create:unclassified", "mmap:unclassified",
               "fcntl:unsafe-fd-control", "write:filesystem-mutation")
MEMFD_SHAPE = r"[0-9]+</memfd:[A-Za-z0-9_.-]{1,249}(?: \(deleted\))?>"


# strace v6.8 src/util.c prints "(deleted)" AFTER the closing bracket.
# Parse separately from the historical labels. Never use this for admission.
EFFECT_FD = r"([0-9]+(?:<[^<>\r\n]+>(?:\(deleted\))?)?)"


def effect_details(key, args, result):
    fd = None
    detail = "unknown"
    if key == EFFECT_KEYS[0]:
        match = re.fullmatch(EFFECT_FD, result)
        if match:
            fd = match[1]
            detail = "fd-returned"
    elif key == EFFECT_KEYS[1]:
        match = re.fullmatch(r"(?:NULL|0x[0-9a-f]+), [0-9]+, PROT_[A-Z_]+(?:\|PROT_[A-Z_]+)*, "
                             r"(MAP_PRIVATE|MAP_SHARED)(?:\|MAP_FIXED)?, " + EFFECT_FD +
                             r", (?:0|0x[0-9a-f]+)", args)
        if match:
            fd = match[2]
            detail = "private" if match[1] == "MAP_PRIVATE" else "shared"
    elif key == EFFECT_KEYS[2]:
        match = re.fullmatch(EFFECT_FD + r", (F_GETFD|F_GETFL|F_GET_SEALS|F_ADD_SEALS, F_SEAL_[A-Z_]+(?:\|F_SEAL_[A-Z_]+)*)", args)
        if match:
            fd = match[1]
            command = match[2]
            if command == "F_GETFD":
                detail = "getfd-cloexec" if result == "0x1 (flags FD_CLOEXEC)" else "getfd-other"
            elif command == "F_GETFL":
                detail = "getfl"
            elif command == "F_GET_SEALS":
                detail = "get-seals"
            else:
                seals = command.removeprefix("F_ADD_SEALS, ").split("|")
                expected = {"F_SEAL_GROW", "F_SEAL_SHRINK", "F_SEAL_WRITE", "F_SEAL_SEAL"}
                detail = "add-seals"
                if result == "0" and len(seals) == 4 and set(seals) == expected:
                    detail = "four-seals-returned-zero"
    elif key == EFFECT_KEYS[3]:
        match = re.fullmatch(EFFECT_FD + r', ""(?:\.\.\.)?, ([0-9]{1,20})', args)
        if match:
            fd = match[1]
            if re.fullmatch(r"[0-9]{1,20}", result):
                if int(result) == int(match[2]):
                    detail = "full-write"
                elif int(result) < int(match[2]):
                    detail = "short-write"
    if fd is None:
        return "unknown", detail
    if fd.isdecimal():
        return "bare", detail
    if re.fullmatch(r"[0-9]+</memfd:wasm-memory-image>\(deleted\)", fd):
        return "image-label-external-marker", detail
    if re.fullmatch(r"[0-9]+</memfd:[A-Za-z0-9_.-]{1,249}>(?:\(deleted\))?", fd):
        return "memfd-label", detail
    return "other-annotation", detail


def effect_shape(key, args, result):
    """Lexical telemetry only. No descriptor identity or acceptance inference."""
    denied = re.fullmatch(r"-1 [A-Z][A-Z0-9_]*(?: \([^\r\n]*\))?", result)
    outcome = "denied" if denied else "unknown"
    operation = "unknown"
    if key == EFFECT_KEYS[0]:
        if re.fullmatch(MEMFD_SHAPE, result):
            outcome = "returned-memfd-shape"
        if re.fullmatch(r'""\.\.\., MFD_CLOEXEC\|MFD_ALLOW_SEALING', args):
            operation = "sealable-create"
    elif key == EFFECT_KEYS[1]:
        match = re.fullmatch(r"(?:NULL|0x[0-9a-f]+), [0-9]+, PROT_[A-Z_]+(?:\|PROT_[A-Z_]+)*, "
                             r"(MAP_PRIVATE|MAP_SHARED)(?:\|MAP_FIXED)?, " + MEMFD_SHAPE +
                             r", (?:0|0x[0-9a-f]+)", args)
        if match:
            operation = "private-memfd-shape" if match[1] == "MAP_PRIVATE" else "shared-memfd-shape"
        if re.fullmatch(r"0x[0-9a-f]+", result):
            outcome = "mapped"
    elif key == EFFECT_KEYS[2]:
        if re.fullmatch(MEMFD_SHAPE + r", F_ADD_SEALS, F_SEAL_[A-Z_]+(?:\|F_SEAL_[A-Z_]+)*", args):
            operation = "add-seals-memfd-shape"
        elif re.fullmatch(MEMFD_SHAPE + r", F_GET_SEALS", args):
            operation = "get-seals-memfd-shape"
        if re.fullmatch(r"[0-9]+(?: \(seals [A-Z_|]+\))?", result):
            outcome = "returned"
    elif key == EFFECT_KEYS[3]:
        match = re.fullmatch(MEMFD_SHAPE + r', "(?:[^"\\\r\n]|\\.)*"(?:\.\.\.)?, ([0-9]{1,20})', args)
        if match:
            operation = "write-memfd-shape"
            if re.fullmatch(r"[0-9]{1,20}", result):
                if int(result) == int(match[1]):
                    outcome = "complete"
                elif int(result) < int(match[1]):
                    outcome = "partial"
    return operation, outcome


def observe_traces(files, executable, *, control=False, output_paths=(), control_dir=None,
                   private_root=None, on_unexpected=None, on_effect=None):
    require(bool(files), "missing-trace")
    require(len(files) <= 128, "too-many-tracees")
    counts = Counter()
    unexpected = Counter()
    control_seen = Counter()
    control_attempts = Counter()
    unexpected_categories = Counter()
    path_rejections = Counter()
    total = 0
    tids = set()
    children = set()
    initial_tid = None
    for file in files:
        suffix = file.name.rsplit(".", 1)[-1]
        require(suffix.isdecimal() and int(suffix) > 0, "invalid-trace-tid")
        tid = int(suffix)
        require(tid not in tids, "duplicate-trace-tid")
        tids.add(tid)
        require(0 < file.stat().st_size <= 8 * 1024 * 1024, "trace-size")
        ended = False
        pending = None
        for line in file.read_text(encoding="utf-8").splitlines():
            if line == "+++ exited with 0 +++":
                require(not ended and pending is None, "invalid-trace-termination")
                ended = True
                continue
            require(not ended, "event-after-exit")
            if line.startswith("--- SIG") and line.endswith(" ---"):
                counts["signal"] += 1
                continue
            if line.endswith("<unfinished ...>"):
                require(pending is None, "nested-unfinished-syscall")
                pending = line.removesuffix("<unfinished ...>")
                continue
            if line.startswith("<... "):
                name, _, remainder = line[5:].partition(" resumed>")
                require(pending is not None and pending.startswith(name + "(") and remainder,
                        "unmatched-resumed-syscall")
                line, pending = pending + remainder, None
            match = CALL.fullmatch(line)
            require(match is not None, "unparsed-trace-event")
            name, args, result = match.groups()
            total += 1
            counts["syscalls"] += 1
            counts["failed-syscalls"] += result.startswith("-1 ")
            category = classify(name, args, executable, counts["initial-exec"] + 1, output_paths,
                                result=result, control=control)
            counts[category] += 1
            if category == "unexpected-path":
                # Diagnostic shapes only. Never report the rejected path or trace
                # text; the underlying category is still a hard failure.
                matched = re.match((DIRFD if name in PATH_AT else "") + QUOTED_PATH, args)
                if not matched:
                    reason = "path-argument-syntax"
                elif not matched.group(1):
                    reason = "empty-path-descriptor"
                elif not matched.group(1).startswith("/"):
                    reason = "relative-path"
                elif traversal(matched.group(1)):
                    reason = "traversal"
                elif not FD_PATH.match(result):
                    reason = "returned-descriptor-syntax"
                else:
                    reason = "returned-descriptor-destination"
                path_rejections[f"{name}:{reason}"] += 1
            if category == "initial-exec":
                require(initial_tid is None, "duplicate-initial-exec")
                initial_tid = tid
            if name in {"clone", "clone3", "fork", "vfork"} and not result.startswith("-1 "):
                require(result.isdecimal() and int(result) > 0, "unclassified-clone-result")
                child = int(result)
                require(child != tid and child not in children, "duplicate-clone-tid")
                children.add(child)
            if control:
                # Only the two exact operations in the fixed control program
                # may be exempted. In particular, a denied second attempt,
                # a different dirfd, or a different basename must still fail.
                cwd = ("AT_FDCWD" if control_dir is None else
                       rf"AT_FDCWD(?:<{re.escape(str(control_dir))}>)?")
                open_args = r'"observer-control\.tmp", O_WRONLY\|O_CREAT\|O_EXCL(?:\|O_CLOEXEC)?, 0600'
                create = (name == "openat" and re.fullmatch(cwd + r",\s*" + open_args, args)
                          or name == "open" and re.fullmatch(open_args, args))
                unlink = name == "unlink" and args == '"observer-control.tmp"'
                socket = name == "socket" and re.fullmatch(r"AF_UNIX, SOCK_STREAM(?:\|SOCK_CLOEXEC)?, (?:0|IPPROTO_IP)", args)
                unexpected_event = False
                if create or unlink or socket:
                    operation = "create" if create else "unlink" if unlink else "socket"
                    control_attempts[operation] += 1
                    if control_attempts[operation] != 1:
                        unexpected_event = True
                    if not result.startswith("-1"):
                        if create:
                            descriptor = FD_PATH.fullmatch(result)
                            if (not descriptor or control_dir is None or
                                    descriptor.group(1) != str(control_dir / "observer-control.tmp")):
                                unexpected_event = True
                            else:
                                control_seen["create"] += 1
                        elif unlink and result == "0":
                            control_seen["unlink"] += 1
                        elif socket:
                            control_seen["socket"] += 1
                elif category in {"network-attempt", "filesystem-mutation", "unexpected-process",
                                  "unsafe-fd-control", "unexpected-path", "unsafe-process-control", "unsafe-open-flags"} or (
                        category == "unclassified" and name not in OPEN | PATH_READ | FD_READ |
                        {"mmap", "fcntl", "ioctl"}):
                    unexpected_event = True
                if unexpected_event:
                    unexpected[name] += 1
                    unexpected_categories[f"{name}:{category}"] += 1
                    if on_unexpected is not None and category == "unclassified" and name in PROVENANCE_CALLS:
                        on_unexpected(name, args, result)
            elif category in {"network-attempt", "filesystem-mutation", "unexpected-process", "unclassified",
                              "unsafe-fd-control", "unexpected-path", "unsafe-process-control", "unsafe-open-flags"}:
                unexpected[name] += 1
                unexpected_categories[f"{name}:{category}"] += 1
                if on_unexpected is not None and category == "unclassified" and name in PROVENANCE_CALLS:
                    on_unexpected(name, args, result)
                if on_effect is not None and f"{name}:{category}" in EFFECT_KEYS:
                    on_effect(f"{name}:{category}", args, result)
        require(ended and pending is None, "missing-normal-trace-exit")
    require(total > 0 and counts["initial-exec"] == 1 and initial_tid is not None, "missing-initial-exec")
    require(initial_tid not in children and tids == children | {initial_tid}, "incomplete-tracee-inventory")
    if private_root is not None:
        private_root.append(initial_tid)
    return {"files": len(files), "cloned_tracees": len(children), "counts": dict(counts), "unexpected_syscalls": dict(unexpected),
            "control": dict(control_seen), "control_attempts": dict(control_attempts),
            "unexpected_categories": dict(unexpected_categories), "path_rejections": dict(path_rejections)}


def observe_with_provenance(files, executable, *, before, after, control=False,
                            output_paths=(), control_dir=None, named_case=None):
    # Both passes run over the exact same private trace list after strace has
    # terminated. The first is the unchanged acceptance receipt; do not emit an
    # intermediate root ID, raw input, or any partially accumulated labels.
    require(named_case is None or (named_case in CASES and not control),
            "invalid-quota-disposition-scope")
    files = tuple(files)
    root, replay_root = [], []
    original = observe_traces(files, executable, control=control, output_paths=output_paths,
                              control_dir=control_dir, private_root=root)
    try:
        require(len(root) == 1, "provenance-root-unavailable")
        candidates = provenance_candidates(before, after, root[0])
        rows = Counter()
        reviewed = Counter()
        if named_case is not None:
            require(candidates is not None, "quota-membership-unavailable")

        effects = Counter()

        def collect_effect(key, args, result):
            effects[(key, *effect_shape(key, args, result), *effect_details(key, args, result))] += 1

        def collect(name, args, result):
            row = provenance_row(name, args, result, candidates)
            require(row is not None, "provenance-row-invalid")
            rows[row] += 1
            if named_case is not None and reviewed_quota_read(name, args, result, candidates):
                reviewed[name + ":unclassified"] += 1

        replay = observe_traces(files, executable, control=control, output_paths=output_paths,
                                control_dir=control_dir, private_root=replay_root,
                                on_unexpected=collect, on_effect=collect_effect if named_case is not None else None)
        require(root == replay_root and original == replay, "provenance-replay-drift")
        summary = redacted_provenance_summary(rows.elements(), original["unexpected_categories"])
        remaining = Counter(original["unexpected_categories"])
        require(all(0 < count <= remaining[key] for key, count in reviewed.items()),
                "quota-disposition-count-drift")
        remaining.subtract(reviewed)
        disposition = {"reviewed": dict(sorted(reviewed.items())),
                       "unresolved": dict(sorted((key, count) for key, count in remaining.items() if count))}
        if named_case is not None:
            for key in EFFECT_KEYS:
                require(sum(n for row, n in effects.items() if row[0] == key) == remaining[key],
                        "effect-count-drift")
    except Exception:
        # Never propagate an exception containing raw trace or snapshot text.
        raise InvalidObservation("provenance-replay-invalid") from None
    result = {**original, "redacted_provenance": summary}
    if named_case is not None:
        result["fixed_fixture_quota_disposition"] = disposition
        if effects:
            result["unresolved_effect_shapes"] = [
                dict(category=k, shape=s, outcome=o, annotation=a, detail=d, count=n)
                for (k, s, o, a, d), n in sorted(effects.items())]
    return result


def verify_case_output(name, output):
    require(output.splitlines().count("test " + name + " ... ok") == 1, "missing-named-case")
    require(bool(re.search(r"test result: ok\. 1 passed; 0 failed; 0 ignored;", output)),
            "non-unit-pass-count")


def run_trace(label, command, scratch, *, control=False, named_case=None):
    if named_case is not None:
        require(not control and named_case in CASES and
                list(command[1:]) == ["--exact", named_case, "--test-threads=1"] and
                command[0] == scratch / "fixture", "invalid-quota-disposition-command")
    prefix = scratch / ("trace-" + label)
    # Strip environment and descriptors even if the caller already supplied a clean environment.
    env = {"PATH": "/usr/bin:/bin", "HOME": str(scratch), "LANG": "C", "LC_ALL": "C",
           "RUST_BACKTRACE": "0"}
    cmd = ["/usr/bin/strace", "--kill-on-exit", "-ff", "-s", "0", "-yy", "-o", str(prefix),
           "-e", "trace=all", "--", *map(str, command)]
    stdout = scratch / ("output-" + label + ".stdout")
    stderr = scratch / ("output-" + label + ".stderr")
    # Regular files inherit the same file-size cap as traces, avoiding unbounded pipe buffering.
    with stdout.open("wb") as out, stderr.open("wb") as err:
        before = membership_snapshot()
        proc = subprocess.run(cmd, env=env, cwd=scratch, stdin=subprocess.DEVNULL,
                              stdout=out, stderr=err, close_fds=True, timeout=40)
        after = membership_snapshot()
    require(proc.returncode == 0, label + "-trace-or-process-failed")
    result = observe_with_provenance(sorted(scratch.glob(prefix.name + ".*")), Path(command[0]),
                                    before=before, after=after, control=control,
                                    output_paths=(str(stdout), str(stderr)), control_dir=scratch, named_case=named_case)
    return result, stdout.read_text(encoding="utf-8")


def emit(label, result):
    print(json.dumps({"case": label, **result}, sort_keys=True), flush=True)


def ipv4_route_count(table):
    # A fresh Linux netns may expose an entirely empty proc table rather than a
    # header-only table. Accept only those two zero-entry forms; never accept rows.
    rows = [line.split() for line in table.splitlines() if line.strip()]
    if not rows:
        return 0
    require(rows[0][:4] == ["Iface", "Destination", "Gateway", "Flags"], "invalid-ipv4-route-table")
    return len(rows) - 1


def preflight(parent_net):
    require(os.geteuid() != 0, "root-observer")
    require(os.readlink("/proc/self/ns/net") != parent_net, "shared-network-namespace")
    interfaces = [line.split(":", 1)[0].strip() for line in
                  Path("/proc/net/dev").read_text().splitlines()[2:] if ":" in line]
    require(interfaces == ["lo"], "unexpected-network-interface")
    routes = ipv4_route_count(Path("/proc/net/route").read_text())
    require(routes == 0, f"routed-network-entries:{routes}")
    status = Path("/proc/self/status").read_text()
    require(not os.getgroups() and re.search(r"^CapEff:\s+0+$", status, re.M) and
            re.search(r"^NoNewPrivs:\s+1$", status, re.M), "privileged-observer")
    require(not any(stat.S_ISSOCK(os.fstat(fd).st_mode) for fd in (0, 1, 2)), "socket-stdio")
    require(shutil.which("strace", path="/usr/bin:/bin") == "/usr/bin/strace",
            "observer-unavailable")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--binary", type=Path, required=True)
    cli.add_argument("--parent-net", required=True)
    cli.add_argument("--commit", required=True)
    args = cli.parse_args()
    try:
        require(bool(re.fullmatch(r"[0-9a-f]{40}", args.commit)), "invalid-commit")
        preflight(args.parent_net)
        source = args.binary.resolve(strict=True)
        with tempfile.TemporaryDirectory(prefix="i417-observer-") as temp:
            scratch = Path(temp)
            binary = scratch / "fixture"
            shutil.copyfile(source, binary)
            binary.chmod(0o500)
            # Bound each trace/output file. strace --kill-on-exit contains its tracees on failure.
            resource.setrlimit(resource.RLIMIT_FSIZE, (8 * 1024 * 1024, 8 * 1024 * 1024))
            with binary.open("rb") as handle:
                digest = hashlib.file_digest(handle, "sha256").hexdigest()
            version = subprocess.check_output(["/usr/bin/strace", "-V"], text=True).splitlines()[0]
            emit("preflight", {"commit": args.commit, "observer": version,
                              "kernel": os.uname().release,
                              "binary_sha256": digest,
                              "network": "distinct namespace; loopback only; no IPv4 routes",
                              "privileges": "non-root, no effective capabilities, no new privileges"})
            # Non-connecting positive control; file is created and removed in scratch only.
            positive = ("import os,_socket;"
                        "fd=os.open('observer-control.tmp',os.O_CREAT|os.O_WRONLY|os.O_EXCL,0o600);"
                        "os.close(fd);os.unlink('observer-control.tmp');"
                        "s=_socket.socket(_socket.AF_UNIX,_socket.SOCK_STREAM);s.close()")
            result, _ = run_trace("positive", ["/usr/bin/python3", "-I", "-B", "-S", "-c", positive],
                                  scratch, control=True)
            emit("positive", result)
            require(result["control"] == {"create": 1, "unlink": 1, "socket": 1} and
                    result["control_attempts"] == {"create": 1, "unlink": 1, "socket": 1} and
                    result["counts"]["filesystem-mutation"] == 2 and
                    result["counts"]["network-attempt"] == 1 and
                    not result["unexpected_syscalls"], "positive-control-not-observed")
            result, _ = run_trace("negative", ["/usr/bin/true"], scratch)
            emit("negative", result)
            require(not result["unexpected_syscalls"], "negative-control-unclassified")
            # List inventory under observation too; fail before executing if it differs.
            result, output = run_trace("inventory", [binary, "--list"], scratch)
            emit("inventory", result)
            require(not result["unexpected_syscalls"], "inventory-unclassified")
            listed = {line.removesuffix(": test") for line in output.splitlines()
                      if line.startswith(PREFIX) and line.endswith(": test")}
            require(listed == set(CASES), "case-inventory-drift")
            for i, name in enumerate(CASES):
                result, output = run_trace(str(i), [binary, "--exact", name, "--test-threads=1"], scratch, named_case=name)
                try:
                    verify_case_output(name, output)
                except InvalidObservation:
                    emit(name, {**result, "named_test_passed": False})
                    raise
                emit(name, {**result, "named_test_passed": True})
                require(not result["fixed_fixture_quota_disposition"]["unresolved"],
                        "case-unclassified-or-external-effect")
            emit("result", {"status": "observed", "cases": len(CASES), "live_delegation": "NO-GO"})
    except (InvalidObservation, OSError, subprocess.SubprocessError, UnicodeError) as exc:
        label = str(exc) if isinstance(exc, InvalidObservation) else type(exc).__name__
        emit("result", {"status": "inconclusive", "reason": label, "live_delegation": "NO-GO"})
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
