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

# The portable installer is a GUI application.  Passing the destination makes
# it install without prompting, but it can leave a Calibre window open, so we
# poll for the finished runtime instead of waiting for the installer process.
$process = Start-Process -FilePath $installer -ArgumentList @("`"$destinationPath`"") -PassThru
$customize = Join-Path $destinationPath "Calibre\calibre-customize.exe"
$deadline = (Get-Date).AddMinutes(10)
while (-not (Test-Path $customize) -and (Get-Date) -lt $deadline) {
    Start-Sleep -Seconds 5
}
if (-not (Test-Path $customize)) {
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
    throw "Calibre Portable installation did not produce $customize within 10 minutes"
}
Start-Sleep -Seconds 5
if (-not $process.HasExited) {
    Stop-Process -Id $process.Id -Force
}
Get-Process calibre,calibre-debug -ErrorAction SilentlyContinue | Stop-Process -Force

if (-not (Test-Path $customize)) {
    throw "Calibre Portable installation did not produce $customize"
}
Write-Host "Calibre Portable ready: $customize"
