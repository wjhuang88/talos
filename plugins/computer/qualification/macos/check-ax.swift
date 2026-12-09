import ApplicationServices
import Darwin

// Passive check of the current process. Never request a change to its grant.
if AXIsProcessTrusted() {
    print("Accessibility granted")
    exit(0)
}
print("Accessibility denied")
exit(77)
