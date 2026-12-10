#!/bin/sh
set -eu
case "${1:-}" in
  x11) script=run.sh ;;
  x11-capture) script=capture.sh ;;
  niri) script=niri.sh ;;
  *) echo 'usage: sh replay.sh {x11|niri} /absolute/path/to/computer-use-linux /absolute/path/to/Xvfb' >&2; echo '       sh replay.sh x11-capture /absolute/path/to/Xvfb' >&2; exit 2 ;;
esac
if [ "$script" = capture.sh ]; then
  xvfb=$(realpath "$2")
  set --
else
  candidate=$(realpath "$2")
  xvfb=$(realpath "$3")
  set -- --ro-bind "$candidate" /candidate
fi
source_dir=$(dirname "$(realpath "$0")")
fixture_dir=$(mktemp -d)
trap 'rm -rf "$fixture_dir"' EXIT
cp "$source_dir"/*.sh "$source_dir"/probe.py "$fixture_dir/"
if [ "$script" = capture.sh ]; then
  cc -Wall -Wextra "$source_dir/capture.c" -lXcomposite -lX11 -o "$fixture_dir/capture"
else
  cc -Wall -Wextra "$source_dir/listener.c" -lX11 -o "$fixture_dir/listener"
fi
timeout 90 bwrap --unshare-all --die-with-parent --clearenv \
  --setenv PATH /usr/bin --setenv HOME /tmp/test-home --setenv XDG_RUNTIME_DIR /tmp/runtime \
  --setenv XDG_SESSION_TYPE x11 --setenv DISPLAY :37 \
  --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib /lib64 --symlink usr/bin /bin \
  --ro-bind /etc /etc --dev /dev --proc /proc --tmpfs /tmp --dir /run \
  --ro-bind "$fixture_dir" /fixture --ro-bind "$xvfb" /xvfb "$@" \
  -- dbus-run-session -- sh "/fixture/$script"
