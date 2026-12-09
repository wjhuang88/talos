import gi, signal, json, os
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, GLib
Gtk.init()
windows = {}
def exit_during_change(entry):
    if entry.get_text() == "disconnect-fixture":
        report()
        os._exit(0)

def create(role):
    w = Gtk.Window(title="Fixture-" + role)
    e = Gtk.Entry()
    e.connect("changed", exit_during_change)
    w.set_child(e)
    w.present()
    windows[role] = (w, e)
def replace():
    windows.pop("A")[0].destroy()
    create("A")
    windows["B"][0].present()
    return True
def swap():
    wa, ea = windows["A"]
    wb, eb = windows["B"]
    wa.set_child(None)
    wb.set_child(None)
    wa.set_child(eb)
    wb.set_child(ea)
    windows.update(A=(wa, eb), B=(wb, ea))
    return True

def report():
    print(json.dumps({r:e.get_text() for r,(_,e) in windows.items()}, ensure_ascii=False), flush=True)
    return True
empty = Gtk.Window(title="Fixture-Empty")
empty.set_child(Gtk.Label(label="Read only"))
empty.present()
create("A")
create("B")
GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGUSR1, replace)
GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGUSR2, report)
GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGHUP, swap)
GLib.MainLoop().run()
