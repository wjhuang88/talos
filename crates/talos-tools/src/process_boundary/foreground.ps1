if ($ExecutionContext.SessionState.LanguageMode -ne 'FullLanguage') {
    throw 'PowerShell cannot prepare redirected UTF-8 output in this language mode.'
}
# Only the child owns these writers. Keep PowerShell diagnostics in UTF-8.
$ErrorActionPreference = 'Stop'
try {
    $utf8 = [Text.UTF8Encoding]::new($false)
    $stdout = [IO.StreamWriter]::new([Console]::OpenStandardOutput(), $utf8)
    $stderr = [IO.StreamWriter]::new([Console]::OpenStandardError(), $utf8)
    $stdout.AutoFlush = $true
    $stderr.AutoFlush = $true
    [Console]::SetOut($stdout)
    [Console]::SetError($stderr)
    # Read to EOF before parsing. Even syntax diagnostics use the new writers.
    $reader = [IO.StreamReader]::new([Console]::OpenStandardInput(), [Text.UTF8Encoding]::new($false, $true), $false)
    $source = $reader.ReadToEnd()
    if ($source.Length -ne __UNITS__) { throw 'Incomplete PowerShell command.' }
    # Only selected together with a private CREATE_NO_WINDOW console.
    # Framework native readers use this encoding before objects reach the
    # pipeline. $OutputEncoding controls input to programs and stays intact.
    $page = __NATIVE_PAGE__
    if ($page) {
        if ($page -eq 65001) {
            [Console]::OutputEncoding = $utf8
        } elseif ($page -eq 936) {
            [Console]::OutputEncoding = [Text.Encoding]::GetEncoding(936)
        } else {
            throw 'Unsupported native output encoding.'
        }
        if ([Console]::OutputEncoding.CodePage -ne $page -or
            [Console]::Out.Encoding.CodePage -ne 65001 -or
            [Console]::Error.Encoding.CodePage -ne 65001) {
            throw 'Cannot prepare native output in PowerShell.'
        }
    }
    # Match ConsoleHost's top-level pipeline. A nested script block resets
    # $? on return. Out-Default streams results instead of collecting them.
    $space = [RunspaceFactory]::CreateRunspace($Host)
    $space.Open()
    if ($space.SessionStateProxy.LanguageMode -ne $ExecutionContext.SessionState.LanguageMode) {
        throw 'PowerShell language mode changed.'
    }
    $pipeline = $space.CreatePipeline($source, $true)
    $pipeline.Commands.Add('Out-Default')
    $null = $pipeline.Invoke()
    $ok = $space.SessionStateProxy.GetVariable('?')
} catch {
    # Prefer the user's error and position over the bootstrap Invoke call.
    $record = $_.Exception.InnerException.ErrorRecord
    if ($null -ne $record) {
        [Console]::Error.WriteLine($record.ToString())
        if ($record.InvocationInfo.PositionMessage) {
            [Console]::Error.WriteLine($record.InvocationInfo.PositionMessage)
        }
    } else {
        [Console]::Error.WriteLine($_.Exception.Message)
    }
    exit 1
} finally {
    if ($null -ne $pipeline) { $pipeline.Dispose() }
    if ($null -ne $space) { $space.Dispose() }
}
# Leave explicit exit codes set on the host intact. On implicit failure
# signal a false final $? without printing an extra error or calling exit.
if (!$ok) { Write-Error 'Command failed' -ErrorAction Ignore }
