"""Drive the helper from the private native two-window launcher."""
import argparse
import json
import os
import signal
import sys
import subprocess
import uuid


def replay(helper, pid, nonce, window, denied=False, withdraw=False):
    session = str(uuid.uuid4())
    args = [helper, "--qualification-session", pid, nonce, session]
    if window:
        args.append(window)
    if denied:
        result = subprocess.run(args, input="", capture_output=True, encoding="utf-8", timeout=10)
        if (result.returncode != 1 or result.stdout or
                result.stderr.strip() != 'Error: "Accessibility permission denied"'):
            raise RuntimeError("expected passive AX denial before inventory: " + repr(result))
        return
    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          encoding="utf-8") as child:
        def call(operation):
            request = {"version": "talos.computer.executor/v1", "operation": operation}
            child.stdin.write(json.dumps(request) + "\n")
            child.stdin.flush()
            return json.loads(child.stdout.readline())

        try:
            inventory = call({"list_windows": {"session": session}})
            [target_window] = inventory["windows"]
            if target_window["session"] != session:
                raise RuntimeError("inventory session mismatch")
            snapshot = call({"observe_semantic": target_window})["semantic_observed"]
            if snapshot["observation"]["window"] != target_window:
                raise RuntimeError("observation window mismatch")
            [element] = snapshot["elements"]
            target = {"observation": snapshot["observation"], "element": element}
            if withdraw:
                print(f"Helper PID {child.pid}: withdraw Accessibility, then press Enter.", flush=True)
                input()
                # Use a new observation request: an expired element token could also refuse a write.
                response = call({"observe_semantic": target_window})
                if response != "stale_target":
                    raise RuntimeError("semantic observation remained available after withdrawal")
                print(f"Helper PID {child.pid}: post-withdrawal observation refused", flush=True)
                child.stdin.close()
                if child.wait(timeout=5) != 0:
                    raise RuntimeError("helper exited unsuccessfully")
                return
            if call({"set_value": {"target": target, "value": "目标✓"}}) != {"completed": {}}:
                raise RuntimeError("write failed")
            if call({"set_value": {"target": target, "value": "replayed"}}) != "stale_target":
                raise RuntimeError("helper accepted consumed reference")
            child.stdin.close()
            if child.wait(timeout=5) != 0:
                raise RuntimeError("helper exited unsuccessfully")
        finally:
            if child.poll() is None:
                child.kill()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("helper", "pid", "nonce"):
        parser.add_argument(argument)
    parser.add_argument("window", nargs="?")
    parser.add_argument("--denied", action="store_true")
    parser.add_argument("--withdraw", action="store_true")
    options = parser.parse_args()
    if sys.platform == "darwin":
        # Foundation can already have placed this driver in its own group.
        if os.getpgrp() != os.getpid():
            os.setpgid(0, 0)

        def timed_out(signum, frame):
            raise TimeoutError("native helper replay exceeded its deadline")

        signal.signal(signal.SIGALRM, timed_out)
        signal.alarm(175 if options.withdraw else 25)
    replay(options.helper, options.pid, options.nonce, options.window, options.denied, options.withdraw)
