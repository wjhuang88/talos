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
timeout 15 /candidate windows
a=$(jq -r '.[]|select(.title=="Fixture-A")|.id' /tmp/windows)
b=$(jq -r '.[]|select(.title=="Fixture-B")|.id' /tmp/windows)
niri msg action focus-window --id "$b"
timeout 25 python3 /fixture/probe.py | tail -1
niri msg -j focused-window | jq '{id,title}'
kill "$(jq -r '.[]|select(.title=="Fixture-A")|.pid' /tmp/windows)"
for attempt in $(seq 1 50); do niri msg -j windows | jq -e 'all(.[];.title!="Fixture-A")' >/dev/null && break; sleep .1; done
sed "s/title='Fixture-A'/window_id=$a/" /fixture/probe.py >/tmp/stale.py
timeout 25 python3 /tmp/stale.py | tail -1
