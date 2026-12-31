"""Exercise manual CLI sessions or semantic SDK setup on disposable CI hosts.

Only use a fresh build at the fixed revision and a test-owned application.
Never enumerate windows, inspect controls, request images or perform effects.
"""
import errno
import hashlib
import json
import os
from pathlib import Path
import re
import select
import subprocess
import sys
import tempfile
import time


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def candidate(target, *, actions=False):
    repo = Path("target", "computer-actions" if actions else "computer-producer").resolve()
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
    require(commit == os.environ["SOURCE"], "producer revision mismatch")
    require(not subprocess.check_output(["git", "status", "--porcelain"], cwd=repo),
            "expected clean producer sources")
    mode = "--actions" if actions else "--session"
    version = "0.2.0" if actions else "0.1.0"
    directory = repo / "target" / ("computer-actions" if actions else "computer-session")
    require(not directory.exists(), "expected a fresh producer build")
    subprocess.run([sys.executable, "-B", "scripts/test_computer_fixture.py", target,
                    mode, "--output", str(directory)], cwd=repo, check=True)
    record = json.loads((directory / f"{target}.json").read_bytes())
    package = directory / f"talos-computer-{version}-{target}.tbnd"
    passive = ["hello", "capabilities", "open_session", "close_session", "stop"]
    exchange = {"--session": passive, "--actions": passive} if actions else passive
    digest = hashlib.sha256(package.read_bytes()).hexdigest()
    require(record["target"] == target and record["source"] == commit
            and record["run"] == os.environ["GITHUB_RUN_ID"]
            and record["attempt"] == os.environ["GITHUB_RUN_ATTEMPT"]
            and record["asset"] == package.name and record["sha256"] == digest
            and record["bytes"] == package.stat().st_size
            and record["exchange"] == exchange
            and record["device"] is False, "unmatched local build")
    print(f"Local producer {commit} {target} {digest}", flush=True)
    return package, digest


class Console:
    def __init__(self, command, home, cwd):
        self.buffer = b""
        if os.name == "nt":
            # A CI-only ConPTY terminal. Never load a Python package in Talos.
            from winpty import PtyProcess
            env = {key: os.environ[key] for key in
                   ("SYSTEMROOT", "WINDIR", "USERPROFILE", "TEMP", "TMP")}
            self.child = PtyProcess.spawn(command, dimensions=(50, 200), env=env, cwd=str(cwd))
            self.reader = self.child.fileobj
        else:
            import pty
            self.pid, self.reader = pty.fork()
            if not self.pid:
                import termios
                termios.tcsetwinsize(0, (50, 200))
                os.chdir(cwd)
                os.execve(command[0], command, {
                    "HOME": str(home), "PATH": "/absent", "LANG": "en_US.UTF-8",
                    "TERM": "xterm-256color",
                })
            os.set_blocking(self.reader, False)

    def expect(self, marker, compact=False):
        deadline = time.monotonic() + 25
        while True:
            text = re.sub(rb"\x1b\[[0-?]*[ -/]*[@-~]", b"", self.buffer)
            if compact:
                # Ratatui can also use cursor movement to draw spaces.
                text = b"".join(text.split())
            if marker in text:
                before, self.buffer = text.split(marker, 1)
                return before
            require(time.monotonic() < deadline,
                    f"terminal timeout awaiting {marker!r}: {text[-400:]!r}")
            self.pump(deadline, compact)

    def pump(self, deadline, compact):
        remaining = max(0, deadline - time.monotonic())
        if not select.select([self.reader], [], [], remaining)[0]:
            return
        try:
            data = (self.reader.recv(65536) if os.name == "nt"
                    else os.read(self.reader, 65536))
        except BlockingIOError:
            return
        except OSError:
            data = b""
        require(data and len(self.buffer) + len(data) <= 65536,
                f"terminal ended or exceeded output bound: {self.buffer[-400:]!r}")
        if compact and os.name != "nt":
            # A terminal query can straddle two reads.
            chunk = self.buffer[-3:] + data
            if b"\x1b[?u" in chunk:
                self.send("\x1b[?1;2c", deadline)
            if b"\x1b[6n" in chunk:
                self.send("\x1b[1;1R", deadline)
        self.buffer += data

    def send(self, text, deadline=None):
        if os.name == "nt":
            self.child.write(text)
            return
        data = text.encode()
        deadline = deadline or time.monotonic() + 25
        while data:
            remaining = deadline - time.monotonic()
            require(remaining > 0 and select.select([], [self.reader], [], remaining)[1],
                    "terminal input deadline exceeded")
            try:
                data = data[os.write(self.reader, data):]
            except BlockingIOError:
                continue

    def settle(self):
        if os.name == "nt":
            time.sleep(0.35)
            return
        # Drain cursor queries and repaint before the input guard sees Enter.
        until = time.monotonic() + 0.35
        while time.monotonic() < until:
            self.pump(until, True)

    def line(self, line):
        self.send(line + ("\r" if os.name == "nt" else "\n"))

    def confirm(self, expected, accept=True):
        prompt = self.expect(b"decline > ")
        code = re.search(rb"Type ([0-9a-f]{6}) to approve once", prompt)
        require(expected in prompt and code, "missing exact private request or challenge")
        self.line(code[1].decode() if accept else "")

    def operation(self, command, expected, receipt):
        self.expect(b"computer> ")
        self.line(command)
        self.confirm(expected)
        self.expect(receipt)

    def finish(self, success):
        deadline = time.monotonic() + 10
        draining = True
        while time.monotonic() < deadline:
            if os.name == "nt":
                if not self.child.isalive():
                    result = self.child.exitstatus
                    break
            else:
                pid, code = os.waitpid(self.pid, os.WNOHANG)
                if pid:
                    self.pid = None
                    result = os.waitstatus_to_exitcode(code)
                    break
                # Darwin can wait for pending output on the final PTY close.
                # Keep draining the nonblocking master. Only waitpid proves exit.
                if draining:
                    if not select.select([self.reader], [], [], 0.05)[0]:
                        continue
                    try:
                        if os.read(self.reader, 65536):
                            continue
                    except BlockingIOError:
                        continue
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
                    draining = False
            time.sleep(0.05)
        else:
            raise RuntimeError("installed CLI did not exit")
        require(result == (0 if success else 1), f"unexpected CLI exit {result}")

    def close(self):
        if os.name == "nt":
            self.child.close(force=True)
        else:
            os.close(self.reader)
            if self.pid:
                try:
                    os.kill(self.pid, 9)
                except ProcessLookupError:
                    pass
                os.waitpid(self.pid, 0)


def exercise(binary, home, cwd, package, digest, lose_target):
    with subprocess.Popen([sys.executable, "-I", "-c", "import sys; sys.stdin.buffer.read(1)"],
                          stdin=subprocess.PIPE, cwd=cwd) as target:
        command = [str(binary), "computer", "session", "--bundle", str(package),
                   "--sha256", digest, "--pid", str(target.pid)]
        console = None
        try:
            console = Console(command, home, cwd)
            console.confirm(digest.encode())
            console.expect(b"computer> ")
            console.line("caps")
            console.confirm(b"capabilities", accept=False)
            console.expect(b"Operation declined")
            console.operation("caps", b"capabilities", b'"close_session"')
            console.operation("open", b"open_session", b'"session_opened"')
            if lose_target:
                target.stdin.close()
                target.wait(timeout=5)
                console.expect(b"application or session changed")
            else:
                console.operation("close", b"close_session", b'{"completed":{}}')
            console.finish(not lose_target)
        finally:
            target.stdin.close()
            if target.poll() is None:
                target.terminate()
            if console is not None:
                console.close()
    root = home / ".talos" / "computer"
    require((root / "pending").read_bytes() == b"" and not list(root.glob("run-*")),
            "unexpected journal or live staging directory")
    print("PASS target loss and teardown" if lose_target else
          "PASS declined request, capabilities, open, close, stop and confirmed cleanup", flush=True)


def chat(binary, home, cwd, package, digest):
    # Use the test driver itself as the live application. No model turn and
    # no action approval. Exercise the installed TUI and the real picker.
    console = Console([str(binary), "--tui", "--mock", "--no-init", "--no-context"], home, cwd)
    pid = str(os.getpid())

    def enter(text):
        console.send(text)
        console.settle()
        console.send("\r")

    try:
        console.expect(b"Entertosend", compact=True)
        enter(f"/computer enable {digest} {package}")
        console.expect(b"Selectarunningapplication", compact=True)
        enter(pid)
        prompt = console.expect(b"+Enter", compact=True)
        challenge = re.search(rb"ApproveonceType([0-9]{6})$", prompt)
        require(challenge and digest.encode() in prompt and b"EnablenativeComputer" in prompt
                and b"PID" + pid.encode() + b'"' in prompt, "wrong Computer setup review")
        enter(challenge[1].decode())
        console.expect(b"Computerenabledforthisconversation", compact=True)
        console.send("\x1b")
        console.settle()
        enter("/computer disable")
        console.expect(b"Computerdisabled", compact=True)
        console.send("\x1b")
        console.settle()
        enter("/quit")
        console.finish(True)
    finally:
        console.close()
    print("PASS installed TUI picker, local confirmation and disable", flush=True)


def passive_actions(target):
    # Use a separate source pin from the legacy session. Build locally, then
    # invoke the Rust host outside Cargo to avoid inheriting build descriptors.
    package, digest = candidate(target, actions=True)
    output = subprocess.check_output([
        "cargo", "test", "--locked", "-p", "talos-tools", "--no-default-features",
        "--features", "computer-helper,plugin-acceptance", "--test", "computer_actions",
        "--no-run", "--message-format=json-render-diagnostics",
    ], text=True)
    test, = (row["executable"] for row in map(json.loads, output.splitlines())
             if row["reason"] == "compiler-artifact" and row["target"]["kind"] == ["test"]
             and row["target"]["name"] == "computer_actions")
    result = subprocess.run([test, "--nocapture", "--color", "never"],
                            env=os.environ | {"TALOS_I445_PACKAGE": str(package)},
                            close_fds=True, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            timeout=90, text=True)
    print(result.stdout, flush=True)
    result.check_returncode()
    require(f"approved {target} {digest} capabilities, open, close and cleanup" in result.stdout,
            "missing passive action task receipt")


def main():
    require(os.environ.get("GITHUB_ACTIONS") == "true"
            and os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted",
            "only run on a disposable hosted runner")
    target = os.environ["COMPUTER_TARGET"]
    if sys.argv[1:] == ["--actions"]:
        require(target in ("aarch64-apple-darwin", "x86_64-apple-darwin",
                           "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"),
                "expected a Unix action target")
        return passive_actions(target)
    require(len(sys.argv) == 1, "unexpected arguments")
    require(target in ("aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-pc-windows-msvc"),
            "unexpected target")
    binary = Path("target/installed/bin", "talos.exe" if os.name == "nt" else "talos").resolve()
    package, digest = candidate(target)
    with binary.open("rb") as stream:
        print("Installed Talos", hashlib.file_digest(stream, "sha256").hexdigest(), flush=True)
    with tempfile.TemporaryDirectory() as temp:
        cwd = Path(temp).resolve()
        # Windows resolves FOLDERID_Profile independently of HOME. Require
        # a fresh single-use account, never repoint or clean an existing store.
        home = Path.home() if os.name == "nt" else cwd
        require(not (home / ".talos").exists(), "expected a disposable profile")
        for lose_target in [False, True]:
            exercise(binary, home, cwd, package, digest, lose_target)
        chat(binary, home, cwd, package, digest)


if __name__ == "__main__":
    main()
