// Run on a disposable, unlocked macOS desktop with a built xcap probe.
import AppKit
import Foundation
import Darwin

guard CommandLine.arguments.count == 2 else {
    fputs("usage: swift replay-window.swift /absolute/path/to/probe\n", stderr)
    exit(2)
}

let probe = URL(fileURLWithPath: CommandLine.arguments[1])
let app = NSApplication.shared
app.setActivationPolicy(.regular)
let nonce = UUID().uuidString.replacingOccurrences(of: "-", with: "")
let rect = NSRect(x: 80, y: 80, width: 240, height: 180)

func fixture(_ role: String, _ color: NSColor) -> NSWindow {
    let window = NSWindow(contentRect: rect, styleMask: [.titled], backing: .buffered, defer: false)
    window.title = "Talos-I360-\(nonce)-\(role)"
    window.backgroundColor = color
    window.isReleasedWhenClosed = false
    window.setFrameOrigin(rect.origin)
    return window
}

let target = fixture("target", NSColor(srgbRed: 0, green: 1, blue: 0, alpha: 1))
let cover = fixture("cover", NSColor(srgbRed: 1, green: 0, blue: 0, alpha: 1))
let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: false,
                                       attributes: [.posixPermissions: 0o700])
let phases = ["target", "cover", "overlap"]

func finish(_ status: Int32) -> Never {
    try? FileManager.default.removeItem(at: directory)
    target.close()
    cover.close()
    exit(status)
}

func runPhase(_ index: Int) {
    let phase = phases[index]
    let child = Process()
    child.executableURL = probe
    child.arguments = [String(getpid()), nonce, phase, directory.path]
    app.activate(ignoringOtherApps: true)
    if phase == "cover" { target.orderOut(nil) } else { target.orderFrontRegardless() }
    if phase == "target" { cover.orderOut(nil) } else { cover.orderFrontRegardless() }
    target.displayIfNeeded()
    cover.displayIfNeeded()
    child.terminationHandler = { process in
        DispatchQueue.main.async {
            if process.terminationStatus != 0 || index + 1 == phases.count {
                finish(process.terminationStatus)
            }
            runPhase(index + 1)
        }
    }
    do {
        try child.run()
    } catch {
        fputs("could not launch qualification probe\n", stderr)
        finish(1)
    }
    DispatchQueue.main.asyncAfter(deadline: .now() + 30) {
        guard child.isRunning else { return }
        kill(child.processIdentifier, SIGKILL)
    }
}
DispatchQueue.main.async { runPhase(0) }
app.run()
