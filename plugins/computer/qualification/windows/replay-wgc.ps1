# Run in an interactive disposable Windows desktop, with the built probe.
param([Parameter(Mandatory=$true)][string]$Probe)
$ErrorActionPreference = 'Stop'
$probePath = (Resolve-Path -LiteralPath $Probe).Path
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$nonce = [Guid]::NewGuid().ToString('N')
$forms = @()
$child = $null
try {
    foreach ($role in @('target', 'cover')) {
        $form = New-Object System.Windows.Forms.Form
        $forms += $form
        $form.Text = "Talos-I360-$nonce-$role"
        $form.FormBorderStyle = 'None'
        $form.StartPosition = 'Manual'
        $form.Bounds = New-Object System.Drawing.Rectangle(64, 64, 320, 240)
        $form.BackColor = if ($role -eq 'target') { [Drawing.Color]::Lime } else { [Drawing.Color]::Red }
        $form.TopMost = $true
        $form.Show()
        $form.BringToFront()
        $form.Refresh()
    }
    [Windows.Forms.Application]::DoEvents()
    if ($forms[0].Bounds -ne $forms[1].Bounds) { throw 'Fixture windows do not overlap exactly' }
    $start = New-Object Diagnostics.ProcessStartInfo($probePath, "$PID $nonce")
    $start.UseShellExecute = $false
    $child = [Diagnostics.Process]::Start($start)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (!$child.HasExited) {
        [Windows.Forms.Application]::DoEvents()
        if ($timer.Elapsed.TotalSeconds -gt 30) { throw 'WGC fixture timed out' }
        Start-Sleep -Milliseconds 10
    }
    if ($child.ExitCode -ne 0) { throw "WGC pixel qualification exited $($child.ExitCode)" }
} finally {
    if ($null -ne $child) {
        if (!$child.HasExited) { $child.Kill(); $child.WaitForExit() }
        $child.Dispose()
    }
    foreach ($form in $forms) { $form.Dispose() }
}
