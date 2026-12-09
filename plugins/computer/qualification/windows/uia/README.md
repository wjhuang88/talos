# Windows UI Automation text replacement fixture

In this directory on a disposable interactive Windows desktop, run:

```powershell
cargo +1.99.0 build --locked --target x86_64-pc-windows-msvc
.\replay-uia.ps1 .\target\x86_64-pc-windows-msvc\debug\i360-uia-qualification.exe
```

The launcher owns both text boxes and gives the cover a distinct sentinel value. Checking the value precondition before parent identity would return a generic failure, which fails the negative test. It first supplies the other window’s textbox, requiring the specific parent-mismatch exit code 77 and zero change events on both controls. The probe reads the target through UIA ValuePattern, checks its process, parent and per-run window title, then sets a Unicode value. The launcher checks the resulting values and change events on both controls. Record the Windows build, DPI, integrity level, desktop session, executable digest and result. This covers one stable control. Reparenting, denial and session loss need separate qualification before product dispatch.

The fixture pins uiautomation 0.25.3 with default features. Its pattern-only build imports a disabled input module. The probe calls only semantic APIs. The product helper does not depend on this fixture.
