#Requires -Version 5.1
[CmdletBinding()]
param([switch]$Offline,[switch]$LiteOnly,[switch]$SkipTests)
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath (Join-Path $PSScriptRoot '..')).FullName
Push-Location -LiteralPath $root
try {
    if (Test-Path -LiteralPath 'local\tools\cargo\bin\rustc.exe') { . .\scripts\Enter-Dev.ps1 }
    $target = 'x86_64-pc-windows-msvc'
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
    # Do not embed a developer's local paths in Rust panic locations.
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $env:CARGO_ENCODED_RUSTFLAGS = @('-C','target-feature=+crt-static',"--remap-path-prefix=$root=adc","--remap-path-prefix=$cargoHome=cargo") -join [char]31
    $env:CARGO_BUILD_TARGET = $target
    $env:CARGO_TARGET_DIR = Join-Path $root 'target'
    if ($Offline) { $env:CARGO_NET_OFFLINE='true' }
    foreach ($tool in @('cargo.exe','rc.exe','cl.exe','link.exe','python.exe')) {
        if (!(Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Missing $tool. Use an x64 Developer PowerShell with Windows SDK." }
    }
    if (!$LiteOnly -and !$env:GPUI_FXC_PATH) { $env:GPUI_FXC_PATH = (Get-Command fxc.exe -ErrorAction Stop).Source }
    $tag = 'v'+(Select-String -Path Cargo.toml -Pattern '^version = "([^"]+)"').Matches.Groups[1].Value
    $liteVersion = Select-String -Path crates/lite/Cargo.toml -Pattern '^version = "([^"]+)"'
    $liteTag = if ($liteVersion) { 'v'+$liteVersion.Matches.Groups[1].Value } else { $tag }
    $fullOnly = !$LiteOnly -and $tag -ne $liteTag
    if ($LiteOnly) { $tag = $liteTag }
    $packages = @()
    if (!$fullOnly) { $packages += @('-p','adc-lite') }
    $testPackages = @('-p','adc-lite','-p','adc-core')
    if (!$LiteOnly) { $packages+=@('-p','adc-engine');$testPackages=@('--workspace') }
    if (!$SkipTests) {
        cargo.exe test --release --locked @testPackages
        if ($LASTEXITCODE) {throw 'Tests failed'}
    }
    cargo.exe build --locked --profile worker @packages
    if ($LASTEXITCODE) { throw 'Worker build failed' }
    if (!$LiteOnly) {
        cargo.exe build --locked --release -p adc-gui
        if ($LASTEXITCODE) { throw 'GPUI build failed' }
    }
    $dest=Join-Path $root 'dist'
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    $archives=@()
    foreach ($edition in @('Lite','Full')) {
        if ($LiteOnly -and $edition -eq 'Full') {continue}
        if ($fullOnly -and $edition -eq 'Lite') {continue}
        $dir = Join-Path $dest $edition
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        $items=@('LICENSE','README.md','README_EN.md','THIRD-PARTY.txt')
        $prefix='AutomaticDarkColor'
        if ($edition -eq 'Lite') {
            $prefix+='-Lite'
            Copy-Item -LiteralPath "target\$target\worker\Sync-ThemeWallpaper.exe","scripts\Install.ps1","scripts\Uninstall.ps1" -Destination $dir -Force
            $items+=@('Sync-ThemeWallpaper.exe','Install.ps1','Uninstall.ps1')
        } else {
            Copy-Item -LiteralPath "target\$target\release\AutomaticDarkColor.exe","target\$target\worker\AutomaticDarkColor-Worker.exe" -Destination $dir -Force
            $items+=@('AutomaticDarkColor.exe','AutomaticDarkColor-Worker.exe')
        }
        Copy-Item -LiteralPath LICENSE -Destination $dir -Force
        foreach ($file in 'README.md','README_EN.md') {
            # Strip repository-only links from the offline guides.
            $body = [IO.File]::ReadAllText((Join-Path $root $file))
            $body = $body -replace '(?m)^.*docs/screenshots/.*\r?\n',''
            $body = $body -replace '(?m)^\| [^|\r\n]+ \| [^|\r\n]+ \| [^|\r\n]+ \|\r?\n\| --- \| --- \| --- \|\r?\n',''
            $body = $body -replace '(?m)^\[English\]\(README_EN.md\).*','[English](README_EN.md)'
            $body = $body -replace '(?m)^(\[.+?\]\(README.md\)).*','$1'
            $body = $body -replace '(?m)^.*docs/architecture.md.*\r?\n',''
            $body = $body -replace '(?m)^## [^\r\n]+\r?\n\r?\n.*scripts\\Build.ps1.*\r?\n',''
            $body = $body -replace '\]\(licenses/GPUI-APACHE.txt\)','](THIRD-PARTY.txt)'
            [IO.File]::WriteAllText((Join-Path $dir $file),$body)
        }
        python.exe -X utf8 scripts\Notices.py $edition
        if ($LASTEXITCODE) {throw 'Notice generation failed'}
        $archive=Join-Path $dest "$prefix-$tag-windows-x64.zip"
        $list=$items | ForEach-Object {Join-Path $dir $_}
        Compress-Archive -LiteralPath $list -DestinationPath $archive -Force
        $archives+=$archive
    }
    $archives | ForEach-Object { '{0}  {1}' -f (Get-FileHash -LiteralPath $_).Hash.ToLower(),[IO.Path]::GetFileName($_) } | Set-Content -LiteralPath (Join-Path $dest 'SHA256SUMS.txt') -Encoding ascii
    $verify = @('-X','utf8','scripts\Verify.py')
    if ($LiteOnly) { $verify += '--lite' }
    if ($fullOnly) { $verify += '--full' }
    python.exe @verify
    if ($LASTEXITCODE) {throw 'Release verification failed'}
    Get-Item -LiteralPath $archives | Select-Object Name,Length
} finally { Pop-Location }