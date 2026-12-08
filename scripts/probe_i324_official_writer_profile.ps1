# I324 test-only official Git package oracle; never point at an installed Git.
param([ValidateSet('MinGit','PortableGit')][string]$Package = 'MinGit', [switch]$SelectedWriterOnly, [switch]$PeImportsOnly, [switch]$GlobalMatrix, [switch]$ReferenceVersion)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Native Windows PowerShell 7 required.' }
$packages = @{
    MinGit = @{ Name='MinGit-2.36.1-64-bit.zip'; Sha='a7a78c306dea018cc7ca3efe6a0d87c1dd7a43762705ccb0c5e31e3e44349207' }
    PortableGit = @{ Name='PortableGit-2.36.1-64-bit.7z.exe'; Sha='af17a2803c5c6406b9b60dfef2d34f72f218975f9d78df21005a44f6e2f0caf9' }
}
if ($ReferenceVersion -and -not $GlobalMatrix) { throw 'Reference version is matrix-only.' }
if ($GlobalMatrix -and ($Package -ne 'MinGit' -or $SelectedWriterOnly -or $PeImportsOnly)) { throw 'Global matrix uses MinGit native bin only.' }
$release = 'v2.36.1.windows.1'
if ($ReferenceVersion) {
    $release = 'v2.47.1.windows.1'
    # Git for Windows release announcement SHA-256, not a live latest URL.
    $packages['MinGit'] = @{ Name='MinGit-2.47.1-64-bit.zip'; Sha='50b04b55425b5c465d076cdb184f63a0cd0f86f6ec8bb4d5860114a713d2c29a' }
}
$root = Join-Path ([IO.Path]::GetTempPath()) ('talos-i324-profile-' + [guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($root) | Out-Null
try {
    $receipt = $packages[$Package]
    $archive = Join-Path $root $receipt.Name
    $uri = 'https://github.com/git-for-windows/git/releases/download/' + $release + '/' + $receipt.Name
    Invoke-WebRequest -Uri $uri -OutFile $archive -MaximumRedirection 5
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant() -cne $receipt.Sha) {
        throw 'Package checksum mismatch; nothing extracted or executed.'
    }
    $install = Join-Path $root 'package'
    if ($Package -eq 'MinGit') {
        Expand-Archive -LiteralPath $archive -DestinationPath $install
    } else {
        # Extract as data. Do not execute the self-extracting installer.
        $extractor = Join-Path $env:ProgramFiles '7-Zip/7z.exe'
        if (-not [IO.File]::Exists($extractor)) { throw 'Runner 7-Zip unavailable.' }
        & $extractor x -y "-o$install" $archive | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'PortableGit extraction failed.' }
    }
    if ($PeImportsOnly) {
        if ($SelectedWriterOnly) { throw 'Choose one oracle mode.' }
        # Static comparison only, using the hash-verified extracted archive.
        $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
        if (-not [IO.File]::Exists($vswhere)) { throw 'Runner vswhere unavailable.' }
        $vs = @(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)
        if ($LASTEXITCODE -ne 0 -or $vs.Count -ne 1) { throw 'Runner MSVC tools unavailable.' }
        $toolVersion = (Get-Content -LiteralPath (Join-Path $vs[0] 'VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt') -Raw).Trim()
        if ($toolVersion -notmatch '^\d+\.\d+\.\d+$') { throw 'Unexpected MSVC tool version.' }
        $dumpbin = Join-Path $vs[0] "VC/Tools/MSVC/$toolVersion/bin/Hostx64/x64/dumpbin.exe"
        if (-not [IO.File]::Exists($dumpbin)) { throw 'Runner dumpbin unavailable.' }
        $source = Join-Path $PSScriptRoot '../crates/talos-tools/src/git_write/pe_import_frontier_tests.rs'
        $harness = Join-Path $root 'pe-import-tests.exe'
        & rustc +1.99.0 --edition=2024 --test $source -o $harness
        if ($LASTEXITCODE -ne 0) { throw 'PE fixture harness build failed.' }
        & $harness
        if ($LASTEXITCODE -ne 0) { throw 'PE synthetic fixture tests failed.' }
        $images = @('mingw64/bin/git.exe')
        if ($Package -eq 'PortableGit') {
            $images += @(
                'mingw64/libexec/git-core/git.exe',
                'mingw64/libexec/git-core/libpcre2-8-0.dll',
                'mingw64/libexec/git-core/libintl-8.dll',
                'mingw64/libexec/git-core/libiconv-2.dll',
                'mingw64/libexec/git-core/libssp-0.dll',
                'mingw64/libexec/git-core/zlib1.dll'
            )
        }
        $previous = [Environment]::GetEnvironmentVariable('TALOS_I324_PE_FIXTURE','Process')
        try {
            foreach ($relative in $images) {
                $image = Join-Path $install $relative
                if (-not [IO.File]::Exists($image)) { throw "Missing pinned fixture: $relative" }
                $hash = (Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash.ToLowerInvariant()
                [Environment]::SetEnvironmentVariable('TALOS_I324_PE_FIXTURE',$image,'Process')
                $candidate = @(& $harness --exact pe_import_frontier_fixture_from_file --ignored --nocapture)
                if ($LASTEXITCODE -ne 0) { throw "PE parser fixture failed: $relative" }
                $oracle = @(& $dumpbin /NOLOGO /IMPORTS $image)
                if ($LASTEXITCODE -ne 0) { throw "Dumpbin fixture failed: $relative" }
                # Compare the union of declared ordinary and delay imports,
                # not resolved paths, dynamic loading, or mapped identity.
                $actual = @($candidate | ForEach-Object {
                    if ($_ -cmatch '^I324_PE_DECLARED kind=(ordinary|delayed) name=([a-z0-9_.-]+\.dll)$') {
                        $Matches[2]
                    }
                } | Sort-Object -Unique)
                $expected = @($oracle | ForEach-Object {
                    if ($_ -match '^\s+([a-z0-9_.-]+\.dll)\s*$') { $Matches[1].ToLowerInvariant() }
                } | Sort-Object -Unique)
                if ($expected.Count -eq 0 -or ($actual -join ',') -cne ($expected -join ',')) {
                    throw "PE import-name differential failed: $relative expected=$($expected -join ',') actual=$($actual -join ',')"
                }
                Write-Output "I324_PE_IMPORT_DIFFERENTIAL package=$Package image=$relative sha256=$hash count=$($actual.Count) names=$($actual -join ',') result=pass static_only=true"
            }
        } finally {
            [Environment]::SetEnvironmentVariable('TALOS_I324_PE_FIXTURE',$previous,'Process')
        }
        if ($Package -eq 'PortableGit') {
            # The graph fixture uses exactly the already compared rebound
            # writer and five sibling package images, not host resolution.
            $previousGraphRoot = [Environment]::GetEnvironmentVariable('TALOS_I324_PE_GRAPH_ROOT','Process')
            try {
                [Environment]::SetEnvironmentVariable('TALOS_I324_PE_GRAPH_ROOT',(Join-Path $install 'mingw64/libexec/git-core'),'Process')
                & $harness --exact pe_graph_pinned_portablegit_rebound --ignored --nocapture
                if ($LASTEXITCODE -ne 0) { throw 'Pinned supplied-image graph failed.' }
            } finally {
                [Environment]::SetEnvironmentVariable('TALOS_I324_PE_GRAPH_ROOT',$previousGraphRoot,'Process')
            }
        }
        return
    }
    $fixture = Join-Path $root 'fixture'
    $isolatedHome = Join-Path $root 'home'
    $xdg = Join-Path $root 'xdg'
    $programData = Join-Path $root 'programdata'
    foreach ($dir in @($fixture,$isolatedHome,$xdg,$programData,(Join-Path $xdg 'git'),(Join-Path $isolatedHome '.config/git'))) {
        [IO.Directory]::CreateDirectory($dir) | Out-Null
    }
    $utf8 = [Text.UTF8Encoding]::new($false)
    function Write-Fixture([string]$Path,[string]$Text) {
        [IO.File]::WriteAllText($Path,$Text,$utf8)
    }
    function Invoke-Oracle {
        param([string]$Executable,[string[]]$Arguments,[hashtable]$Overrides=@{},
              [int]$ExpectedExitCode=0,[string]$ExpectedErrorFragment='')
        if ($ExpectedExitCode -ne 0 -and [string]::IsNullOrEmpty($ExpectedErrorFragment)) {
            throw 'A negative oracle requires an explicit diagnostic.'
        }
        $start = [Diagnostics.ProcessStartInfo]::new()
        $start.FileName = $Executable
        $start.WorkingDirectory = $fixture
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        $start.RedirectStandardOutput = $true
        $start.RedirectStandardError = $true
        foreach ($arg in $Arguments) { [void]$start.ArgumentList.Add($arg) }
        foreach ($key in @($start.Environment.Keys)) {
            if ($key -like 'GIT_*') { [void]$start.Environment.Remove($key) }
        }
        $start.Environment['HOME'] = $isolatedHome
        $start.Environment['USERPROFILE'] = $isolatedHome
        $start.Environment['XDG_CONFIG_HOME'] = $xdg
        $start.Environment['PROGRAMDATA'] = $programData
        $start.Environment['ALLUSERSPROFILE'] = $programData
        $start.Environment['GIT_TERMINAL_PROMPT'] = '0'
        foreach ($key in $Overrides.Keys) { $start.Environment[$key] = [string]$Overrides[$key] }
        $proc = [Diagnostics.Process]::new()
        $proc.StartInfo = $start
        try {
            if (-not $proc.Start()) { throw 'Could not start pinned Git fixture.' }
            $stdout = $proc.StandardOutput.ReadToEndAsync()
            $stderr = $proc.StandardError.ReadToEndAsync()
            if (-not $proc.WaitForExit(15000)) {
                try { $proc.Kill($true); $proc.WaitForExit() } catch {}
                throw 'Pinned Git fixture timed out.'
            }
            $out = $stdout.GetAwaiter().GetResult()
            $errText = $stderr.GetAwaiter().GetResult()
            if ($proc.ExitCode -ne $ExpectedExitCode) { throw "Pinned Git query failed exit=$($proc.ExitCode) expected=$ExpectedExitCode; output withheld." }
            if ($ExpectedExitCode -ne 0 -and $errText.IndexOf($ExpectedErrorFragment,[StringComparison]::Ordinal) -lt 0) {
                throw 'Pinned Git negative diagnostic mismatch; output withheld.'
            }
            return $out
        } finally { $proc.Dispose() }
    }
    function Assert-Equal([string]$Actual,[string]$Expected,[string]$Case) {
        if ($Actual -cne $Expected) { throw "I324 profile mismatch case=$Case; output withheld." }
    }
    if ($GlobalMatrix) {
        # Source semantics only. Never call this the selected/rebound writer.
        $exe = Join-Path $install 'mingw64/bin/git.exe'
        if (-not [IO.File]::Exists($exe)) { throw 'Pinned matrix native image missing.' }
        $imageHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
        $appData = Join-Path $root 'app data'
        $localData = Join-Path $root 'local data'
        $template = Join-Path $root 'empty-template'
        foreach ($dir in @($appData,$localData,$template,(Join-Path $appData 'Git'))) {
            [IO.Directory]::CreateDirectory($dir) | Out-Null
        }
        $envBase = @{
            APPDATA=$appData; LOCALAPPDATA=$localData;
            GIT_CONFIG_NOSYSTEM='1'; GIT_ATTR_NOSYSTEM='1'; GIT_TEMPLATE_DIR=$template
        }
        Assert-Equal ((Invoke-Oracle $exe @('--version') $envBase).Trim()) ("git version " + $release.Substring(1)) 'matrix-version'
        [void](Invoke-Oracle $exe @('init','-q') $envBase)
        $homeCfg = Join-Path $isolatedHome '.gitconfig'
        $homeXdgCfg = Join-Path $isolatedHome '.config/git/config'
        $homeAttr = Join-Path $isolatedHome '.config/git/attributes'
        $xdgCfg = Join-Path $xdg 'git/config'
        $xdgAttr = Join-Path $xdg 'git/attributes'
        $appCfg = Join-Path $appData 'Git/config'
        $appAttr = Join-Path $appData 'Git/attributes'
        function Set-MatrixFile([string]$Path,[string]$State,[string]$Text) {
            if ([IO.File]::Exists($Path)) { Remove-Item -LiteralPath $Path -Force }
            if ($State -ceq 'empty') { Write-Fixture $Path '' }
            elseif ($State -ceq 'value') { Write-Fixture $Path $Text }
            elseif ($State -cne 'missing') { throw 'Unknown matrix state.' }
        }
        function Assert-MatrixPaths([string]$Actual,[string[]]$Expected,[string]$Case) {
            $lines = @($Actual.TrimEnd([char]13,[char]10) -split '\r?\n')
            if ($lines.Count -ne $Expected.Count) { throw "Matrix path count mismatch case=$Case" }
            for ($i = 0; $i -lt $Expected.Count; $i++) {
                # Compare slash spelling only; do not resolve relative paths
                # or canonicalize a reported path into a successful match.
                if (-not $lines[$i].Replace('\','/').Equals($Expected[$i].Replace('\','/'),[StringComparison]::OrdinalIgnoreCase)) {
                    throw "Matrix path mismatch case=$Case index=$i; output withheld."
                }
            }
        }
        Write-Fixture $homeCfg "[i324]`n    profile = home"
        Write-Fixture $homeXdgCfg "[i324]`n    profile = fallback"
        Write-Fixture $homeAttr 'i324-fixture.txt i324=fallback'
        # Each row compares actual old/new source consumption, and the newer
        # var output separately. Empty APPDATA files select a source even
        # though they contain no records. Config and attributes may differ.
        $rows = @(
            @{Name='explicit-xdg'; Xdg='value'; Config='value'; Attr='value'; Fallback=$false},
            @{Name='explicit-xdg-empty'; Xdg='empty'; Config='value'; Attr='value'; Fallback=$false},
            @{Name='explicit-xdg-missing'; Xdg='missing'; Config='value'; Attr='value'; Fallback=$false},
            @{Name='fallback-app-absent'; Xdg='value'; Config='missing'; Attr='missing'; Fallback=$true},
            @{Name='fallback-app-empty'; Xdg='value'; Config='empty'; Attr='empty'; Fallback=$true},
            @{Name='fallback-app-values'; Xdg='value'; Config='value'; Attr='value'; Fallback=$true},
            @{Name='fallback-app-config-only'; Xdg='value'; Config='value'; Attr='missing'; Fallback=$true},
            @{Name='fallback-app-attr-only'; Xdg='value'; Config='missing'; Attr='value'; Fallback=$true},
            @{Name='fallback-app-empty-config-only'; Xdg='value'; Config='empty'; Attr='missing'; Fallback=$true},
            @{Name='fallback-app-empty-attr-only'; Xdg='value'; Config='missing'; Attr='empty'; Fallback=$true}
        )
        foreach ($row in $rows) {
            Set-MatrixFile $xdgCfg $row.Xdg "[i324]`n    profile = xdg"
            Set-MatrixFile $xdgAttr $row.Xdg 'i324-fixture.txt i324=xdg'
            Set-MatrixFile $appCfg $row.Config "[i324]`n    profile = app"
            Set-MatrixFile $appAttr $row.Attr 'i324-fixture.txt i324=app'
            $envCase = $envBase.Clone()
            if ($row.Fallback) { $envCase['XDG_CONFIG_HOME'] = '' }
            $configPath = $xdgCfg
            $attributePath = $xdgAttr
            $configValue = if ($row.Xdg -ceq 'value') { 'xdg,home' } else { 'home' }
            $attributeValue = if ($row.Xdg -ceq 'value') { 'xdg' } else { 'unspecified' }
            if ($row.Fallback) {
                $configPath = $homeXdgCfg
                $attributePath = $homeAttr
                $configValue = 'fallback,home'
                $attributeValue = 'fallback'
                if ($ReferenceVersion -and $row.Config -cne 'missing') {
                    $configPath = $appCfg
                    $configValue = if ($row.Config -ceq 'value') { 'app,home' } else { 'home' }
                }
                if ($ReferenceVersion -and $row.Attr -cne 'missing') {
                    $attributePath = $appAttr
                    $attributeValue = if ($row.Attr -ceq 'value') { 'app' } else { 'unspecified' }
                }
            }
            $values = (Invoke-Oracle $exe @('config','--get-all','i324.profile') $envCase).Trim() -split '\r?\n'
            Assert-Equal ($values -join ',') $configValue "$($row.Name)-config"
            Assert-Equal ((Invoke-Oracle $exe @('check-attr','i324','--','i324-fixture.txt') $envCase).Trim()) "i324-fixture.txt: i324: $attributeValue" "$($row.Name)-attributes"
            if ($ReferenceVersion) {
                Assert-MatrixPaths (Invoke-Oracle $exe @('var','GIT_CONFIG_GLOBAL') $envCase) @($configPath,$homeCfg) "$($row.Name)-var-config"
                Assert-MatrixPaths (Invoke-Oracle $exe @('var','GIT_ATTR_GLOBAL') $envCase) @($attributePath) "$($row.Name)-var-attr"
            }
            Write-Output "I324_GLOBAL_MATRIX version=$release case=$($row.Name) config=$configValue attributes=$attributeValue var_checked=$([bool]$ReferenceVersion) result=pass"
        }
        # Explicit attributesFile overrides: absolute (spaces), tilde, and
        # repository-relative. Relative path is source-consumption evidence,
        # not permission to accept a relative var result as an absolute path.
        $overrideDir = Join-Path $isolatedHome 'override dir'
        [IO.Directory]::CreateDirectory($overrideDir) | Out-Null
        $absoluteAttr = Join-Path $overrideDir 'absolute attrs'
        $tildeAttr = Join-Path $overrideDir 'tilde attrs'
        $relativeAttr = Join-Path $fixture 'relative attrs'
        $forms = @(
            @{Name='absolute'; Value=$absoluteAttr.Replace('\','/'); Path=$absoluteAttr},
            @{Name='tilde'; Value='~/override dir/tilde attrs'; Path=$tildeAttr},
            @{Name='relative'; Value='relative attrs'; Path=$relativeAttr}
        )
        foreach ($form in $forms) {
            Write-Fixture $form.Path "i324-fixture.txt i324=override-$($form.Name)"
        }
        foreach ($form in $forms) {
            [void](Invoke-Oracle $exe @('config','--local','core.attributesFile',$form.Value) $envBase)
            Assert-Equal ((Invoke-Oracle $exe @('check-attr','i324','--','i324-fixture.txt') $envBase).Trim()) "i324-fixture.txt: i324: override-$($form.Name)" "$($form.Name)-override"
            if ($ReferenceVersion -and $form.Name -cne 'relative') {
                Assert-MatrixPaths (Invoke-Oracle $exe @('var','GIT_ATTR_GLOBAL') $envBase) @($form.Path) "$($form.Name)-var-override"
            }
            Write-Output "I324_GLOBAL_MATRIX version=$release case=override-$($form.Name) attributes=override-$($form.Name) result=pass"
        }
        Write-Output "I324_GLOBAL_MATRIX_COMPLETE version=$release image=mingw64/bin/git.exe archive_sha256=$($receipt.Sha) image_sha256=$imageHash cases=$($rows.Count + $forms.Count) source_only=true"
        # Explicit global override and ordered include closure. Keep ordinary
        # HOME/XDG marker files populated as negative controls. No host writes.
        Write-Fixture $homeCfg "[i324]`n    profile = home-negative"
        Write-Fixture $xdgCfg "[i324]`n    profile = xdg-negative"
        $overrideConfig = Join-Path $root 'explicit global.cfg'
        $nestedDir = Join-Path $root 'nested'
        [IO.Directory]::CreateDirectory($nestedDir) | Out-Null
        $childCfg = Join-Path $nestedDir 'child.cfg'
        $branchCfg = Join-Path $nestedDir 'branch.cfg'
        $gitdirCfg = Join-Path $nestedDir 'dir.cfg'
        $configEnv = $envBase.Clone()
        $configEnv['GIT_CONFIG_GLOBAL'] = $overrideConfig
        [void](Invoke-Oracle $exe @('config','--local','i324.profile','local-sentinel') $configEnv)
        function Assert-ConfigOrigins([string[]]$ExpectedValues,[string[]]$ExpectedPaths,[string]$Case) {
            # A local sentinel makes even absent/empty global overrides a
            # successful query without treating arbitrary exit 1 as absence.
            $result = Invoke-Oracle $exe @('config','--show-origin','--null','--includes','--get-all','i324.profile') $configEnv
            $fields = $result.Split([char]0)
            if ($ExpectedValues.Count -ne $ExpectedPaths.Count -or $fields.Count -ne (2 * $ExpectedValues.Count + 1) -or $fields[-1] -cne '') {
                throw "I324 config origin framing/count mismatch case=$Case; output withheld."
            }
            for ($i = 0; $i -lt $ExpectedValues.Count; $i++) {
                Assert-Equal $fields[2 * $i + 1] $ExpectedValues[$i] "$Case-value-$i"
                $origin = $fields[2 * $i]
                if (-not $origin.StartsWith('file:',[StringComparison]::Ordinal)) { throw "Unexpected origin kind case=$Case" }
                $path = $origin.Substring(5).Replace('\','/')
                $expectedPath = $ExpectedPaths[$i].Replace('\','/')
                # The local origin may use repository-relative .git/config
                # or the exact absolute fixture spelling. No path resolution.
                $localAlias = $expectedPath -ceq '.git/config' -and $path.Equals((Join-Path $fixture '.git/config').Replace('\','/'),[StringComparison]::OrdinalIgnoreCase)
                if (-not $localAlias -and -not $path.Equals($expectedPath,[StringComparison]::OrdinalIgnoreCase)) {
                    throw "I324 config origin path mismatch case=$Case index=$i; output withheld."
                }
            }
            if ($ReferenceVersion) {
                Assert-MatrixPaths (Invoke-Oracle $exe @('var','GIT_CONFIG_GLOBAL') $configEnv) @($overrideConfig) "$Case-var-config"
            }
            Write-Output "I324_CONFIG_INCLUDE_MATRIX version=$release case=$Case values=$($ExpectedValues -join ',') root_only=$([bool]$ReferenceVersion) result=pass"
        }
        Set-MatrixFile $overrideConfig 'missing' ''
        Assert-ConfigOrigins @('local-sentinel') @('.git/config') 'override-missing'
        Set-MatrixFile $overrideConfig 'empty' ''
        Assert-ConfigOrigins @('local-sentinel') @('.git/config') 'override-empty'
        Set-MatrixFile $overrideConfig 'value' "[i324]`n    profile = explicit"
        Assert-ConfigOrigins @('explicit','local-sentinel') @($overrideConfig,'.git/config') 'override-value'
        # Relative include paths resolve against the including config, not
        # the fixture working directory. Independent markers distinguish
        # roots and children; included paths must never appear as var roots.
        $includeText = @'
[i324]
    profile = pre
[include]
    path = nested/child.cfg
[includeIf "onbranch:matrix-match"]
    path = nested/branch.cfg
[includeIf "gitdir/i:**/fixture/.git"]
    path = nested/dir.cfg
[i324]
    profile = post
'@
        Write-Fixture $overrideConfig $includeText
        Write-Fixture $childCfg "[i324]`n    profile = child"
        Write-Fixture $branchCfg "[i324]`n    profile = branch"
        Write-Fixture $gitdirCfg "[i324]`n    profile = directory"
        [void](Invoke-Oracle $exe @('symbolic-ref','HEAD','refs/heads/matrix-match') $configEnv)
        Assert-ConfigOrigins @('pre','child','branch','directory','post','local-sentinel') @($overrideConfig,$childCfg,$branchCfg,$gitdirCfg,$overrideConfig,'.git/config') 'include-both-match'
        [void](Invoke-Oracle $exe @('symbolic-ref','HEAD','refs/heads/matrix-other') $configEnv)
        Assert-ConfigOrigins @('pre','child','directory','post','local-sentinel') @($overrideConfig,$childCfg,$gitdirCfg,$overrideConfig,'.git/config') 'include-branch-mismatch'
        Write-Fixture $overrideConfig ($includeText.Replace('**/fixture/.git','**/never-i324-fixture/.git'))
        Assert-ConfigOrigins @('pre','child','post','local-sentinel') @($overrideConfig,$childCfg,$overrideConfig,'.git/config') 'include-both-mismatch'
        Set-MatrixFile $childCfg 'empty' ''
        Assert-ConfigOrigins @('pre','post','local-sentinel') @($overrideConfig,$overrideConfig,'.git/config') 'include-empty'
        Set-MatrixFile $childCfg 'missing' ''
        Assert-ConfigOrigins @('pre','post','local-sentinel') @($overrideConfig,$overrideConfig,'.git/config') 'include-missing'
        Write-Output "I324_CONFIG_INCLUDE_MATRIX_COMPLETE version=$release image=mingw64/bin/git.exe archive_sha256=$($receipt.Sha) image_sha256=$imageHash cases=8 source_only=true"
        # Nested relative paths and hasconfig lookahead; fixture-only, no network.
        $innerDir = Join-Path $nestedDir 'inner'
        [IO.Directory]::CreateDirectory($innerDir) | Out-Null
        $grandCfg = Join-Path $innerDir 'grand.cfg'
        $nestedRootText = @'
[i324]
    profile = pre
[include]
    path = nested/child.cfg
[i324]
    profile = post
'@
        $nestedChildText = @'
[i324]
    profile = child-pre
[include]
    path = inner/grand.cfg
[i324]
    profile = child-post
'@
        Write-Fixture $overrideConfig $nestedRootText
        Write-Fixture $childCfg $nestedChildText
        Write-Fixture $grandCfg "[i324]`n    profile = grand"
        Assert-ConfigOrigins @('pre','child-pre','grand','child-post','post','local-sentinel') @($overrideConfig,$childCfg,$grandCfg,$childCfg,$overrideConfig,'.git/config') 'nested-relative'
        Set-MatrixFile $grandCfg 'empty' ''
        Assert-ConfigOrigins @('pre','child-pre','child-post','post','local-sentinel') @($overrideConfig,$childCfg,$childCfg,$overrideConfig,'.git/config') 'nested-empty'
        Set-MatrixFile $grandCfg 'missing' ''
        Assert-ConfigOrigins @('pre','child-pre','child-post','post','local-sentinel') @($overrideConfig,$childCfg,$childCfg,$overrideConfig,'.git/config') 'nested-missing'
        $hasconfigText = @'
[i324]
    profile = pre
[includeIf "hasconfig:remote.*.url:https://example.invalid/match/**"]
    path = nested/child.cfg
[i324]
    profile = post
'@
        Write-Fixture $overrideConfig $hasconfigText
        Write-Fixture $childCfg "[i324]`n    profile = conditional"
        [void](Invoke-Oracle $exe @('config','--local','remote.origin.url','https://example.invalid/match/project') $configEnv)
        Assert-ConfigOrigins @('pre','conditional','post','local-sentinel') @($overrideConfig,$childCfg,$overrideConfig,'.git/config') 'hasconfig-match'
        [void](Invoke-Oracle $exe @('config','--local','remote.origin.url','https://example.invalid/other/project') $configEnv)
        Assert-ConfigOrigins @('pre','post','local-sentinel') @($overrideConfig,$overrideConfig,'.git/config') 'hasconfig-mismatch'
        [void](Invoke-Oracle $exe @('config','--local','--unset','remote.origin.url') $configEnv)
        Assert-ConfigOrigins @('pre','post','local-sentinel') @($overrideConfig,$overrideConfig,'.git/config') 'hasconfig-no-url'
        [void](Invoke-Oracle $exe @('config','--local','remote.origin.url','https://example.invalid/match/project') $configEnv)
        $negativeEnv = $configEnv.Clone()
        $negativeEnv['LC_ALL'] = 'C'
        $negativeEnv['LANG'] = 'C'
        $forbiddenText = @'
[remote "bad"]
    url = https://example.invalid/forbidden
'@
        $expectedDiagnostic = 'remote URLs cannot be configured in file directly or indirectly included by includeIf.hasconfig:remote.*.url'
        $negativeArgs = @('config','--show-origin','--null','--includes','--get-all','i324.profile')
        Write-Fixture $childCfg ("[i324]`n    profile = conditional`n" + $forbiddenText)
        [void](Invoke-Oracle $exe $negativeArgs $negativeEnv -ExpectedExitCode 128 -ExpectedErrorFragment $expectedDiagnostic)
        Write-Output "I324_CONFIG_INCLUDE_MATRIX version=$release case=hasconfig-forbidden-direct expected_exit=128 result=pass"
        Write-Fixture $childCfg $nestedChildText
        Write-Fixture $grandCfg ("[i324]`n    profile = grand`n" + $forbiddenText)
        [void](Invoke-Oracle $exe $negativeArgs $negativeEnv -ExpectedExitCode 128 -ExpectedErrorFragment $expectedDiagnostic)
        Write-Output "I324_CONFIG_INCLUDE_MATRIX version=$release case=hasconfig-forbidden-nested expected_exit=128 result=pass"
        # Restore the local sentinel-only configuration before system cases.
        Set-MatrixFile $overrideConfig 'missing' ''
        [void](Invoke-Oracle $exe @('config','--local','--unset','remote.origin.url') $configEnv)
        Write-Output "I324_NESTED_INCLUDE_MATRIX_COMPLETE version=$release image=mingw64/bin/git.exe archive_sha256=$($receipt.Sha) image_sha256=$imageHash cases=8 source_only=true"
        # System-root differential, still source-only native bin evidence.
        # All writes stay in the extracted package or generated fixture.
        # No harness file I/O targets the real Windows common-data folder.
        $knownData = [Environment]::GetFolderPath([Environment+SpecialFolder]::CommonApplicationData,[Environment+SpecialFolderOption]::DoNotVerify)
        if ([string]::IsNullOrWhiteSpace($knownData) -or -not [IO.Path]::IsPathFullyQualified($knownData)) {
            throw 'CommonApplicationData location unavailable; no system classification.'
        }
        if ([IO.Path]::GetFullPath($knownData).TrimEnd('\','/').Equals([IO.Path]::GetFullPath($programData).TrimEnd('\','/'),[StringComparison]::OrdinalIgnoreCase)) {
            throw 'Fixture ProgramData must differ from OS common-data folder.'
        }
        $programDataGit = Join-Path $programData 'Git'
        $programDataCfg = Join-Path $programDataGit 'config'
        [IO.Directory]::CreateDirectory($programDataGit) | Out-Null
        Write-Fixture $programDataCfg "[i324]`n    profile = programdata-marker"
        $packageEtc = Join-Path $install 'etc'
        $legacyEtc = Join-Path $install 'mingw64/etc'
        foreach ($dir in @($packageEtc,$legacyEtc)) { [IO.Directory]::CreateDirectory($dir) | Out-Null }
        $systemCfg = Join-Path $packageEtc 'gitconfig'
        $systemAttr = Join-Path $packageEtc 'gitattributes'
        $legacyCfg = Join-Path $legacyEtc 'gitconfig'
        $legacyAttr = Join-Path $legacyEtc 'gitattributes'
        Write-Fixture $legacyCfg "[i324]`n    profile = legacy-negative"
        Write-Fixture $legacyAttr 'i324-fixture.txt i324=legacy-negative'
        $explicitSystem = Join-Path $root 'explicit system.cfg'
        $systemEnv = $envBase.Clone()
        $systemEnv['GIT_CONFIG_NOSYSTEM'] = '0'
        $systemEnv['GIT_ATTR_NOSYSTEM'] = '0'
        # Keep the earlier HOME/XDG config negatives, but suppress them
        # via the already tested explicit missing global fixture.
        Set-MatrixFile $overrideConfig 'missing' ''
        $systemEnv['GIT_CONFIG_GLOBAL'] = $overrideConfig
        [void](Invoke-Oracle $exe @('config','--local','--unset','core.attributesFile') $envBase)
        Set-MatrixFile $xdgAttr 'missing' ''
        function Assert-SystemCase([hashtable]$EnvironmentCase,[string[]]$ExpectedValues,[string[]]$ExpectedPaths,[string]$ExpectedAttribute,[string]$ExpectedSystemRoot,[bool]$ConfigEnabled,[bool]$AttrEnabled,[string]$Case) {
            $result = Invoke-Oracle $exe @('config','--show-origin','--null','--includes','--get-all','i324.profile') $EnvironmentCase
            $fields = $result.Split([char]0)
            if ($ExpectedValues.Count -ne $ExpectedPaths.Count -or $fields.Count -ne (2 * $ExpectedValues.Count + 1) -or $fields[-1] -cne '') {
                throw "I324 system origin framing/count mismatch case=$Case; output withheld."
            }
            for ($i = 0; $i -lt $ExpectedValues.Count; $i++) {
                Assert-Equal $fields[2 * $i + 1] $ExpectedValues[$i] "$Case-value-$i"
                $origin = $fields[2 * $i]
                if (-not $origin.StartsWith('file:',[StringComparison]::Ordinal)) { throw "Unexpected system origin kind case=$Case" }
                $path = $origin.Substring(5).Replace('\','/')
                $expectedPath = $ExpectedPaths[$i].Replace('\','/')
                $localAlias = $expectedPath -ceq '.git/config' -and $path.Equals((Join-Path $fixture '.git/config').Replace('\','/'),[StringComparison]::OrdinalIgnoreCase)
                if (-not $localAlias -and -not $path.Equals($expectedPath,[StringComparison]::OrdinalIgnoreCase)) {
                    throw "I324 system origin mismatch case=$Case index=$i; output withheld."
                }
            }
            # Detect unexpected nonempty configuration origins even if they
            # contain no i324.profile marker. Empty/absent roots stay unproved.
            $all = Invoke-Oracle $exe @('config','--show-origin','--null','--list','--includes') $EnvironmentCase
            $allFields = $all.Split([char]0)
            if ($allFields.Count % 2 -ne 1 -or $allFields[-1] -cne '') { throw "Unexpected full origin framing case=$Case" }
            $allowed = @($ExpectedPaths | ForEach-Object { $_.Replace('\','/') }) + @((Join-Path $fixture '.git/config').Replace('\','/'))
            for ($i = 0; $i -lt $allFields.Count - 1; $i += 2) {
                $origin = $allFields[$i]
                if (-not $origin.StartsWith('file:',[StringComparison]::Ordinal) -or $origin.Substring(5).Replace('\','/') -notin $allowed) {
                    throw "Unexpected full config origin case=$Case; output withheld."
                }
            }
            Assert-Equal ((Invoke-Oracle $exe @('check-attr','i324','--','i324-fixture.txt') $EnvironmentCase).Trim()) "i324-fixture.txt: i324: $ExpectedAttribute" "$Case-attribute"
            if ($ReferenceVersion -and $ConfigEnabled) {
                Assert-MatrixPaths (Invoke-Oracle $exe @('var','GIT_CONFIG_SYSTEM') $EnvironmentCase) @($ExpectedSystemRoot) "$Case-var-system"
            }
            if ($ReferenceVersion -and $AttrEnabled) {
                Assert-MatrixPaths (Invoke-Oracle $exe @('var','GIT_ATTR_SYSTEM') $EnvironmentCase) @($systemAttr) "$Case-var-attr"
            }
            Write-Output "I324_SYSTEM_MATRIX version=$release case=$Case config=$($ExpectedValues -join ',') attributes=$ExpectedAttribute result=pass"
        }
        Write-Fixture $systemCfg "[i324]`n    profile = system-root"
        Write-Fixture $systemAttr 'i324-fixture.txt i324=system-root'
        Assert-SystemCase $systemEnv @('system-root','local-sentinel') @($systemCfg,'.git/config') 'system-root' $systemCfg $true $true 'default-root'
        $noSystem = $systemEnv.Clone()
        $noSystem['GIT_CONFIG_NOSYSTEM'] = '1'
        Assert-SystemCase $noSystem @('local-sentinel') @('.git/config') 'system-root' $systemCfg $false $true 'config-disabled'
        $noAttr = $systemEnv.Clone()
        $noAttr['GIT_ATTR_NOSYSTEM'] = '1'
        Assert-SystemCase $noAttr @('system-root','local-sentinel') @($systemCfg,'.git/config') 'unspecified' $systemCfg $true $false 'attributes-disabled'
        Set-MatrixFile $systemCfg 'empty' ''
        Set-MatrixFile $systemAttr 'empty' ''
        Assert-SystemCase $systemEnv @('local-sentinel') @('.git/config') 'unspecified' $systemCfg $true $true 'default-empty'
        Set-MatrixFile $systemCfg 'missing' ''
        Set-MatrixFile $systemAttr 'missing' ''
        Assert-SystemCase $systemEnv @('local-sentinel') @('.git/config') 'unspecified' $systemCfg $true $true 'default-missing'
        Write-Fixture $systemCfg "[i324]`n    profile = system-root"
        Write-Fixture $systemAttr 'i324-fixture.txt i324=system-root'
        $explicitEnv = $systemEnv.Clone()
        $explicitEnv['GIT_CONFIG_SYSTEM'] = $explicitSystem
        Write-Fixture $explicitSystem "[i324]`n    profile = explicit-system"
        Assert-SystemCase $explicitEnv @('explicit-system','local-sentinel') @($explicitSystem,'.git/config') 'system-root' $explicitSystem $true $true 'explicit-system'
        Set-MatrixFile $explicitSystem 'empty' ''
        Assert-SystemCase $explicitEnv @('local-sentinel') @('.git/config') 'system-root' $explicitSystem $true $true 'explicit-empty'
        Set-MatrixFile $explicitSystem 'missing' ''
        Assert-SystemCase $explicitEnv @('local-sentinel') @('.git/config') 'system-root' $explicitSystem $true $true 'explicit-missing'
        # Positive control: the otherwise ignored synthetic ProgramData file
        # can be consumed through an explicit include. No host file is read
        # by our harness; this is not a proof of child I/O containment.
        $pdPath = $programDataCfg.Replace('\','/')
        Write-Fixture $systemCfg "[i324]`n    profile = system-root`n[include]`n    path = $pdPath"
        Assert-SystemCase $systemEnv @('system-root','programdata-marker','local-sentinel') @($systemCfg,$programDataCfg,'.git/config') 'system-root' $systemCfg $true $true 'explicit-programdata-include'
        Write-Output "I324_SYSTEM_MATRIX_COMPLETE version=$release image=mingw64/bin/git.exe archive_sha256=$($receipt.Sha) image_sha256=$imageHash cases=9 source_only=true known_folder_distinct_from_fixture=true host_known_folder_untested=true"
        return
    }
    # Observe the actual rebound sender in the same spelling used by
    # prepared_add::request_sender_program. This is a fixture observation,
    # not a complete loader manifest or a production attestation.
    function Observe-SelectedModules([string]$Executable) {
        $start = [Diagnostics.ProcessStartInfo]::new()
        $start.FileName = $Executable
        $start.WorkingDirectory = $fixture
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        $start.RedirectStandardInput = $true
        $start.RedirectStandardOutput = $true
        $start.RedirectStandardError = $true
        foreach ($arg in @('cat-file','--batch-check')) { [void]$start.ArgumentList.Add($arg) }
        foreach ($key in @($start.Environment.Keys)) {
            if ($key -like 'GIT_*') { [void]$start.Environment.Remove($key) }
        }
        $start.Environment['HOME'] = $isolatedHome
        $start.Environment['USERPROFILE'] = $isolatedHome
        $start.Environment['XDG_CONFIG_HOME'] = $xdg
        $start.Environment['PROGRAMDATA'] = $programData
        $start.Environment['ALLUSERSPROFILE'] = $programData
        $start.Environment['GIT_CONFIG_NOSYSTEM'] = '1'
        $start.Environment['GIT_CONFIG_GLOBAL'] = Join-Path $root 'missing-global'
        $start.Environment['GIT_TERMINAL_PROMPT'] = '0'
        $proc = [Diagnostics.Process]::new()
        $proc.StartInfo = $start
        $started = $false
        try {
            if (-not $proc.Start()) { throw 'Could not start selected writer fixture.' }
            $started = $true
            $stderr = $proc.StandardError.ReadToEndAsync()
            # A completed read-only request is a handshake; the process then
            # stays alive on stdin. No arbitrary sleep or repository mutation.
            $missing = '0' * 40
            $proc.StandardInput.WriteLine($missing)
            $proc.StandardInput.Flush()
            $line = $proc.StandardOutput.ReadLineAsync()
            if (-not $line.Wait(5000)) { throw 'Selected writer handshake timed out.' }
            Assert-Equal $line.Result "$missing missing" 'selected-writer-handshake'
            $proc.Refresh()
            if ($proc.HasExited -or -not [IO.Path]::GetFullPath($proc.MainModule.FileName).Equals(
                [IO.Path]::GetFullPath($Executable), [StringComparison]::OrdinalIgnoreCase)) {
                throw 'Selected writer process image mismatch.'
            }
            $packagePrefix = [IO.Path]::GetFullPath($install).TrimEnd('\','/') + '\'
            $osPrefix = [IO.Path]::GetFullPath($env:SystemRoot).TrimEnd('\','/') + '\'
            $packageCount = 0
            $osCount = 0
            $otherCount = 0
            foreach ($module in @($proc.Modules)) {
                $name = [IO.Path]::GetFullPath($module.FileName)
                if ($name.StartsWith($packagePrefix, [StringComparison]::OrdinalIgnoreCase)) {
                    $relative = $name.Substring($packagePrefix.Length).Replace('\','/')
                    $hash = (Get-FileHash -LiteralPath $name -Algorithm SHA256).Hash.ToLowerInvariant()
                    Write-Output "I324_SELECTED_MODULE package=$Package image=$relative sha256=$hash"
                    $packageCount++
                } elseif ($name.StartsWith($osPrefix, [StringComparison]::OrdinalIgnoreCase)) {
                    $osCount++
                } else {
                    # Do not disclose arbitrary runner paths. An outside
                    # module is explicitly NOT proven by this receipt.
                    $otherCount++
                }
            }
            if ($packageCount -lt 1) { throw 'Selected writer module inventory empty.' }
            $proc.StandardInput.Close()
            if (-not $proc.WaitForExit(5000)) { throw 'Selected writer did not stop.' }
            [void]$stderr.GetAwaiter().GetResult()
            if ($proc.ExitCode -ne 0) { throw 'Selected writer handshake process failed.' }
            Write-Output "I324_SELECTED_MODULES package=$Package package_count=$packageCount os_count=$osCount other_count=$otherCount snapshot_only=true"
        } finally {
            if ($started -and -not $proc.HasExited) { $proc.Kill($true); $proc.WaitForExit() }
            $proc.Dispose()
        }
    }

    # The older distribution may omit the internal executable entirely.
    # Absence is a classified negative fixture result, NOT a usable profile.
    # Never copy the bin image into libexec or silently substitute it.
    if ($SelectedWriterOnly) {
        $native = Join-Path $install 'mingw64/bin/git.exe'
        if (-not [IO.File]::Exists($native)) { throw 'Required native bin image missing.' }
        $reported = (Invoke-Oracle $native @('--exec-path') @{GIT_CONFIG_NOSYSTEM='1'; GIT_CONFIG_GLOBAL=(Join-Path $root 'missing-global')}).Trim()
        $expected = Join-Path $install 'mingw64/libexec/git-core'
        if (-not [IO.Path]::GetFullPath($reported).Equals([IO.Path]::GetFullPath($expected), [StringComparison]::OrdinalIgnoreCase)) {
            throw 'Unexpected native bin exec-path; no classification.'
        }
        if (-not [IO.File]::Exists((Join-Path $expected 'git.exe'))) {
            Write-Output "I324_SELECTED_IMAGE package=$Package image=mingw64/libexec/git-core/git.exe result=absent"
            Write-Output "I324_SELECTED_PROFILE package=$Package result=unsupported reason=missing-rebound-image"
            # Run only source-completeness observations on the explicitly
            # labeled native bin; do not claim it is the rebound writer.
            $sourceOnly = $true
        } else { $sourceOnly = $false }
    } else { $sourceOnly = $false }

    $roots = @('etc','mingw64/etc')
    $images = if ($sourceOnly) { @('mingw64/bin/git.exe') } elseif ($SelectedWriterOnly) { @('mingw64/libexec/git-core/git.exe') } else { @('cmd/git.exe','mingw64/bin/git.exe') }
    $receiptImages = if ($SelectedWriterOnly -and -not $sourceOnly) { @($images) + @('mingw64/bin/git.exe') } elseif ($sourceOnly) { @($images) } else { $images + @('usr/bin/sh.exe') }
    foreach ($relative in $receiptImages) {
        $exe = Join-Path $install $relative
        if ([IO.File]::Exists($exe)) {
            $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
            Write-Output "I324_PACKAGE_IMAGE package=$Package image=$relative sha256=$hash"
        } elseif ($relative -ceq 'usr/bin/sh.exe') {
            Write-Output "I324_PACKAGE_IMAGE package=$Package image=$relative absent=true"
        } else { throw "Required package image missing: $relative" }
    }
    foreach ($image in $images) {
        $exe = Join-Path $install $image
        $isolatedGlobal = @{GIT_CONFIG_GLOBAL=(Join-Path $root 'missing-global')}
        $version = Invoke-Oracle $exe @('--version') @{GIT_CONFIG_NOSYSTEM='1'; GIT_CONFIG_GLOBAL=(Join-Path $root 'missing-global')}
        Assert-Equal ($version.Trim()) 'git version 2.36.1.windows.1' 'version'
        $execPath = (Invoke-Oracle $exe @('--exec-path') @{GIT_CONFIG_NOSYSTEM='1'; GIT_CONFIG_GLOBAL=(Join-Path $root 'missing-global')}).Trim()
        $expectedExec = Join-Path $install 'mingw64/libexec/git-core'
        if (-not [IO.Path]::GetFullPath($execPath).Equals([IO.Path]::GetFullPath($expectedExec),[StringComparison]::OrdinalIgnoreCase)) {
            throw 'Unexpected selected writer exec-path; no profile inferred.'
        }
        # Compare both possible roots ONLY within this disposable release.
        foreach ($candidate in $roots) {
            $dir = Join-Path $install $candidate
            [IO.Directory]::CreateDirectory($dir) | Out-Null
            $marker = if ($candidate -eq 'etc') { 'root' } else { 'mingw' }
            Write-Fixture (Join-Path $dir 'gitconfig') ("[i324]" + [Environment]::NewLine + "    profile = $marker" + [Environment]::NewLine)
            Write-Fixture (Join-Path $dir 'gitattributes') ("i324-fixture.txt filter=$marker" + [Environment]::NewLine)
        }
        [void](Invoke-Oracle $exe @('init','-q') $isolatedGlobal)
        if ($SelectedWriterOnly -and -not $sourceOnly) {
            $selectedHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
            $binHash = (Get-FileHash -LiteralPath (Join-Path $install 'mingw64/bin/git.exe') -Algorithm SHA256).Hash
            Write-Output "I324_SELECTED_IMAGE package=$Package same_as_bin=$($selectedHash -ceq $binHash)"
            Observe-SelectedModules $exe
        }
        $config = (Invoke-Oracle $exe @('config','--system','--get','i324.profile') $isolatedGlobal).Trim()
        $attr = (Invoke-Oracle $exe @('check-attr','filter','--','i324-fixture.txt') $isolatedGlobal).Trim()
        if ($config -cnotin @('root','mingw')) { throw 'Unknown compiled config root.' }
        if ($attr -ceq 'i324-fixture.txt: filter: root') { $attrRoot = 'root' }
        elseif ($attr -ceq 'i324-fixture.txt: filter: mingw') { $attrRoot = 'mingw' }
        else { throw 'Unknown compiled attribute root.' }
        $configDir = if ($config -ceq 'root') { 'etc' } else { 'mingw64/etc' }
        $attrDir = if ($attrRoot -ceq 'root') { 'etc' } else { 'mingw64/etc' }
        Write-Output "I324_PACKAGE_ROOTS package=$Package image=$image config=$configDir/gitconfig attributes=$attrDir/gitattributes exec=mingw64/libexec/git-core"
        $cfgPath = Join-Path (Join-Path $install $configDir) 'gitconfig'
        $attrPath = Join-Path (Join-Path $install $attrDir) 'gitattributes'
        foreach ($mode in @('empty','missing')) {
            if ($mode -eq 'empty') {
                Write-Fixture $cfgPath ''
                Write-Fixture $attrPath ''
            } else { Remove-Item -LiteralPath $cfgPath,$attrPath -Force }
            $all = Invoke-Oracle $exe @('config','--show-origin','--null','--list','--includes') $isolatedGlobal
            if ($all.Contains('i324.profile')) { throw "Unexpected config fallback case=$mode" }
            $value = (Invoke-Oracle $exe @('check-attr','filter','--','i324-fixture.txt') $isolatedGlobal).Trim()
            Assert-Equal $value 'i324-fixture.txt: filter: unspecified' "system-attributes-$mode"
            Write-Output "I324_PACKAGE_ABSENCE package=$Package image=$image state=$mode result=pass"
        }
        Write-Fixture (Join-Path $xdg 'git/config') ("[i324]" + [Environment]::NewLine + "    profile = xdg")
        Write-Fixture (Join-Path $isolatedHome '.gitconfig') ("[i324]" + [Environment]::NewLine + "    profile = home")
        Write-Fixture (Join-Path $xdg 'git/attributes') 'i324-fixture.txt filter=xdg'
        Write-Fixture (Join-Path $isolatedHome '.config/git/attributes') 'i324-fixture.txt filter=homefallback'
        $order = (Invoke-Oracle $exe @('config','--get-all','i324.profile') @{GIT_CONFIG_NOSYSTEM='1'}).Trim() -split '\r?\n'
        Assert-Equal ($order -join ',') 'xdg,home' 'global-order'
        Assert-Equal ((Invoke-Oracle $exe @('check-attr','filter','--','i324-fixture.txt') @{GIT_ATTR_NOSYSTEM='1';GIT_CONFIG_NOSYSTEM='1'}).Trim()) 'i324-fixture.txt: filter: xdg' 'global-attributes'
        Assert-Equal ((Invoke-Oracle $exe @('check-attr','filter','--','i324-fixture.txt') @{GIT_ATTR_NOSYSTEM='1';GIT_CONFIG_NOSYSTEM='1';XDG_CONFIG_HOME='' }).Trim()) 'i324-fixture.txt: filter: homefallback' 'home-attributes'
        if ($SelectedWriterOnly) {
            # Test both global config entrypoints independently, including
            # empty and absent files; no host config is modified.
            $homeCfg = Join-Path $isolatedHome '.gitconfig'
            $xdgCfg = Join-Path $xdg 'git/config'
            $fallbackCfg = Join-Path $isolatedHome '.config/git/config'
            foreach ($case in @('xdg-empty','xdg-missing','home-empty','home-missing')) {
                Write-Fixture $homeCfg "[i324]`n    profile = home"
                Write-Fixture $xdgCfg "[i324]`n    profile = xdg"
                $path = if ($case.StartsWith('xdg-')) { $xdgCfg } else { $homeCfg }
                if ($case.EndsWith('-empty')) { Write-Fixture $path '' }
                else { Remove-Item -LiteralPath $path -Force }
                $remaining = if ($case.StartsWith('xdg-')) { 'home' } else { 'xdg' }
                $values = (Invoke-Oracle $exe @('config','--get-all','i324.profile') @{GIT_CONFIG_NOSYSTEM='1'}).Trim()
                Assert-Equal $values $remaining $case
                Write-Output "I324_GLOBAL_CONFIG package=$Package image=$image case=$case result=pass"
            }
            Write-Fixture $homeCfg "[i324]`n    profile = home"
            Write-Fixture $xdgCfg "[i324]`n    profile = xdg"
            Write-Fixture $fallbackCfg "[i324]`n    profile = homefallback"
            $fallback = (Invoke-Oracle $exe @('config','--get-all','i324.profile') @{GIT_CONFIG_NOSYSTEM='1';XDG_CONFIG_HOME='' }).Trim() -split '\r?\n'
            Assert-Equal ($fallback -join ',') 'homefallback,home' 'global-config-home-fallback'
            Remove-Item -LiteralPath $fallbackCfg -Force

            # Probe the environment-selected ProgramData candidate. A negative
            # result does not rule out Windows known-folder or other host roots.
            $pd = Join-Path $programData 'Git'
            [IO.Directory]::CreateDirectory($pd) | Out-Null
            $pdCfg = Join-Path $pd 'config'
            Write-Fixture $pdCfg "[i324]`n    programdata = fixture-marker"
            $all = Invoke-Oracle $exe @('config','--show-origin','--null','--list','--includes')
            $observed = $all.Contains("i324.programdata`nfixture-marker")
            Write-Output "I324_PROGRAMDATA package=$Package image=$image env_candidate_observed=$observed known_folder_not_proven=true"
            Remove-Item -LiteralPath $pdCfg -Force
            $all = Invoke-Oracle $exe @('config','--show-origin','--null','--list','--includes')
            if ($all.Contains("i324.programdata`nfixture-marker")) { throw 'Removed ProgramData marker still observed.' }
        }
        Remove-Item -LiteralPath (Join-Path $isolatedHome '.gitconfig'),(Join-Path $xdg 'git/config'),(Join-Path $xdg 'git/attributes'),(Join-Path $isolatedHome '.config/git/attributes') -Force
        Write-Output "I324_PACKAGE_GLOBALS package=$Package image=$image order=xdg,home attributes=pass"
    }
    if ($sourceOnly) {
        Write-Output "I324_PACKAGE_PROFILE package=$Package archive_sha256=$($receipt.Sha) result=source-observed-only rebound=absent"
    } else {
        Write-Output "I324_PACKAGE_PROFILE package=$Package archive_sha256=$($receipt.Sha) result=observed"
    }
} finally {
    $cleanupRoot = [IO.Path]::GetFullPath($root)
    $tempParent = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\','/')
    if ([IO.Path]::GetDirectoryName($cleanupRoot) -cne $tempParent -or [IO.Path]::GetFileName($cleanupRoot) -notmatch '^talos-i324-profile-[0-9a-f]{32}$') {
        throw 'Refusing cleanup outside generated fixture.'
    }
    if ([IO.Directory]::Exists($cleanupRoot)) { Remove-Item -LiteralPath $cleanupRoot -Recurse -Force }
}
