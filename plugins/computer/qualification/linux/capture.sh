set -eu
/xvfb :37 -screen 0 800x600x24 -nolisten tcp >/tmp/xlog 2>&1 &
for attempt in $(seq 1 50); do
    test -S /tmp/.X11-unix/X37 && break
    sleep .1
done
/fixture/capture
