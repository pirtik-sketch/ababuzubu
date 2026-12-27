# Startup times and memory of a built Ababuzubu.exe, on this machine.
#   pwsh onefile/measure.ps1 -Exe <Ababuzubu.exe> -Out <folder>
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out, [int]$Runs = 5)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
$Exe = (Resolve-Path $Exe).Path
$runtime = "$env:LOCALAPPDATA/Ababuzubu/runtime"
function Now { ([DateTimeOffset]::UtcNow.Ticks - [DateTimeOffset]::UnixEpoch.Ticks) / 10000 }
function Stop-App {
    Get-Process Ababuzubu, quill-webview -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep 2
}
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Save-Screen([string]$Name) {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = [System.Drawing.Bitmap]::new($b.Width, $b.Height)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bmp.Save((Join-Path $Out $Name))
}
function Measure-Start([string]$Label, [string]$Path, [int]$Settle, [switch]$Shot) {
    $trace = Join-Path $Out "$Label.trace"
    Remove-Item $trace -ErrorAction SilentlyContinue
    $env:QUILL_STARTUP_TRACE = $trace
    $start = Now
    Start-Process $Path
    if ($Shot) { Start-Sleep -Milliseconds 150; Save-Screen "$Label-opening.png" }
    $deadline = (Get-Date).AddSeconds(60)
    while ((Get-Date) -lt $deadline) {
        if ((Test-Path $trace) -and (Select-String -Quiet '^first_render ' $trace)) { break }
        Start-Sleep -Milliseconds 50
    }
    Start-Sleep $Settle
    "== $Label"
    Get-Content $trace | ForEach-Object {
        $name, $at = $_ -split ' '
        '  {0,-18} {1,8:N0} ms' -f $name, ([double]$at / 1000 - $start)
    }
    foreach ($p in Get-Process Ababuzubu -ErrorAction SilentlyContinue) {
        $cpu = $p.CPU; Start-Sleep 5; $p.Refresh()
        '  pid {0}: working set {1:N0} MB, private {2:N0} MB, threads {3}, idle cpu {4:N1}%' -f $p.Id,
            ($p.WorkingSet64 / 1MB), ($p.PrivateMemorySize64 / 1MB), $p.Threads.Count, (($p.CPU - $cpu) * 20)
    }
    if ($Shot) {
        Save-Screen "$Label.png"
    }
    Stop-App
}
Stop-App
Remove-Item -Recurse -Force "$env:LOCALAPPDATA/Ababuzubu/runtime" -ErrorAction SilentlyContinue
Measure-Start 'first-start' $Exe 10 -Shot
foreach ($i in 1..$Runs) { Measure-Start "start-$i" $Exe 3 }
$inner = Join-Path (Get-ChildItem $runtime -Directory | Select-Object -First 1).FullName 'Ababuzubu.exe'
foreach ($i in 1..3) { Measure-Start "without-launcher-$i" $inner 3 }
