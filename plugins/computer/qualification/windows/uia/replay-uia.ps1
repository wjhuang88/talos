param([Parameter(Mandatory=$true)][string]$Probe)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
$probePath = (Resolve-Path -LiteralPath $Probe).Path
$nonce = [Guid]::NewGuid().ToString('N')
$forms = @()
$boxes = @()
$child = $null
try {
    foreach ($role in @('target', 'cover')) {
        $form = New-Object Windows.Forms.Form
        $forms += $form
        $form.Text = "Talos-I360-$nonce-$role"
        $box = New-Object Windows.Forms.TextBox
        $boxes += $box
        $box.Text = "initial-$role"
        $box.Tag = 0
        $box.add_TextChanged({ param($sender, $eventArgs) $sender.Tag = 1 + [int]$sender.Tag })
        $form.Controls.Add($box)
        $form.Show()
    }
    $forms[1].Activate()
    [Windows.Forms.Application]::DoEvents()
    $child = Start-Process -FilePath $probePath -ArgumentList @("$PID", $nonce,
        $forms[0].Handle.ToInt64(), $boxes[0].Handle.ToInt64()) -NoNewWindow -PassThru
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (!$child.HasExited) {
        [Windows.Forms.Application]::DoEvents()
        if ($timer.Elapsed.TotalSeconds -gt 30) { throw 'UIA fixture timed out' }
        Start-Sleep -Milliseconds 10
    }
    [Windows.Forms.Application]::DoEvents()
    $expected = -join ([char[]]@(0x76EE, 0x6807, 0x2713))
    if ($child.ExitCode -ne 0 -or $boxes[0].Text -cne $expected -or $boxes[0].Tag -lt 1 -or
        $boxes[1].Text -cne 'initial-cover' -or $boxes[1].Tag -ne 0) { throw 'UIA readback failed' }
    Write-Output 'Target received Unicode via UIA; cover reported zero text changes.'
} finally {
    if ($null -ne $child) {
        if (!$child.HasExited) { $child.Kill(); $child.WaitForExit() }
        $child.Dispose()
    }
    foreach ($form in $forms) { $form.Dispose() }
}
