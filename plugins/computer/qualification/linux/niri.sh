set -eu
mkdir -m700 /tmp/test-home /tmp/runtime
/xvfb :37 -screen 0 800x600x24 -nolisten tcp >/tmp/xlog 2>&1 &
for attempt in $(seq 1 50); do test -S /tmp/.X11-unix/X37 && break; sleep .1; done
export WINIT_UNIX_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1
touch /tmp/config.kdl
niri -c /tmp/config.kdl >/tmp/niri-log 2>&1 &
pid=$!
for attempt in $(seq 1 100); do
  sock=$(find /tmp/runtime -name 'niri*.sock' -print -quit)
  test -n "$sock" && break
  kill -0 "$pid" 2>/dev/null || break
  sleep .1
done
tail -14 /tmp/niri-log
test -n "$sock"
export NIRI_SOCKET="$sock" WAYLAND_DISPLAY=$(basename "$(find /tmp/runtime -type s -name 'wayland-*' -print -quit)") GDK_BACKEND=wayland XDG_CURRENT_DESKTOP=niri XDG_SESSION_TYPE=wayland
zenity --entry --title=Fixture-A >/dev/null 2>&1 &
zenity --entry --title=Fixture-B >/dev/null 2>&1 &
for attempt in $(seq 1 100); do
  niri msg -j windows >/tmp/windows
  grep -q Fixture-A /tmp/windows && grep -q Fixture-B /tmp/windows && break
  sleep .1
done
cat /tmp/windows
timeout 15 /candidate windows >/tmp/candidate-windows
cat /tmp/candidate-windows
a=$(jq -r '.[]|select(.title=="Fixture-A")|.id' /tmp/windows)
b=$(jq -r '.[]|select(.title=="Fixture-B")|.id' /tmp/windows)
jq -e --argjson a "$a" --argjson b "$b" '.backend == "niri" and any(.windows[]; .window_id == $a and .title == "Fixture-A") and any(.windows[]; .window_id == $b and .title == "Fixture-B")' /tmp/candidate-windows
niri msg action focus-window --id "$b"
niri msg -j focused-window >/tmp/focused
jq -e --argjson id "$b" '.id == $id' /tmp/focused
timeout 25 python3 /fixture/probe.py >/tmp/key-result
jq -e '.ok == false and (.message | contains("remote desktop portal could not start"))' /tmp/key-result
cat /tmp/key-result
niri msg -j focused-window >/tmp/focused
jq -e --argjson id "$a" '.id == $id' /tmp/focused
cat /tmp/focused
kill "$(jq -r '.[]|select(.title=="Fixture-A")|.pid' /tmp/windows)"
for attempt in $(seq 1 50); do niri msg -j windows | jq -e 'all(.[];.title!="Fixture-A")' >/dev/null && break; sleep .1; done
timeout 25 python3 /fixture/probe.py "$a" >/tmp/stale-result
cat /tmp/stale-result
jq -e '.ok == false and (.message | contains("No window matched window_id"))' /tmp/stale-result
