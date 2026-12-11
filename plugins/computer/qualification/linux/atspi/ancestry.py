import gi, sys, time, signal, os, json, subprocess
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib
pid = int(sys.argv[1])
window_paths = {}
def entries():
    found = {}
    desktop = Atspi.get_desktop(0)
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app.get_process_id() != pid:
            continue
        app.clear_cache()
        for j in range(app.get_child_count()):
            window = app.get_child_at_index(j)
            name = window.get_name()
            if name not in ("Fixture-A","Fixture-B"): continue
            window_paths[name] = window.path
            stack = [window]
            while stack:
                obj = stack.pop()
                if "EditableText" in obj.get_interfaces():
                    assert name not in found
                    found[name] = obj
                stack.extend(obj.get_child_at_index(k) for k in range(obj.get_child_count()))
    return found
def identity(o):
    return o.app.bus_name, o.path
def wait_for_entries(previous=None):
    for _ in range(100):
        while GLib.MainContext.default().iteration(False): pass
        try:
            found = entries()
            if len(found) == 2 and identity(found['Fixture-A']) != previous: return found
        except GLib.Error: pass
        time.sleep(.05)
    raise RuntimeError("missing fixture")
def report(expected):
    path='/tmp/gtk-reports'
    length=os.path.getsize(path)
    os.kill(pid,signal.SIGUSR2)
    for _ in range(100):
        with open(path) as f:
            f.seek(length)
            line=f.readline()
        if line:
            assert json.loads(line)==expected,line
            return
        time.sleep(.03)
    raise RuntimeError('missing app receipt')
found = wait_for_entries()
a,b = found['Fixture-A'],found['Fixture-B']
assert a.app.bus_name == b.app.bus_name and a.path != b.path
owner, path = identity(a)
win = window_paths["Fixture-A"]
wrong = subprocess.run(["/probe",owner,window_paths["Fixture-B"],path,"wrong"],capture_output=True)
assert wrong.returncode != 0
report({"A":"","B":""})
subprocess.run(["/probe",owner,win,path,"目标✓"], check=True)
report({"A":"目标✓","B":""})
if os.environ.get("NIRI_SOCKET"):
    def fixture_window(name):
        windows = json.loads(subprocess.check_output(["niri", "msg", "--json", "windows"]))
        window, = [w for w in windows if w["title"] == "Fixture-" + name]
        return window

    def focus(name):
        window_id = fixture_window(name)["id"]
        subprocess.run(["niri", "msg", "action", "focus-window", "--id", str(window_id)], check=True)
        for _ in range(100):
            if fixture_window(name)["is_focused"]:
                return
            time.sleep(.02)
        raise RuntimeError("compositor did not confirm focus on " + name)

    focus("A")
    with subprocess.Popen(
        ["/probe", owner, win, path, "焦点✓"],
        env=dict(os.environ, FIXTURE_PAUSE_BEFORE_WRITE="1"),
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
    ) as race:
        assert race.stdout.readline().strip() == "parent-checked"
        focus("B")
        receipt, _ = race.communicate("resume\n", timeout=5)
        assert race.returncode == 0 and receipt.strip() == "Accepted", receipt
    report({"A":"焦点✓","B":""})
    assert fixture_window("B")["is_focused"]
    print("GTK confirmed the bound write reached A while compositor focus stayed on B.")
    subprocess.run(["/probe", owner, win, path, "目标✓"], check=True)
for check, expected, after in [(1,"Refused","目标✓"), (2,"Refused","目标✓"), (3,"Indeterminate","新值")]:
    run = subprocess.run(["/probe",owner,win,path,"新值"],env=dict(os.environ,FIXTURE_REVOKE_AT=str(check)),capture_output=True,text=True)
    assert run.stdout.strip() == expected, (run.stdout,run.stderr)
    report({"A":after,"B":""})
print("Verified pre-dispatch refusals and post-dispatch indeterminate receipt against GTK readback.")
oversized = "é" * 8192 + "x"  # 16 KiB plus one UTF-8 byte
over = subprocess.run(["/probe", owner, win, path, oversized], capture_output=True, text=True)
assert over.stdout.strip() == "Refused", over.stderr
report({"A":"新值","B":""})
for mismatch in ("session", "window", "observation", "element", "deadline"):
    run = subprocess.run(
        ["/probe", owner, win, path, "unexpected"],
        env=dict(os.environ, FIXTURE_MISMATCH=mismatch), capture_output=True, text=True,
    )
    assert run.stdout.strip() == "Refused", (mismatch, run.stderr)
    report({"A":"新值","B":""})
old_identity = identity(a)
os.kill(pid, signal.SIGUSR1)
fresh = wait_for_entries(old_identity)
assert identity(fresh['Fixture-B']) == identity(b)
refused = subprocess.run(["/probe", owner,win,path,"stale"], capture_output=True)
assert refused.returncode != 0, "unexpected stale write"
print("Rust stale result:", refused.stderr.decode().strip())
report({"A":"","B":""})
print('Same PID and bus owner: distinct element paths; GTK confirmed intended Unicode and rejected stale write after same-title recreation.')

owner, path = identity(fresh["Fixture-A"])
with subprocess.Popen(
    ["/probe", owner, window_paths["Fixture-A"], path, "unexpected"],
    env=dict(os.environ, FIXTURE_PAUSE_BEFORE_WRITE="1"),
    stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
) as race:
    assert race.stdout.readline().strip() == "parent-checked"
    os.kill(pid, signal.SIGHUP)
    moved = wait_for_entries((owner, path))
    assert identity(moved["Fixture-B"]) != (owner, path)
    receipt, _ = race.communicate("resume\n", timeout=5)
    assert receipt.strip() == "Indeterminate", receipt
report({"A":"","B":""})
fresh = moved
owner, path = identity(fresh["Fixture-A"])
subprocess.run(["/probe", "--registry", owner], check=True, timeout=5)
with open("/tmp/gtk-reports") as reports:
    reports.seek(0, os.SEEK_END)
    os.kill(pid, signal.SIGUSR2)
    for _ in range(100):
        line = reports.readline()
        if line:
            break
        time.sleep(.03)
    values = json.loads(line)
    assert sorted(values.values()) == ["registry-0", "registry-1"], values
with open("/tmp/gtk-reports") as reports:
    reports.seek(0, os.SEEK_END)
    disconnected = subprocess.run(
        ["/probe", owner, window_paths["Fixture-A"], path, "disconnect-fixture"],
        capture_output=True, text=True, timeout=5,
    )
    assert disconnected.stdout.strip() == "Indeterminate", disconnected
    assert json.loads(reports.readline()) == {"A": "disconnect-fixture", "B": values["B"]}
print("GTK exited during mutation; the peer lost its reply and reported Indeterminate.")
