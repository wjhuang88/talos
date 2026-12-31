#!/usr/bin/env python3
"""Check native tool correction and diagnostic redaction with the real CLI offline."""

import json
import os
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ERRORS = {
    "repeat": b"repeated work",
    "exhausted": b"after one correction",
    "length": b"finish_reason=length",
    "eof": b"without explicit terminal",
    "unknown": b"unsupported provider finish_reason",
    "transport": b"transport read error",
}


def sse(delta, finish=None):
    choice = {"index": 0, "delta": delta, "finish_reason": finish}
    return ("data: " + json.dumps({"choices": [choice]}) + "\n\n").encode()


def read(call_id, args):
    call = {"index": 5, "id": call_id, "type": "function",
            "function": {"name": "read", "arguments": args}}
    return sse({"tool_calls": [call]})


def response(mode, number):
    end = sse({}, "tool_calls")
    if number == 1:
        return read("first", '{"path":"first.txt"}') + end
    if number == 2 or (mode == "exhausted" and number == 3):
        partial = read("sentinel-id", '{"path":"sentinel-path","extra":')
        if mode in ("eof", "transport"):
            return partial
        if mode in ("length", "unknown"):
            return partial + sse({}, "length" if mode == "length" else "sentinel-unknown")
        return partial + (b"data: [DONE]\n\n" if mode == "done" else end)
    if number == 3:
        path = "first.txt" if mode == "repeat" else "second.txt"
        return read("fixed", json.dumps({"path": path})) + end
    return sse({"content": "correction-complete"}, "stop")


def check(binary, root, mode):
    home = root / "home"
    (home / ".talos").mkdir(parents=True)
    (root / "first.txt").write_text("counter-read-one\n")
    (root / "second.txt").write_text("counter-read-two\n")
    requests = []

    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            requests.append(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
            body = response(mode, len(requests))
            missing = 120 if len(requests) == 2 and mode == "transport" else 0
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(body) + missing))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args):
            pass

    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        (home / ".talos/config.toml").write_text(f'''provider = "fixture"
model = "fixture"
[providers.fixture]
protocol = "openai-chat"
base_url = "http://127.0.0.1:{server.server_port}/v1"
api_key = "sentinel-credential"
[providers.fixture.timeout]
dispatch_timeout_secs = 5
first_packet_timeout_secs = 5
stream_idle_timeout_secs = 5
max_attempts = 1
backoff_base_ms = 1
backoff_max_ms = 1
''')
        worker = threading.Thread(target=server.serve_forever,
                                  kwargs={"poll_interval": 0.03}, daemon=True)
        worker.start()
        try:
            run = subprocess.run(
                [binary, "--print", "--provider", "fixture", "--model", "fixture",
                 "--no-context", "Verify both local files"],
                env={"HOME": str(home), "PATH": os.environ["PATH"], "RUST_LOG": "debug",
                     "LANG": "C"}, capture_output=True, cwd=root, timeout=30,
            )
        finally:
            server.shutdown()
            worker.join(timeout=3)

    output = run.stdout + run.stderr
    assert b"sentinel" not in output and "sentinel" not in repr(requests), mode
    expected = {"done": 4, "ok": 4, "exhausted": 3, "repeat": 3}.get(mode, 2)
    assert len(requests) == expected, (mode, len(requests))
    for request in requests[1:]:
        tools = [m for m in request["messages"] if m.get("role") == "tool"]
        first = [m for m in tools if m.get("tool_call_id") == "first"]
        assert len(first) == 1 and "counter-read-one" in first[0]["content"], mode
    if len(requests) > 2:
        assert [v["function"]["name"] for v in requests[2]["tools"]] == ["read"], mode
        assert "invalid_json" in repr(requests[2]["messages"]), mode
    if mode in ERRORS:
        assert run.returncode != 0 and ERRORS[mode] in output, mode
    else:
        assert [m["tool_call_id"] for m in tools] == ["first", "fixed"], mode
        assert "counter-read-two" in tools[1]["content"], mode
        assert b"correction-complete" in run.stdout and run.returncode == 0, mode
        assert "invalid_json" not in repr(requests[-1]["messages"]), mode
    print(f"PASS {mode} ({len(requests)} requests)")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: python3 -B scripts/verify_i448_tool_recovery.py PATH_TO_TALOS")
    for case in ("ok", "done", *ERRORS):
        with tempfile.TemporaryDirectory() as temp:
            check(Path(sys.argv[1]).resolve(strict=True), Path(temp), case)
