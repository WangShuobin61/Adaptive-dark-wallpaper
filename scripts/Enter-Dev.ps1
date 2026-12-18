# Dot-source in PowerShell. Changes affect only the current shell.
if (!(Test-Path (Join-Path $PSScriptRoot '..\local\tools\cargo\bin\rustc.exe'))) { throw 'Use the regular Rust MSVC environment. No local toolchain was found.' }
$tools = Join-Path $PSScriptRoot '..\local\tools'
$tools = (Resolve-Path -LiteralPath $tools).ProviderPath
$env:RUSTUP_HOME="$tools\rustup";$env:CARGO_HOME="$tools\cargo"
$env:PATH="$tools\cargo\bin;$env:PATH"
$env:CARGO_HTTP_MULTIPLEXING='false'
$env:CARGO_NET_RETRY='4'
$vc="$tools\vs\VC\Tools\MSVC\14.44.35207"
$sdk="$tools\sdk\Windows Kits\10"
$ver="10.0.26100.0"
$env:WindowsSdkDir="$sdk\"
$env:WindowsSDKVersion="$ver\"
$env:VCToolsInstallDir="$vc\"
$env:VSCMD_ARG_TGT_ARCH='x64'
$env:VSCMD_ARG_HOST_ARCH='x64'
$env:VCINSTALLDIR="$tools\vs\VC\"
$env:LIB="$vc\lib\x64;$sdk\Lib\$ver\ucrt\x64;$sdk\Lib\$ver\um\x64"
$env:INCLUDE="$vc\include;$sdk\Include\$ver\ucrt;$sdk\Include\$ver\um;$sdk\Include\$ver\shared;$sdk\Include\$ver\winrt"
$env:PATH="$vc\bin\Hostx64\x64;$sdk\bin\$ver\x64;$env:PATH"
$env:CARGO_BUILD_JOBS="6"
$env:CARGO_TERM_COLOR='never'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS='-C target-feature=+crt-static'
$env:CARGO_BUILD_TARGET='x86_64-pc-windows-msvc'
$env:GPUI_FXC_PATH="$sdk\bin\$ver\x64\fxc.exe"

rustc.exe --version
cargo.exe --version
