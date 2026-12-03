param(
    [string]$Version = "9.19.0",
    [string]$Destination = "vendor\Calibre Portable"
)

$ErrorActionPreference = "Stop"

$msi = Join-Path $env:TEMP "calibre-64bit-$Version.msi"
$url = "https://download.calibre-ebook.com/$Version/calibre-64bit-$Version.msi"

if (-not (Test-Path $msi)) {
    Write-Host "Downloading Calibre $Version MSI..."
    Invoke-WebRequest -Uri $url -OutFile $msi -UseBasicParsing
}

# The MSI is the reliable silent path on a headless Windows runner.  The
# portable installer is a GUI program and can leave an invisible installer
# window waiting, which would block a release job indefinitely.
Write-Host "Installing Calibre silently..."
$install = Start-Process -FilePath "msiexec.exe" `
    -ArgumentList @("/i", "`"$msi`"", "/qn", "/norestart") `
    -Wait -PassThru
if ($install.ExitCode -ne 0 -and $install.ExitCode -ne 3010) {
    throw "msiexec failed with exit code $($install.ExitCode)"
}

$source = Join-Path $env:ProgramFiles "Calibre2"
$customize = Join-Path $source "calibre-customize.exe"
if (-not (Test-Path $customize)) {
    throw "Calibre MSI did not install to $source"
}

$destinationPath = [System.IO.Path]::GetFullPath((Join-Path (Get-Location) $Destination))
$calibrePath = Join-Path $destinationPath "Calibre"
if (Test-Path $calibrePath) {
    Remove-Item $calibrePath -Recurse -Force
}
New-Item -ItemType Directory -Path $calibrePath -Force | Out-Null
Copy-Item (Join-Path $source "*") $calibrePath -Recurse -Force
New-Item -ItemType Directory -Path (Join-Path $destinationPath "Calibre Settings") -Force | Out-Null

$copied = Join-Path $calibrePath "calibre-customize.exe"
if (-not (Test-Path $copied)) {
    throw "Calibre copy did not produce $copied"
}
Write-Host "Calibre Portable ready: $copied"
