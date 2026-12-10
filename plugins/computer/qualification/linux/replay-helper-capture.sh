#!/bin/sh
# Arguments are the built qualify_x11_capture example and Xvfb.
set -eu
example=$(realpath "${1:?expected helper qualification example}")
xvfb=$(realpath "${2:?expected Xvfb executable}")
timeout 60 bwrap --unshare-all --die-with-parent --clearenv --setenv PATH /usr/bin \
  --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib /lib64 --symlink usr/bin /bin \
  --ro-bind /etc /etc --dev /dev --proc /proc --tmpfs /tmp --dir /run \
  --ro-bind "$example" /qualify --ro-bind "$xvfb" /xvfb -- sh -ec '
    mkdir -m 1777 /tmp/.X11-unix
    /xvfb :37 -screen 0 800x600x24 -nolisten tcp &
    for attempt in $(seq 1 100); do
      test -S /tmp/.X11-unix/X37 && break
      sleep .05
    done
    exec /qualify /tmp/.X11-unix/X37
  '
