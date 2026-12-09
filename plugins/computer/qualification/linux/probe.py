"""Send one targeted key request to the pinned candidate on the fixture desktop."""
import json
import subprocess
import sys

process = subprocess.Popen(
    ["/candidate", "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
)


def send(message):
    process.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
    process.stdin.flush()


def call(request_id, method, params):
    send({"id": request_id, "method": method, "params": params})
    for line in process.stdout:
        response = json.loads(line)
        if response.get("id") == request_id:
            return response["result"]
    raise RuntimeError("candidate closed the connection before replying")


try:
    call(1, "initialize", {
        "protocolVersion": "2024-11-05",
        "capabilities": {},
        "clientInfo": {"name": "fixture", "version": "1"},
    })
    send({"method": "notifications/initialized"})
    target = {"window_id": int(sys.argv[1])} if len(sys.argv) == 2 else {"title": "Fixture-A"}
    result = call(2, "tools/call", {
        "name": "press_key", "arguments": {"key": "x", **target}
    })
    print(json.dumps(result["structuredContent"]))
finally:
    process.stdin.close()
    exit_code = process.wait(timeout=5)
    if exit_code:
        raise subprocess.CalledProcessError(exit_code, process.args)
