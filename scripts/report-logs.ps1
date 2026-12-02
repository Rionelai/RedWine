# Collects RedWine's logs for a bug report into one zip on the Desktop, then opens the
# repository's "new issue" page to drag it into. Run it after closing the game
# (Report-Logs.cmd does). Nothing is uploaded by this script: you attach the zip yourself.
#
# What goes in: the newest play log, the crash list and the newest crash log, and the
# saved F1 settings, and system.txt (Windows, CPU, RAM and GPU models). Your Windows user name
# and PC name are replaced in every file first.
param(
    [switch]$NoBrowser
)
$ErrorActionPreference = 'Stop'
$issues = 'https://github.com/Rionelai/RedWine/issues/new/choose'

$home_ = if ($env:VICTORY_HOME) { $env:VICTORY_HOME } else { Join-Path $env:LOCALAPPDATA 'victory' }
$logs = Join-Path $home_ 'logs'
$data = Join-Path $home_ 'data\7952987A'

$picked = @()
$play = Get-ChildItem $logs -Filter '*.log' -File -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($play) { $picked += $play }
$crashes = Join-Path $data 'crashes.log'
if (Test-Path $crashes) { $picked += Get-Item $crashes }
$crash = Get-ChildItem (Join-Path $data 'temp') -Filter '*.crash.log' -File -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($crash) { $picked += $crash }
$settings = Join-Path $home_ 'victory-settings.txt'
if (Test-Path $settings) { $picked += Get-Item $settings }

if (-not $play) {
    Write-Host "No play log found in $logs. Start the game once with RedWine, close it, then run this again."
    exit 1
}

# Personal names out, as regex patterns: the user folder (also with forward or doubled slashes),
# then the user name and the PC name as whole words only, so a short name ("Jo") is not
# taken out of the middle of other words.
$swaps = [ordered]@{}
foreach ($path in @($env:USERPROFILE, (Split-Path $env:LOCALAPPDATA -Parent | Split-Path -Parent))) {
    if ($path) {
        $swaps[[regex]::Escape($path)] = '%USERPROFILE%'
        $swaps[[regex]::Escape($path.Replace('\', '/'))] = '%USERPROFILE%'
        $swaps[[regex]::Escape($path.Replace('\', '\\'))] = '%USERPROFILE%'
    }
}
$word = { param($name) '(?<![A-Za-z0-9])' + [regex]::Escape($name) + '(?![A-Za-z0-9])' }
if ($env:USERNAME) { $swaps[(& $word $env:USERNAME)] = '<user>' }
if ($env:COMPUTERNAME) { $swaps[(& $word $env:COMPUTERNAME)] = '<pc>' }

$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$work = Join-Path $env:TEMP "redwine-report-$stamp"
New-Item -ItemType Directory -Force $work | Out-Null
try {
    foreach ($file in $picked) {
        $text = [System.IO.File]::ReadAllText($file.FullName)
        foreach ($k in $swaps.Keys) {
            $text = [regex]::Replace($text, $k, $swaps[$k].Replace('$', '$$'), 'IgnoreCase')
        }
        [System.IO.File]::WriteAllText((Join-Path $work $file.Name), $text)
        Write-Host ("  {0}  ({1:N1} MB, {2})" -f $file.Name, ($file.Length / 1MB), $file.LastWriteTime)
    }
    # The PC's specs, for comparing reports: models and sizes only, no serial numbers or names.
    $os = Get-CimInstance Win32_OperatingSystem
    $cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
    $ramGb = (Get-CimInstance Win32_PhysicalMemory | Measure-Object -Property Capacity -Sum).Sum / 1GB
    $spec = @(
        "Windows: $($os.Caption) $($os.Version) (build $($os.BuildNumber))",
        "CPU: $($cpu.Name.Trim()), $($cpu.NumberOfCores) cores, $($cpu.NumberOfLogicalProcessors) threads",
        ("RAM: {0:N0} GB" -f $ramGb)
    )
    foreach ($gpu in Get-CimInstance Win32_VideoController) {
        $spec += "GPU: $($gpu.Name), driver $($gpu.DriverVersion)"
    }
    Set-Content -Path (Join-Path $work 'system.txt') -Value $spec -Encoding utf8
    Write-Host "  system.txt  (Windows, CPU, RAM and GPU models)"
    $desktop = [Environment]::GetFolderPath('Desktop')
    # No Desktop folder Windows can name (rare): the zip goes beside the logs' folder instead.
    if (-not $desktop -or -not (Test-Path $desktop)) { $desktop = $home_ }
    $zip = Join-Path $desktop "RedWine-logs-$stamp.zip"
    Compress-Archive -Path (Join-Path $work '*') -DestinationPath $zip -Force
} finally {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}

$mb = (Get-Item $zip).Length / 1MB
Write-Host ""
Write-Host ("Saved: {0} ({1:N1} MB). Your user name and PC name were taken out." -f $zip, $mb)
if ($mb -gt 25) { Write-Host "It is over GitHub's 25 MB limit for one file: share it through a file host and paste the link instead." }
Write-Host "Attach it to a new issue: $issues"
Write-Host "Also say your GPU, Windows version and what happened."
if (-not $NoBrowser) {
    Start-Process explorer.exe "/select,`"$zip`""
    Start-Process $issues
}
