# 404 installer for Windows.
# Downloads the installer from GitHub Releases, verifies its SHA-256 and runs it.
#   irm https://raw.githubusercontent.com/404chat/404/main/install.ps1 | iex
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repo = '404chat/404'
$base = if ($env:N404_VERSION) { "https://github.com/$repo/releases/download/v$($env:N404_VERSION)" }
        else { "https://github.com/$repo/releases/latest/download" }
$name = '404-win-x64.exe'
$file = Join-Path $env:TEMP $name

Write-Host '> Downloading 404...' -ForegroundColor Red
Invoke-WebRequest -Uri "$base/$name" -OutFile $file
$sums = (Invoke-WebRequest -Uri "$base/SHA256SUMS").Content
$expected = ($sums -split "`n" | Where-Object { $_ -match [regex]::Escape($name) } | Select-Object -First 1) -split '\s+' | Select-Object -First 1
if (-not $expected) { Remove-Item $file -Force; throw 'Checksum for the installer not found.' }
$actual = (Get-FileHash -Algorithm SHA256 $file).Hash.ToLower()
if ($actual -ne $expected.ToLower()) { Remove-Item $file -Force; throw 'Checksum mismatch. The download was discarded.' }

Write-Host '> Checksum OK. Starting the installer...' -ForegroundColor Green
Start-Process -FilePath $file -Wait
Remove-Item $file -Force -ErrorAction SilentlyContinue
