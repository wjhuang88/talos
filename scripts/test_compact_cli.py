#!/usr/bin/env python3
"""Exercise real inline and optional POSIX TUI /compact (no paid calls)."""
import argparse
import os
import json
from pathlib import Path
import subprocess
import re
import tempfile
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
import signal
import queue
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", nargs="?", type=Path, default=Path("target/debug/talos"))
    parser.add_argument("--tui", action="store_true", help="also exercise a real controlling PTY")
    parser.add_argument("--tui-capture", type=Path, help="write the synthetic TUI terminal capture")
    args = parser.parse_args()
    if args.tui and os.name != "posix":
        parser.error("--tui requires POSIX controlling-terminal support")
    binary = args.binary.resolve()
    with tempfile.TemporaryDirectory(prefix="talos-compact-cli-") as directory:
        root = Path(directory)
        # Only the child receives an isolated configuration/session home.
        environment = {key: value for key, value in os.environ.items()
                       if not key.startswith("TALOS_")}
        environment.update(HOME=str(root), USERPROFILE=str(root))
        arguments = [str(binary), "--inline", "--mock", "--no-init", "--no-context"]

        def run(extra, text):
            result = subprocess.run(arguments + extra, input=text, text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                    env=environment, cwd=root, timeout=45, check=True)
            return result.stdout

        run([], "COMPACT_RAW_SENTINEL\n")
        transcripts = list(root.rglob("*.tlog")) + list(root.rglob("*.jsonl"))
        assert len(transcripts) == 1, transcripts
        transcript = transcripts[0]
        original = transcript.read_bytes()
        assert b"COMPACT_RAW_SENTINEL" in original
        output = run(["--session", transcript.stem], "/compact extra\n/compact\n")
        assert "Usage: /compact" in output, output
        assert "Compaction " in output and "skipped: effective request estimate" in output, output
        assert transcript.read_bytes() == original, "manual command rewrote raw transcript"
        assert b"/compact" not in original
        output = run(["--fork", transcript.stem], "/compact\n")
        assert "Forked Session" in output, output
        assert "skipped: effective request estimate" in output, output
        forks = [path for path in root.rglob("*.tlog") if path != transcript]
        assert len(forks) == 1, forks
        assert forks[0].read_bytes() == original, "fork compact changed cloned raw history"
        assert transcript.read_bytes() == original, "fork compact changed parent"
        legacy = transcript.parent / f"{uuid.uuid4()}.jsonl"
        legacy.write_text(json.dumps({
            "id": str(uuid.uuid4()), "timestamp": "2026-10-01T00:00:00Z",
            "role": "user", "content": "LEGACY_COMPACT_SENTINEL",
        }) + "\n", encoding="utf-8")
        legacy_bytes = legacy.read_bytes()
        for option in ["--session", "--fork"]:
            output = run([option, legacy.stem], "/compact\n")
            assert "skipped: effective request estimate" in output, output
            assert legacy.read_bytes() == legacy_bytes, "legacy parent changed"
        legacy_forks = [path for path in root.rglob("*.jsonl") if path != legacy]
        assert len(legacy_forks) == 1, legacy_forks
        assert legacy_forks[0].read_bytes() == legacy_bytes, "legacy fork changed raw bytes"
        print("CLI compact smoke passed: TLOG/legacy resume/fork visible results; raw transcripts unchanged")
        requests = []
        response_mode = ["valid"]
        reads = []
        steps = 44
        summary_entered = threading.Event()
        release_summary = threading.Event()

        def is_summary(request):
            content = request["messages"][-1]["content"]
            return isinstance(content, str) and content.startswith("Produce only a JSON checkpoint")

        class SummaryHandler(BaseHTTPRequestHandler):
            def log_message(self, *_args):
                pass

            def do_POST(self):
                payload = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                requests.append(payload)
                if response_mode[0] == "hang":
                    summary_entered.set()
                    release_summary.wait(timeout=40)
                    return
                prompt = payload["messages"][-1]["content"]
                reason = "stop"
                if is_summary(payload):
                    sources = json.loads(prompt.split("\nSources: ")[-1])
                    item = {"text": "Retain the local report", "sources": [sources[0]["source"]]}
                    checkpoint = {"schema_version": 1, "summary": item, "goal": item, "next_step": item}
                    for key in ["constraints", "completed", "in_progress", "pending", "decisions",
                                "facts", "assumptions", "resources", "open_loops"]:
                        checkpoint[key] = []
                    if response_mode[0] == "read":
                        item["text"] = "READ_CHECKPOINT_ONLY"
                    valid = response_mode[0] in ("valid", "read")
                    delta = {"content": json.dumps(checkpoint) if valid else "invalid-private-summary"}
                    if response_mode[0] == "invalid-once":
                        response_mode[0] = "valid"
                elif response_mode[0] == "read":
                    index = len(reads)
                    reads.append(payload["messages"])
                    if index < steps:
                        reason = "tool_calls"
                        delta = {"tool_calls": [{"index": 0, "id": f"read-{index}", "type": "function",
                            "function": {"name": "read", "arguments": json.dumps({"path": f"task-{index}.txt"})}}]}
                    else:
                        delta = {"content": "LOCAL_READ_TURN_OK"}
                else:
                    delta = {"content": "LOCAL_CHECKPOINT_CONTINUATION_OK"}
                events = [
                    {"choices": [{"delta": delta, "finish_reason": None}]},
                    {"choices": [{"delta": {}, "finish_reason": reason}]},
                ]
                body = ("".join("data: " + json.dumps(event) + "\n\n" for event in events)
                        + "data: [DONE]\n\n").encode()
                self.send_response(200)
                self.send_header("Content-Type", "text/event-stream")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

        server = ThreadingHTTPServer(("127.0.0.1", 0), SummaryHandler)
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            config = root / ".talos" / "config.toml"
            config.write_text(
                'provider = "local-fixture"\nmodel = "compact-fixture"\n'
                '[providers.local-fixture]\nprotocol = "openai-chat"\n'
                f'base_url = "http://127.0.0.1:{server.server_port}"\n'
                'api_key = "local-test-only"\n'
                '[providers.local-fixture.models.compact-fixture]\n'
                'context_limit = 100000\noutput_limit = 2048\n', encoding="utf-8")
            large = transcript.parent / f"{uuid.uuid4()}.jsonl"
            entries = []
            for index in range(30):
                for role, text in [("user", "Preserve local report. " + "x" * 12000),
                                   ("assistant", "Recorded")]:
                    entries.append(json.dumps({"id": str(uuid.uuid4()),
                        "timestamp": "2026-10-01T00:00:00Z", "role": role, "content": text}))
            large.write_text("\n".join(entries) + "\n", encoding="utf-8")
            saved = large.read_bytes()
            arguments.remove("--mock")
            output = run(["--session", large.stem], "/compact\n")
            assert "applied: estimated tokens" in output, output
            assert requests, "no real provider request"
            manual_summary_calls = len(requests)
            assert large.read_bytes() == saved, "successful compaction rewrote raw history"
            print("CLI compact application passed: local HTTP summary; raw history unchanged")
            response_mode[0] = "invalid"
            previous_calls = len(requests)
            output = run(["--session", large.stem], "/compact\n")
            assert "failed (preparation or validation rejected): estimated tokens" in output, output
            assert "invalid-private-summary" not in output, output
            assert len(requests) > previous_calls, "failure path did not contact provider"
            assert large.read_bytes() == saved, "failed compaction rewrote raw history"
            print("CLI compact failure passed: visible measured refusal; private summary excluded")
            response_mode[0] = "invalid-once"
            previous_calls = len(requests)
            output = run(["--session", large.stem], "/compact\n/compact\n")
            assert "Compaction 1: failed (preparation or validation rejected)" in output, output
            assert ("Compaction 2: failed (preparation or validation rejected)" in output
                    or "Compaction 2: applied: estimated tokens" in output), output
            assert len(requests) > previous_calls, "failure fixture never reached provider"
            assert large.read_bytes() == saved, "retry after failure changed raw history"
            print("CLI repeated operation passed: both commands terminate without changing raw history")
            if os.name == "posix":
                response_mode[0] = "hang"
                process = subprocess.Popen(arguments + ["--session", large.stem],
                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                    text=True, env=environment, cwd=root)
                try:
                    process.stdin.write("/compact\n")
                    process.stdin.flush()
                    assert summary_entered.wait(timeout=15), "summary request never started"
                    process.send_signal(signal.SIGINT)
                    lines = []
                    cancelled = queue.Queue()

                    def observe_cancel():
                        for line in process.stdout:
                            lines.append(line)
                            if "cancelled: prior context retained" in line:
                                cancelled.put(True)
                                return

                    observer = threading.Thread(target=observe_cancel, daemon=True)
                    observer.start()
                    cancelled.get(timeout=15)
                    observer.join(timeout=5)
                    assert large.read_bytes() == saved, "cancel changed raw history"
                    response_mode[0] = "valid"
                    release_summary.set()
                    remainder, _ = process.communicate(input="Continue after cancellation\n/quit\n", timeout=20)
                    output = "".join(lines) + remainder
                    assert process.returncode == 0, output
                    assert output.count("cancelled: prior context retained") == 1, output
                    assert "cancelled: prior context retained; estimated tokens " in output, output
                    assert "Compaction 1: applied" not in output, output
                    assert "LOCAL_CHECKPOINT_CONTINUATION_OK" in output, output
                    assert large.read_bytes().startswith(saved), "post-cancel turn rewrote history"
                    print("CLI cancellation passed: one terminal and same-process ordinary continuation")
                finally:
                    release_summary.set()
                    if process.poll() is None:
                        process.kill()
                        process.communicate(timeout=5)
                # Subsequent independent reuse fixtures start from the original raw seed.
                large.write_bytes(saved)
            response_mode[0] = "valid"
            previous_calls = len(requests)
            output = run(["--session", large.stem], "/compact\nContinue local report\n")
            assert "applied: estimated tokens" in output, output
            assert "LOCAL_CHECKPOINT_CONTINUATION_OK" in output, output
            ordinary = [request for request in requests[previous_calls:]
                        if not is_summary(request)]
            assert ordinary, "no ordinary continuation request"
            summary_calls = len(requests[previous_calls:]) - len(ordinary)
            assert summary_calls == manual_summary_calls, "continuation regenerated the manual checkpoint"
            assert "Automatic compaction started" not in output, output
            assert any("[Derived checkpoint;" in json.dumps(request["messages"])
                       for request in ordinary), "ordinary request omitted installed checkpoint"
            assert large.read_bytes().startswith(saved), "continuation rewrote original history"
            assert b"[Derived checkpoint;" not in large.read_bytes(), "derived checkpoint persisted as history"
            print("CLI checkpoint reuse passed: next ordinary request uses derived projection")
            if args.tui:
                from accept_auto_locale_tui import Tui

                def wait_for_persistence(client, path, marker):
                    # Streamed text can render before the Actor commits the turn.
                    persisted_by = time.monotonic() + 10
                    while marker not in path.read_bytes():
                        assert time.monotonic() < persisted_by, "TUI continuation was not persisted"
                        client.pump(persisted_by)

                # Reuse the original seed, without the inline fixture's appended turn.
                large.write_bytes(saved)
                environment["TERM"] = "xterm-256color"
                client = Tui(binary, root, environment, large.stem)
                previous_calls = len(requests)
                try:
                    client.wait_for("compact-fixture")
                    client.send("/compact")
                    # Terminal diff rendering may reuse the suffix of "started"
                    # while painting "applied". The numeric before/after pair is
                    # emitted only for Applied; do not flatten cursor edits into
                    # an assumed full status word.
                    client.wait_for("estimated tokens")
                    rendered = re.sub(r"\x1b\[[0-?]*[ -/]*[@-~]", "",
                                      client.transcript[client.offset:].decode(errors="replace"))
                    applied = re.search(r"estimated tokens\s+(\d+)\s*→\s*(\d+)", rendered)
                    assert applied and int(applied[1]) > int(applied[2]), rendered
                    assert large.read_bytes() == saved, "TUI compact rewrote raw history"
                    after_manual = len(requests)
                    assert after_manual > previous_calls, "TUI never requested a checkpoint"
                    client.send("Continue local report")
                    client.wait_for("LOCAL_CHECKPOINT_CONTINUATION_OK")
                    wait_for_persistence(client, large, b"LOCAL_CHECKPOINT_CONTINUATION_OK")
                    ordinary = [request for request in requests[after_manual:]
                                if not is_summary(request)]
                    assert ordinary, "TUI did not send an ordinary continuation"
                    assert len(ordinary) == len(requests[after_manual:]), "TUI regenerated checkpoint"
                    assert any("[Derived checkpoint;" in json.dumps(request["messages"])
                               for request in ordinary), "TUI continuation omitted checkpoint"
                    assert b"[Derived checkpoint;" not in client.transcript, "TUI exposed checkpoint"
                    assert b"invalid-private-summary" not in client.transcript
                    assert large.read_bytes().startswith(saved), "TUI rewrote original history"
                    assert b"[Derived checkpoint;" not in large.read_bytes()
                    print("Real TUI compact passed: rendered applied estimate, continued request, raw preservation")
                finally:
                    try:
                        if args.tui_capture:
                            args.tui_capture.write_bytes(client.transcript)
                    finally:
                        client.close()

            # Exercise real read snapshots, one instruction and repeated automatic
            # folds. Changing private snapshot IDs must not invalidate every fold.
            config.write_text(config.read_text(encoding="utf-8").replace(
                "context_limit = 100000", "context_limit = 36500"), encoding="utf-8")
            for i in range(steps):
                (root / f"task-{i}.txt").write_text(f"EVIDENCE_{i} " + "abcde " * 550 + "\n", encoding="utf-8")
            existing = set(root.rglob("*.tlog"))
            response_mode[0] = "read"
            previous_calls = len(requests)
            if args.tui:
                client = Tui(binary, root, environment)
                try:
                    client.wait_for("compact-fixture")
                    client.send("ONE_READ_TASK")
                    client.wait_for("LOCAL_READ_TURN_OK", 60)
                    [saved_turn] = set(root.rglob("*.tlog")) - existing
                    wait_for_persistence(client, saved_turn, b"LOCAL_READ_TURN_OK")
                    output = client.transcript.decode(errors="replace")
                finally:
                    client.close()
            else:
                output = run([], "ONE_READ_TASK\n")
            assert "LOCAL_READ_TURN_OK" in output and "READ_CHECKPOINT_ONLY" not in output
            assert len(reads) == steps + 1, len(reads)
            summaries = [r["messages"][-1]["content"] for r in requests[previous_calls:]
                         if is_summary(r)]
            assert 2 <= len(summaries) < steps // 2, len(summaries)
            assert all("[snapshot:" not in prompt and "task-" not in prompt
                       and "ONE_READ_TASK" not in prompt for prompt in summaries)
            assert any("EVIDENCE_0" in prompt for prompt in summaries)
            uses = 0
            for i, messages in enumerate(reads):
                text = json.dumps(messages)
                assert "ONE_READ_TASK" in text and "exchanges omitted" not in text
                uses += int("READ_CHECKPOINT_ONLY" in text)
                calls = [call["id"] for m in messages for call in m.get("tool_calls", [])]
                results = [m for m in messages if m["role"] == "tool"]
                assert calls == [m["tool_call_id"] for m in results]
                if i:
                    assert calls[-1] == f"read-{i-1}" and f"EVIDENCE_{i-1} " in results[-1]["content"]
            assert uses > len(summaries)
            [saved_turn] = set(root.rglob("*.tlog")) - existing
            raw_turn = saved_turn.read_bytes()
            assert b"READ_CHECKPOINT_ONLY" not in raw_turn, "derived checkpoint persisted as history"
            assert b"LOCAL_READ_TURN_OK" in raw_turn, "final answer missing from history"
            assert all(f"EVIDENCE_{i} ".encode() in raw_turn for i in range(steps))
            previous_calls = len(requests)
            output = run(["--session", saved_turn.stem], "/compact\nReview the task\n")
            assert "LOCAL_READ_TURN_OK" in output and "READ_CHECKPOINT_ONLY" not in output
            assert len(reads) == steps + 2 and "READ_CHECKPOINT_ONLY" in json.dumps(reads[-1])
            assert len(requests) > previous_calls + 1, "reopen must rebuild from original records"
            assert saved_turn.read_bytes().startswith(raw_turn)
            assert b"READ_CHECKPOINT_ONLY" not in saved_turn.read_bytes()
            print(f"Single turn passed with {steps} reads, {len(summaries)} summary calls, "
                  f"{uses} checkpoint dispatches and successful reopen")
        finally:
            server.shutdown()
            server.server_close()
            worker.join(timeout=5)


if __name__ == "__main__":
    main()
