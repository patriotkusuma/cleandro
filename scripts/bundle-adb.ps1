<#
.SYNOPSIS
    Downloads and extracts official Android SDK Platform-Tools into ./platform-tools for Cleandro bundling.
.DESCRIPTION
    Verifies the archive exists, extracts cleanly into <repo-root>\platform-tools, and prints the adb version.
#>
param(
    [string]$Destination = (Join-Path $PSScriptRoot '..\platform-tools'),
    [string]$DownloadUrl = 'https://dl.google.com/android/repository/platform-tools-latest-windows.zip'
)

$ErrorActionPreference = 'Stop'
$tempZip = Join-Path $env:TEMP ("cleandro-platform-tools-{0}.zip" -f [guid]::NewGuid().ToString('N'))
$tempExtract = Join-Path $env:TEMP ("cleandro-platform-tools-{0}" -f [guid]::NewGuid().ToString('N'))

try {
    Write-Host "[Cleandro] Downloading Android Platform-Tools from Google..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $DownloadUrl -OutFile $tempZip -UseBasicParsing

    $hash = (Get-FileHash -Path $tempZip -Algorithm SHA256).Hash
    Write-Host "[Cleandro] Archive SHA-256: $hash" -ForegroundColor DarkGray

    Write-Host "[Cleandro] Extracting..." -ForegroundColor Cyan
    Expand-Archive -Path $tempZip -DestinationPath $tempExtract -Force

    if (Test-Path $Destination) {
        Remove-Item -Path $Destination -Recurse -Force
    }
    Move-Item -Path (Join-Path $tempExtract 'platform-tools') -Destination $Destination

    $adbExe = Join-Path $Destination 'adb.exe'
    if (-not (Test-Path $adbExe)) {
        throw "adb.exe not found after extraction."
    }

    Write-Host "[Cleandro] Bundled successfully at: $Destination" -ForegroundColor Green
    & $adbExe version
}
finally {
    if (Test-Path $tempZip) { Remove-Item -Path $tempZip -Force -ErrorAction SilentlyContinue }
    if (Test-Path $tempExtract) { Remove-Item -Path $tempExtract -Recurse -Force -ErrorAction SilentlyContinue }
}
