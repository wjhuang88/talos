"""Linux I420 installed CLI acceptance against four independently built B5 fixtures.

Use a trusted local CLI and private build directory. Only the four pinned
synthetic images and the commands below may receive test approvals.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import pty
import re
import select
import signal
import tempfile
import termios
import time


PACKAGE = "talos-browser-0.1.0-x86_64-unknown-linux-musl.tbnd"
DIGESTS = {
    "normal": "3acdfc651254bed054868e5444893be3ca4b8c434533ccd2e1ea27d38dc637a7",
    "replace": "1134d3722cb051a222eea987f418d253aefb1e610c0f6e81a2bfea3e3334ef45",
    "origin": "a2e9316f97806619d70453d43574fd9924cc02793f4a8be58f93f7af9dac8937",
    "lost": "e8bbf003fe0a5efab7a77c3121cd8013bfb1584a4c1ba993977907ef14d189d8",
}
TOP = "http://127.0.0.1:18080"
CHILD = "http://127.0.0.1:18081"
PROMPT = b"browser > "
CONFIRM = b"to approve once, or press Enter to decline > "


def require(value, message):
    if not value:
        raise RuntimeError(message)


def children(pid):
    result = []
    for task in Path(f"/proc/{pid}/task").iterdir():
        try:
            result.extend(map(int, (task / "children").read_text().split()))
        except FileNotFoundError:
            pass
    return result


def io_count(pid, field="rchar"):
    stats = Path(f"/proc/{pid}/io").read_text().splitlines()
    return int(dict(line.split(": ") for line in stats)[field])


def eventually(condition, message):
    deadline = time.monotonic() + 3
    while not condition():
        require(time.monotonic() < deadline, message)
        time.sleep(0.01)


def check_display(text):
    require(all(word not in text for word in [b"private-marker", b"/tmp/", b"backtrace",
                                               b"DevTools", b"127.0.0.1:18081/"]),
            "unexpected disclosure")
    # Host references have a sequence suffix. The package digest has 64 digits.
    require(not re.search(rb"(?<![0-9a-f])[0-9a-f]{32}(?![0-9a-f_])", text),
            "private reference disclosed")


class Console:
    def __init__(self, cli, package, digest, chromium, *, auto_reap=False, inherit_fd=False):
        self.home = tempfile.TemporaryDirectory()
        self.buffer = b""
        self.helper = self.stage = None
        self.calls = 0
        self.digest = digest
        self.origins = {}
        self.pid, self.fd = pty.fork()
        if not self.pid:
            attrs = termios.tcgetattr(0)
            attrs[3] &= ~termios.ECHO
            termios.tcsetattr(0, termios.TCSANOW, attrs)
            if auto_reap:
                signal.signal(signal.SIGCHLD, signal.SIG_IGN)
            os.chdir(self.home.name)
            os.closerange(3, os.sysconf("SC_OPEN_MAX"))
            if inherit_fd:
                os.dup2(os.open(os.devnull, os.O_RDONLY), 9, inheritable=True)
            os.execve(cli, [cli, "browser", "session", "--bundle", package, "--sha256",
                            digest, "--chromium", chromium],
                      {"HOME": self.home.name, "TMPDIR": self.home.name,
                       "PATH": "/absent", "RUST_BACKTRACE": "1"})
        os.set_blocking(self.fd, False)

    def __enter__(self):
        return self

    def __exit__(self, *unused):
        if self.pid:
            # Let the CLI shut its own group down even after a harness failure.
            os.kill(self.pid, signal.SIGTERM)
            deadline = time.monotonic() + 8
            while not os.waitpid(self.pid, os.WNOHANG)[0]:
                if time.monotonic() >= deadline:
                    os.kill(self.pid, signal.SIGKILL)
                    os.waitpid(self.pid, 0)
                    break
                time.sleep(0.05)
        os.close(self.fd)
        self.home.cleanup()

    def terminal_failure(self, marker, reason):
        # Preserve the child for __exit__ and never include the terminal buffer.
        try:
            status = os.waitid(os.P_PID, self.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT)
        except OSError:
            status = None
        child = "CLI exit not observed"
        if status is not None:
            kind = "exit" if status.si_code == os.CLD_EXITED else "signal"
            child = f"CLI {kind} {status.si_status}"
        return RuntimeError(f"{reason} before {marker!r} ({child})")

    def expect(self, marker, seconds=35):
        deadline = time.monotonic() + seconds
        while marker not in self.buffer:
            remaining = deadline - time.monotonic()
            require(remaining > 0 and select.select([self.fd], [], [], remaining)[0],
                    f"timeout waiting for {marker!r}")
            try:
                block = os.read(self.fd, 16384)
            except OSError as error:
                raise self.terminal_failure(marker, f"terminal read failed with errno {error.errno}") from None
            if not block:
                raise self.terminal_failure(marker, "terminal EOF")
            if len(self.buffer) >= 65536:
                raise self.terminal_failure(marker, "terminal buffer limit reached")
            self.buffer += block.replace(b"\r", b"")
        text, self.buffer = self.buffer.split(marker, 1)
        check_display(text)
        return text

    def send(self, text):
        data = (text + "\n").encode()
        require(os.write(self.fd, data) == len(data), "short test input")

    def challenge(self, operation=None, **fields):
        prompt = self.expect(CONFIRM)
        code = re.search(rb"Type ([0-9a-f]{8}) $", prompt)
        require(code, "missing one-use challenge")
        if operation is None:
            require(self.digest.encode() in prompt and b"native Browser helper" in prompt,
                    "incorrect setup challenge")
        elif operation == "tab-list":
            require(TOP.encode() in prompt and b"isolated" in prompt, "tab-list disclosure")
        else:
            expected = {"operation": operation, "topOrigin": TOP, **fields}
            if "frameRef" in fields:
                expected["frameOrigin"] = self.origins[fields["frameRef"]]
            if operation == "click":
                expected["button"] = "Increment"
            require(json.loads(prompt.splitlines()[1]) == expected, "wrong approval target")
        return code[1].decode()

    def approve(self, approve=True, operation=None, **fields):
        code = self.challenge(operation, **fields)
        self.send(code if approve else "")

    def signal_helper(self, which):
        # Never signal a numeric PID obtained from a stale process listing.
        handle = os.pidfd_open(self.helper)
        try:
            require(children(self.pid) == [self.helper], "helper no longer attached")
            signal.pidfd_send_signal(handle, which)
        finally:
            os.close(handle)

    def setup(self):
        self.approve()
        require(b"Browser ready." in self.expect(PROMPT), "startup failed")
        self.helper, = children(self.pid)
        root = Path(f"/proc/{self.helper}")
        self.stage = (root / "cwd").readlink()
        require(self.stage.parent == Path("/tmp") and self.stage.name.startswith("talos-browser-")
                and self.stage.stat().st_mode & 0o777 == 0o700
                and not (self.stage / "helper").exists(), "staging")
        require(os.getsid(self.helper) == os.getpgid(self.helper) == self.helper, "session")
        require(not children(self.helper), "setup started Chromium")
        env = (root / "environ").read_bytes().rstrip(b"\0").split(b"\0")
        require(sorted(env) == [f"{key}={self.stage}".encode() for key in ("HOME", "TMPDIR")],
                "helper environment")

    def finish(self, ok=True):
        deadline = time.monotonic() + 6
        while time.monotonic() < deadline:
            pid, status = os.waitpid(self.pid, os.WNOHANG)
            if pid:
                self.pid = None
            try:
                data = os.read(self.fd, 16384)
                self.buffer += data
            except OSError:
                pass
            require(len(self.buffer) < 65536, "unbounded diagnostics")
            if pid:
                require(os.waitstatus_to_exitcode(status) == (0 if ok else 1), "unexpected exit")
                break
            time.sleep(0.02)
        check_display(self.buffer)
        require(not self.pid and not any(Path(self.home.name).iterdir()), "exit or home residue")
        if self.helper:
            require(not Path(f"/proc/{self.helper}").exists() and not self.stage.exists(),
                    "helper or private directory remains")

    def quit(self):
        self.send("quit")
        self.expect(b"Browser session stopped.")
        self.finish()

    def command(self, operation, **fields):
        body = {"operation": operation, "protocolVersion": 2, **fields}
        self.send(json.dumps(body, separators=(",", ":")))

    def request(self, operation, *, decision=True, terminal=False, **fields):
        before = io_count(self.helper)
        self.command(operation, **fields)
        if decision is not None:
            self.approve(decision, operation, **fields)
            self.calls += int(decision)
        result = json.loads(self.expect(b"\n"))
        if terminal:
            self.finish(False)
        else:
            self.expect(PROMPT)
        if not decision:
            require(io_count(self.helper) == before, "refusal reached helper")
            require(result["kind"] == "Failure" and result["outcome"] == "notExecuted",
                    "expected refusal")
        return result


def setup_checks(args, normal):
    digest = DIGESTS["normal"]
    with tempfile.TemporaryDirectory() as temporary:
        file = Path(temporary) / "private-marker.tbnd"
        file.write_bytes(normal.read_bytes())
        with Console(args.cli, file, digest, args.chromium) as c:
            c.approve(False)
            c.expect(b"setup declined")
            c.finish()
        with Console(args.cli, file, digest, args.chromium, auto_reap=True) as c:
            c.approve()
            message = c.expect(b"Error: Browser requires exclusive child ownership", seconds=6)
            require(b"Browser ready" not in message, "auto-reaping accepted")
            c.finish(False)
        with Console(args.cli, file, digest, args.chromium, inherit_fd=True) as c:
            c.approve()
            message = c.expect(b"Error: Browser requires private file descriptors", seconds=6)
            require(b"Browser ready" not in message, "inherited descriptor accepted")
            c.finish(False)
        for scenario in ("mismatch", "withdrawn", "link", "unsupported"):
            if scenario == "withdrawn":
                file.unlink()
            if scenario == "link":
                file.symlink_to(normal)
            if scenario == "unsupported":
                file.unlink()
                file.write_bytes(normal.read_bytes())
            with Console(args.cli, file, "0" * 64 if scenario == "mismatch" else digest,
                         "/private-marker" if scenario == "unsupported" else args.chromium) as c:
                c.approve()
                c.expect(b"Error: Browser requires")
                c.finish(False)
        with Console(args.cli, file, digest, args.chromium) as c:
            c.setup()
            c.quit()
    print("PASS decline, auto-reaping and inherited descriptor refusal, digest mismatch, "
          "withdrawal, link, bad system path, restore, idle stop", flush=True)


def discover(c):
    tabs = c.request("tab-list")
    require(tabs["kind"] == "Tabs" and len(tabs["entries"]) == 1 and
            tabs["entries"][0]["origin"] == TOP, "tab inventory")
    tab = tabs["entries"][0]["tabRef"]
    tree = c.request("frame-tree", tabRef=tab)
    entries = tree["entries"]
    require(tree["kind"] == "Frames" and [f["origin"] for f in entries] == [TOP, TOP, CHILD],
            "origins")
    root = entries[0]["frameRef"]
    require([f["parentFrameRef"] for f in entries] == [None, root, root] and
            all(f["readiness"] == "Ready" for f in entries), "frame topology")
    c.origins = {f["frameRef"]: f["origin"] for f in entries}
    require(len(c.origins) == 3, "distinct frame references")
    return [{"tabRef": tab, "frameRef": key} for key in c.origins]


def capture(c, scope):
    result = c.request("snapshot", **scope)
    node, = result["nodes"]
    require(result["kind"] == "Snapshot" and node["name"] == "Increment" and
            node["role"] == "button" and not node["states"] and node["parentElementRef"] is None,
            "snapshot")
    return dict(scope, elementRef=node["elementRef"], snapshotRef=result["snapshotRef"])


def counters(c, frames, expected):
    for scope, n in zip(frames, expected, strict=True):
        result = c.request("read", **scope)
        require(result == {"kind": "Read", "text": f"Counter: {n}", "truncated": False},
                "unexpected document count")


def normal_round(c):
    before = io_count(c.helper)
    for text in ['{"operation":"tab-list","protocolVersion":1}',
                 '{"operation":"tab-list","protocolVersion":2.0000000000000001}',
                 '{"operation":"tab-list","protocolVersion":1.99999999999999999}',
                 r'{"operation":"tab-list","oper\u0061tion":"tab-list","protocolVersion":2}',
                 '{"protocolVersion":2,"operation":"tab-new"}',
                 '{"protocolVersion":2,"operation":"open","url":"private-marker"}',
                 '[]']:
        c.send(text)
        require(json.loads(c.expect(b"\n"))["outcome"] == "notExecuted", "raw admission")
        c.expect(PROMPT)
    require(io_count(c.helper) == before, "raw rejection reached helper")
    c.request("tab-list", decision=False)
    require(not children(c.helper), "denial started Chromium")
    frames = discover(c)
    root, same, other = frames
    counters(c, frames, [0, 0, 0])
    first = capture(c, other)
    sibling = capture(c, same)
    c.request("click", decision=None, **(first | same))
    c.request("click", decision=False, **first)
    counters(c, frames, [0, 0, 0])
    current = capture(c, other)
    require(first != current, "snapshot generation")
    c.request("click", decision=None, **first)
    require(discover(c) == frames, "stable inventories")
    for button, counts in [(current, [0, 0, 1]), (sibling, [0, 1, 1]), (capture(c, root), [1, 1, 1])]:
        require(c.request("click", **button) == {"kind": "Ack", "operation": "click", "status": "ok"},
                "click receipt")
        c.request("click", decision=None, **button)
        counters(c, frames, counts)
    while c.calls < 32:
        c.request("tab-list")
    result = c.request("tab-list", decision=None)
    require(result["code"] == "ResourceLimit", "request 33")
    c.quit()
    print("PASS 32 approved calls, original admission, denial, stale and cross-frame refusal, "
          "0/0/0 -> 0/0/1 -> 0/1/1 -> 1/1/1, replay and call 33 denied", flush=True)


def fault_round(c, variant):
    third = discover(c)[2]
    button = capture(c, third)
    result = c.request("click", terminal=True, **button)
    code, outcome = ("IndeterminateExecution", "unknown") if variant == "lost" else (
        "ContextUnavailable", "notExecuted")
    require(result == {"kind": "Failure", "operation": "click", "code": code, "outcome": outcome}
            and c.calls == 4, "fault evidence")
    print(f"PASS {variant} {code} {outcome}, four requests, helper and staging gone", flush=True)


def interrupted(args, package):
    for before in (True, False):
        with Console(args.cli, package, DIGESTS["normal"], args.chromium) as c:
            c.setup()
            button = capture(c, discover(c)[2])
            c.command("click", **button)
            code = c.challenge("click", **button)
            if before:
                c.signal_helper(signal.SIGKILL)
                expected = ("PermissionDenied", "notExecuted")
            else:
                c.signal_helper(signal.SIGSTOP)
                status = Path(f"/proc/{c.helper}/status")
                eventually(lambda: "State:\tT" in status.read_text(), "helper still running")
                written = io_count(c.pid, "wchar")
                c.send(code)
                eventually(lambda: io_count(c.pid, "wchar") > written, "no dispatch")
                os.write(c.fd, b"\x03")
                expected = ("IndeterminateExecution", "unknown")
            result = json.loads(c.expect(b"\n", seconds=6))
            require(result == {"kind": "Failure", "operation": "click",
                               "code": expected[0], "outcome": expected[1]}, "interrupted click")
            c.finish(False)
    print("PASS disconnect before approval, Ctrl+C in flight, bounded cleanup", flush=True)


def parent_death(args, package):
    with Console(args.cli, package, DIGESTS["normal"], args.chromium) as c:
        c.setup()
        discover(c)
        # Record only this fixture's descendants. The helper owns a new
        # session, so hanging up the terminal alone would not stop it.
        seen = set()
        pending = [c.helper]
        while pending:
            pid = pending.pop()
            if pid in seen:
                continue
            seen.add(pid)
            try:
                pending.extend(children(pid))
            except (FileNotFoundError, ProcessLookupError):
                pass
        require(len(seen) > 2, "expected a running browser subtree")
        stage = c.stage.lstat()
        require(stage.st_uid == os.getuid() and not any(c.stage.iterdir()), "private staging")
        # The PTY child is ours and has not been reaped. Do not signal its group.
        os.kill(c.pid, signal.SIGKILL)
        _, status = os.waitpid(c.pid, 0)
        c.pid = None
        require(os.waitstatus_to_exitcode(status) == -signal.SIGKILL, "expected abrupt CLI exit")
        eventually(lambda: not any(Path(f"/proc/{p}").exists() for p in seen),
                   "descendants survived parent death")
        require(not any(Path(c.home.name).iterdir()), "unexpected home residue")
        if c.stage.exists():
            require(os.path.samestat(stage, c.stage.lstat()), "staging identity changed")
            c.stage.rmdir()  # Only this run's verified empty directory.
            print("PASS parent death, sampled processes gone, reconciled empty staging", flush=True)
        else:
            print("PASS parent death, sampled processes and staging gone", flush=True)


def expiration(args, package):
    command = (args.cli, package, DIGESTS["normal"], args.chromium)
    with (Console(*command) as idle, Console(*command) as waiting,
          Console(*command) as setup, Console(*command) as queued,
          Console(*command) as approving):
        # Hold these PTY children across the deadline with valid terminal
        # input ready. Only the test's own unreaped children receive signals.
        setup_code = setup.challenge()
        queued.setup()
        approving.setup()
        approving.command("tab-list")
        operation_code = approving.challenge("tab-list")
        delayed = (setup, queued, approving)
        idle.setup()
        waiting.setup()
        waiting.command("tab-list")
        waiting.challenge("tab-list")
        started = time.monotonic()
        try:
            for child in delayed:
                os.kill(child.pid, signal.SIGSTOP)
                status = Path(f"/proc/{child.pid}/status")
                eventually(lambda: "State:\tT" in status.read_text(), "CLI did not stop")
            setup.send(setup_code)
            queued.command("tab-list")
            approving.send(operation_code)
            result = json.loads(waiting.expect(b"\n", seconds=128))
        finally:
            for child in delayed:
                if child.pid:
                    os.kill(child.pid, signal.SIGCONT)
        require(119 <= time.monotonic() - started <= 127 and result["outcome"] == "notExecuted"
                and result["code"] == "AdmissionExpired", "expired grant")
        waiting.expect(b"Browser confirmation expired")
        waiting.finish(False)
        idle.expect(b"Browser session idle timeout", seconds=6)
        idle.finish(False)
        text = setup.expect(b"Browser confirmation expired", seconds=6)
        require(b"Browser ready" not in text, "late setup accepted")
        setup.finish(False)
        text = queued.expect(b"Browser session idle timeout", seconds=6)
        require(CONFIRM not in text, "late line reached approval")
        queued.finish(False)
        failure = json.loads(approving.expect(b"\n", seconds=6))
        require(failure["code"] == "AdmissionExpired" and failure["outcome"] == "notExecuted",
                "late operation accepted")
        approving.expect(b"Browser confirmation expired", seconds=6)
        approving.finish(False)
    print("PASS 120s approval and idle timeout, delayed setup, idle and approval, bounded cleanup",
          flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check-timeouts", action="store_true", help="also check unanswered and queued input over 120s")
    parser.add_argument("cli", type=Path)
    parser.add_argument("build", type=Path)
    parser.add_argument("chromium", choices=["/opt/google/chrome/chrome", "/usr/lib/chromium/chromium"])
    args = parser.parse_args()
    args.cli = args.cli.resolve(strict=True)
    args.build = args.build.resolve(strict=True)
    packages = {}
    for variant, digest in DIGESTS.items():
        base = args.build if variant == "normal" else args.build / "qualification" / variant
        package = base / PACKAGE
        require(package.is_file() and not package.is_symlink() and package.stat().st_size < 400000
                and hashlib.sha256(package.read_bytes()).hexdigest() == digest, "wrong B5 file")
        packages[variant] = package
    with args.cli.open("rb") as binary:
        print("Installed CLI", hashlib.file_digest(binary, "sha256").hexdigest(), flush=True)
    setup_checks(args, packages["normal"])
    for variant, package in packages.items():
        with Console(args.cli, package, DIGESTS[variant], args.chromium) as c:
            c.setup()
            if variant == "normal":
                normal_round(c)
            else:
                fault_round(c, variant)
    interrupted(args, packages["normal"])
    parent_death(args, packages["normal"])
    if args.check_timeouts:
        expiration(args, packages["normal"])


if __name__ == "__main__":
    main()
