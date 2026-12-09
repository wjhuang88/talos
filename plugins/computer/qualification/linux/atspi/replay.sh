#!/bin/sh
# Run with an absolute Xvfb executable, the built qualify_atspi example, and x11 or niri.
set -eu
xvfb=$(realpath "${1:?Xvfb executable}")
probe=$(realpath "${2:?qualify_atspi executable}")
fixture=$(dirname "$(realpath "$0")")
case "${3:?x11 or niri}" in
    x11) script=ancestry.sh; home=/tmp/home ;;
    niri) script=ancestry-niri.sh; home=/tmp/test-home ;;
    *) exit 2 ;;
esac
exec timeout 30 bwrap --unshare-all --die-with-parent --clearenv \
    --setenv PATH /usr/bin --setenv HOME "$home" --setenv XDG_RUNTIME_DIR /tmp/runtime \
    --setenv LANG C.UTF-8 --setenv DISPLAY :37 --setenv GDK_BACKEND x11 --setenv GTK_A11Y atspi \
    --ro-bind /etc /etc --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib /lib64 \
    --symlink usr/bin /bin --dev /dev --proc /proc --tmpfs /tmp --dir /run \
    --ro-bind "$fixture" /fixture --ro-bind "$probe" /probe \
    --ro-bind "$xvfb" /xvfb -- dbus-run-session -- sh "/fixture/$script"
