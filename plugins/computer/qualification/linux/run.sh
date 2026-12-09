set -eu
mkdir -m700 /tmp/test-home /tmp/runtime
/xvfb :37 -screen 0 800x600x24 -nolisten tcp >/tmp/xlog 2>&1 &
for attempt in $(seq 1 50); do test -S /tmp/.X11-unix/X37 && break; sleep .1; done
/fixture/listener >/tmp/events &
for attempt in $(seq 1 50); do grep -q ready /tmp/events && break; sleep .1; done
for name in A B; do id=$(xdotool search --name "^Fixture-$name$"); xdotool windowfocus --sync "$id"; xdotool key y; done
test "$(cat /tmp/events)" = "$(printf 'ready\nA\nB\n')"
echo baseline-confirmed
/candidate windows || echo windows-exit=$?
/candidate screenshot || echo screenshot-exit=$?
timeout 30 python3 /fixture/probe.py
cat /tmp/events
