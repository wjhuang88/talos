// Run only with a process and nonce supplied by the private fixture launcher.
import ApplicationServices
import Darwin
import Foundation

func attribute(_ element: AXUIElement, _ key: CFString) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, key, &value) == .success else { return nil }
    return value
}

guard CommandLine.arguments.count == 3,
      let pid = Int32(CommandLine.arguments[1]), pid > 0,
      let nonce = UUID(uuidString: CommandLine.arguments[2]) else { exit(2) }
guard AXIsProcessTrusted() else { exit(77) }
let app = AXUIElementCreateApplication(pid)
guard AXUIElementSetMessagingTimeout(app, 2) == .success,
      let windows = attribute(app, kAXWindowsAttribute as CFString) as? [AXUIElement]
else { exit(1) }
let targets = windows.filter {
    attribute($0, kAXTitleAttribute as CFString) as? String == "Talos-I360-\(nonce.uuidString)-target"
}
guard targets.count == 1,
      let children = attribute(targets[0], kAXChildrenAttribute as CFString) as? [AXUIElement]
else { exit(1) }
let fields = children.filter {
    attribute($0, kAXRoleAttribute as CFString) as? String == kAXTextFieldRole as String
}
guard fields.count == 1 else { exit(1) }
let field = fields[0]
var writable = DarwinBoolean(false)
guard let owningWindow = attribute(field, kAXWindowAttribute as CFString),
      CFEqual(owningWindow, targets[0]),
      attribute(field, kAXValueAttribute as CFString) as? String == "initial",
      AXUIElementIsAttributeSettable(field, kAXValueAttribute as CFString, &writable) == .success,
      writable.boolValue, AXIsProcessTrusted() else { exit(1) }
exit(AXUIElementSetAttributeValue(field, kAXValueAttribute as CFString, "目标✓" as CFString) == .success ? 0 : 1)
