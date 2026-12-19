$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $RootDir

Write-Host "Building Picasa Rebirth release binary for Windows..."
cargo build --release

if (Get-Command python -ErrorAction SilentlyContinue) {
    python "$RootDir\packaging\generate_icons.py" "$RootDir"
} elseif (Get-Command python3 -ErrorAction SilentlyContinue) {
    python3 "$RootDir\packaging\generate_icons.py" "$RootDir"
}

$DistDir = Join-Path $RootDir "dist\PicasaRebirth-Windows"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
Copy-Item -Force "$RootDir\target\release\one-photo-viewer.exe" (Join-Path $DistDir "PicasaRebirth.exe")
if (Test-Path "$RootDir\packaging\windows\picasa-rebirth.ico") {
    Copy-Item -Force "$RootDir\packaging\windows\picasa-rebirth.ico" (Join-Path $DistDir "picasa-rebirth.ico")
}

$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\Picasa Rebirth"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -Force "$DistDir\*" $InstallDir

$ExePath = Join-Path $InstallDir "PicasaRebirth.exe"
$IconPath = Join-Path $InstallDir "picasa-rebirth.ico"
$WshShell = New-Object -ComObject WScript.Shell

foreach ($ShortcutPath in @(
    (Join-Path ([Environment]::GetFolderPath("Programs")) "Picasa Rebirth.lnk"),
    (Join-Path ([Environment]::GetFolderPath("Desktop")) "Picasa Rebirth.lnk")
)) {
    $sc = $WshShell.CreateShortcut($ShortcutPath)
    $sc.TargetPath = $ExePath
    if (Test-Path $IconPath) { $sc.IconLocation = $IconPath }
    $sc.Save()
}

Compress-Archive -Path "$DistDir\*" -DestinationPath "$RootDir\dist\PicasaRebirth-Windows.zip" -Force
Write-Host "Installed Picasa Rebirth to $InstallDir and packaged $RootDir\dist\PicasaRebirth-Windows.zip"
