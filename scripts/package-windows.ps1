param(
    [string]$Version = "3.0.3",
    [string]$Configuration = "release"
)

$ErrorActionPreference = "Stop"

if ($Configuration -eq "release") {
    cargo build --release --locked
} else {
    cargo build --locked
}

$exe = "target\release\onee-meta.exe"
if (-not (Test-Path $exe)) {
    $candidate = Get-ChildItem target -Recurse -File -Filter onee-meta.exe |
        Where-Object { $_.FullName -match "\\release\\" } |
        Select-Object -First 1
    if ($null -ne $candidate) {
        $exe = $candidate.FullName
    }
}
if (-not (Test-Path $exe)) {
    throw "Cannot find a release onee-meta.exe"
}

$stage = Join-Path "dist" "onee-meta-$Version-windows-x64"
if (Test-Path $stage) {
    Remove-Item $stage -Recurse -Force
}
New-Item -ItemType Directory -Path $stage -Force | Out-Null

Copy-Item $exe (Join-Path $stage "onee-meta.exe")
Copy-Item "assets" (Join-Path $stage "assets") -Recurse
Copy-Item "README.md" (Join-Path $stage "README.md")
Copy-Item "LICENSE" (Join-Path $stage "LICENSE")
Copy-Item "THIRD_PARTY_NOTICES.md" (Join-Path $stage "THIRD_PARTY_NOTICES.md")

$calibre = "vendor\Calibre Portable"
if (Test-Path $calibre) {
    Copy-Item $calibre (Join-Path $stage "vendor\Calibre Portable") -Recurse
} else {
    Write-Warning "vendor\Calibre Portable is missing; the ZIP will not include Calibre."
}

@"
Onee Meta $Version — Windows x64 portable build

Run onee-meta.exe. Settings and ComicInfo.xml files stay in the portable folder.
If vendor\Calibre Portable is present, the application uses that runtime automatically.
"@ | Set-Content (Join-Path $stage "PORTABLE.txt") -Encoding UTF8

$zip = Join-Path "dist" "onee-meta-$Version-windows-x64.zip"
if (Test-Path $zip) {
    Remove-Item $zip -Force
}
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -CompressionLevel Optimal
Write-Host "Created $zip"
