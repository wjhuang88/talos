set -eu
mkdir -m700 /tmp/home /tmp/runtime
mkdir -m1777 /tmp/.X11-unix
/xvfb :37 -screen 0 800x600x24 -nolisten tcp >/tmp/xlog 2>&1 &
for i in $(seq 1 100); do test -S /tmp/.X11-unix/X37 && break; sleep .05; done
python3 /fixture/same-app.py >/tmp/gtk-reports &
python3 /fixture/ancestry.py "$!"
