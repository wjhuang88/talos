import AppKit
import Darwin
import Foundation

let helperReplay = CommandLine.arguments.count == 5
guard (CommandLine.arguments.count == 3 || helperReplay), (helperReplay ? ["granted", "denied", "withdraw"] : ["granted", "denied"]).contains(CommandLine.arguments[2])
else { exit(2) }
let granted = CommandLine.arguments[2] == "granted"
let withdraw = CommandLine.arguments[2] == "withdraw"
let app = NSApplication.shared
app.setActivationPolicy(.regular)
let nonce = UUID().uuidString
let child = Process()
child.executableURL = URL(fileURLWithPath: CommandLine.arguments[1])
let confirmationPipe = withdraw ? Pipe() : nil
if let confirmationPipe {
    child.standardInput = confirmationPipe
}
if helperReplay {
    // The driver verifies the exact native denial before exiting successfully.
    child.arguments = [CommandLine.arguments[3], CommandLine.arguments[4], String(getpid()), nonce] + (withdraw ? ["--withdraw"] : (granted ? [] : ["--denied"]))
} else {
    child.arguments = [String(getpid()), nonce]
}
var windows: [NSWindow] = []
var fields: [NSTextField] = []
for role in ["target", "cover"] {
    let window = NSWindow(contentRect: NSRect(x: 80, y: 80, width: 240, height: 120),
                          styleMask: [.titled], backing: .buffered, defer: false)
    window.isReleasedWhenClosed = false
    window.title = "Talos-I360-\(nonce)-\(role)"
    let field = NSTextField(frame: NSRect(x: 20, y: 40, width: 180, height: 24))
    field.stringValue = "initial"
    window.contentView?.addSubview(field)
    windows.append(window)
    fields.append(field)
}
func finish(_ code: Int32) -> Never {
    for window in windows { window.close() }
    exit(code)
}
DispatchQueue.main.async {
    app.activate(ignoringOtherApps: true)
    for window in windows { window.orderFrontRegardless(); window.displayIfNeeded() }
    child.terminationHandler = { process in
        DispatchQueue.main.async {
            let ok = process.terminationReason == .exit && process.terminationStatus == ((helperReplay || granted) ? 0 : 77)
                && fields[0].stringValue == (granted ? "目标✓" : "initial")
                && fields[1].stringValue == "initial"
            finish(ok ? 0 : 1)
        }
    }
    do { try child.run() } catch { finish(1) }
    if let confirmationPipe {
        DispatchQueue.global().async {
            guard readLine() != nil else { return }
            try? confirmationPipe.fileHandleForWriting.write(contentsOf: Data("\n".utf8))
            try? confirmationPipe.fileHandleForWriting.close()
        }
    }
    DispatchQueue.main.asyncAfter(deadline: .now() + (withdraw ? 180 : 30)) {
        if child.isRunning {
            let pid = child.processIdentifier
            // The driver establishes its own group before starting the helper.
            if helperReplay && getpgid(pid) == pid { kill(-pid, SIGKILL) }
            else { kill(pid, SIGKILL) }
        }
    }
}
app.run()
