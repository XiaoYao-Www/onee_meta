param(
    [string]$Version = "9.19.0",
    [string]$Destination = "vendor\Calibre Portable"
)

$ErrorActionPreference = "Stop"

$installer = Join-Path $env:TEMP "calibre-portable-installer-$Version.exe"
$url = "https://download.calibre-ebook.com/$Version/calibre-portable-installer-$Version.exe"

if (-not (Test-Path $installer)) {
    Write-Host "Downloading Calibre Portable $Version..."
    Invoke-WebRequest -Uri $url -OutFile $installer -UseBasicParsing
}

$destinationPath = [System.IO.Path]::GetFullPath((Join-Path (Get-Location) $Destination))
New-Item -ItemType Directory -Path $destinationPath -Force | Out-Null
Write-Host "Installing Calibre Portable to $destinationPath"
Start-Process -FilePath $installer -ArgumentList @("`"$destinationPath`"") -Wait -NoNewWindow

$customize = Join-Path $destinationPath "Calibre\calibre-customize.exe"
if (-not (Test-Path $customize)) {
    throw "Calibre Portable installation did not produce $customize"
}
Write-Host "Calibre Portable ready: $customize"
