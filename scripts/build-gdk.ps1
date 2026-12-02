# Build the Windows compatibility layer using locally installed Windows GDK
# headers. Does not run a title, install software, or copy SDK redistributables.
[CmdletBinding()]
param(
    [ValidateSet('All', 'Test', 'Build', 'Check')][string]$Action = 'All',
    [string]$GdkRoot,
    [ValidatePattern('^\d{6}$')][string]$Edition = '261000',
    [string]$TargetDir,
    [string]$TestFilter = ''
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$saved = @{}
Get-ChildItem Env: | ForEach-Object { $saved[$_.Name] = $_.Value }
Push-Location $repo
try {
    $registration = Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\GDK' -ErrorAction SilentlyContinue
    if (!$GdkRoot) {
        if ($registration.InstallPath) { $GdkRoot = $registration.InstallPath }
        elseif ($env:GameDK) { $GdkRoot = $env:GameDK }
        else { $GdkRoot = Join-Path ${env:ProgramFiles(x86)} 'Microsoft GDK' }
    }
    $editionDir = Join-Path $GdkRoot $Edition
    $header = Join-Path $editionDir 'windows\include\grdk.h'
    if (!(Test-Path -LiteralPath $header -PathType Leaf)) { throw "Windows GDK edition $Edition missing at $editionDir" }
    $definition = Select-String -LiteralPath $header -Pattern '^#define\s+_GRDK_EDITION\s+(\d+)\s*$'
    if (!$definition -or $definition.Matches[0].Groups[1].Value -ne $Edition) { throw 'GDK header edition differs from requested edition' }
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (!(Test-Path -LiteralPath $vswhere)) { throw 'Visual Studio Installer/vswhere.exe not found' }
    $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (!$vs) { throw 'MSVC x64 C++ tools not installed' }
    Import-Module (Join-Path $vs 'Common7\Tools\Microsoft.VisualStudio.DevShell.dll')
    Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments '-arch=x64 -host_arch=x64' | Out-Null
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
    $env:VICTORY_GDK_EDITION_DIR = $editionDir
    if (!$TargetDir) { $TargetDir = Join-Path (Split-Path $repo -Parent) 'vn-gdk-2610-target' }
    $env:CARGO_TARGET_DIR = [IO.Path]::GetFullPath($TargetDir)
    Write-Host "GDK edition: $Edition ($editionDir)"
    Write-Host "MSVC: $vs"
    Write-Host "Build output: $env:CARGO_TARGET_DIR"
    # SDK headers are included explicitly by the native adapter. Do not add
    # console include/lib/bin directories globally to a Windows PC build.
    if ($Action -in @('Test', 'All')) {
        $cargoArgs = @('test', '-p', 'victory-hle', '--locked', '--features', 'gdk-validation', '--lib')
        if ($TestFilter) { $cargoArgs += $TestFilter }
        & cargo @cargoArgs
        if ($LASTEXITCODE) { throw "GDK/HLE tests failed ($LASTEXITCODE)" }
    }
    if ($Action -in @('Check', 'All')) {
        if ($Action -eq 'All') {
            & cargo test --locked -p victory-gpu -p victory-shader -p victory-loader --lib
            if ($LASTEXITCODE) { throw "GPU/shader/loader tests failed ($LASTEXITCODE)" }
            & cargo test --locked -p victory --features gdk-validation
            if ($LASTEXITCODE) { throw "CLI tests failed ($LASTEXITCODE)" }
        }
        & cargo check --locked -p victory --features gdk-validation,diagnostics
        if ($LASTEXITCODE) { throw "Diagnostics check failed ($LASTEXITCODE)" }
    }
    if ($Action -in @('Build', 'All')) {
        & cargo build --release -p victory --locked --features gdk-validation
        if ($LASTEXITCODE) { throw "Release build failed ($LASTEXITCODE)" }
    }
} finally {
    Pop-Location
    Get-ChildItem Env: | Where-Object { !$saved.ContainsKey($_.Name) } | ForEach-Object { Remove-Item -LiteralPath "Env:$($_.Name)" }
    foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process') }
}
