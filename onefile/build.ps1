# One file out of the package scripts/windows-package.ps1 made:
#   dist/windows/quill-windows-x86_64/ -> dist/Ababuzubu.exe
# Needs rc.exe on PATH (an MSVC developer environment), rustc and python.
param([Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/..").Path
Set-Location $root
function Assert-Ok([string]$What) { if ($LASTEXITCODE -ne 0) { throw "$What exited with $LASTEXITCODE" } }
if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)$') { throw "bad version '$Version'" }
$numbers = "$($Matches[1]),$($Matches[2]),$($Matches[3]),0"

$work = Join-Path $root 'target/onefile'
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
$pkg = Join-Path $work 'package'
New-Item -ItemType Directory -Force $work, 'dist' | Out-Null
Copy-Item -Recurse 'dist/windows/quill-windows-x86_64' $pkg
Rename-Item (Join-Path $pkg 'quill.exe') 'Ababuzubu.exe'
# The command-line front only serves Agent access, which this app leaves out.
Remove-Item (Join-Path $pkg 'quill-cli.exe'), (Join-Path $pkg 'README.txt')

$payload = Join-Path $work 'payload.bin'
$id = python onefile/pack.py $pkg $payload
Assert-Ok 'pack.py'

$icon = (Join-Path $root 'assets/icons/Quill.ico').Replace('\', '/')
$manifest = (Join-Path $root 'onefile/launcher.manifest').Replace('\', '/')
@"
#pragma code_page(65001)
1 ICON "$icon"
1 24 "$manifest"
1 VERSIONINFO
FILEVERSION $numbers
PRODUCTVERSION $numbers
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "041F04B0"
    BEGIN
      VALUE "FileDescription", "Ababuzubü"
      VALUE "ProductName", "Ababuzubü"
      VALUE "FileVersion", "$Version"
      VALUE "ProductVersion", "$Version"
      VALUE "OriginalFilename", "Ababuzubu.exe"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x041F, 1200
  END
END
"@ | Set-Content -Encoding utf8NoBOM (Join-Path $work 'launcher.rc')
$res = Join-Path $work 'launcher.res'
rc.exe /nologo /fo $res (Join-Path $work 'launcher.rc')
Assert-Ok 'rc.exe'

$env:ABABUZUBU_PAYLOAD = $payload
$env:ABABUZUBU_PAYLOAD_ID = $id
rustc --edition 2024 --crate-name ababuzubu -C opt-level=3 -C strip=symbols -C target-feature=+crt-static `
    -C "link-arg=$res" -o 'dist/Ababuzubu.exe' onefile/launcher.rs
Assert-Ok 'rustc'
'Built dist/Ababuzubu.exe ({0:N1} MB), payload {1}' -f ((Get-Item 'dist/Ababuzubu.exe').Length / 1MB), $id | Write-Host
