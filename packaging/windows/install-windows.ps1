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

# Register per-user "Open with" entries under HKCU only (no admin, never steals default associations).
$SupportedExts = @(
    ".jpg", ".jpeg", ".jpe", ".jif", ".jfif", ".jfi",
    ".png", ".bmp", ".gif", ".tif", ".tiff", ".ico",
    ".webp", ".pnm", ".tga", ".dds", ".hdr", ".qoi"
)
$OpenIcon = if (Test-Path $IconPath) { "`"$IconPath`",0" } else { "`"$ExePath`",0" }
$OpenCmd = "`"$ExePath`" `"%1`""
$ClassesRoot = "HKCU:\Software\Classes"

$AppKey = Join-Path $ClassesRoot "Applications\PicasaRebirth.exe"
New-Item -Path (Join-Path $AppKey "DefaultIcon") -Force | Out-Null
New-Item -Path (Join-Path $AppKey "shell\open\command") -Force | Out-Null
New-Item -Path (Join-Path $AppKey "SupportedTypes") -Force | Out-Null
Set-ItemProperty -Path $AppKey -Name "(Default)" -Value "Picasa Rebirth"
Set-ItemProperty -Path $AppKey -Name "FriendlyAppName" -Value "Picasa Rebirth"
Set-ItemProperty -Path (Join-Path $AppKey "DefaultIcon") -Name "(Default)" -Value $OpenIcon
Set-ItemProperty -Path (Join-Path $AppKey "shell\open\command") -Name "(Default)" -Value $OpenCmd

$ProgId = "PicasaRebirth.Image"
$ProgIdKey = Join-Path $ClassesRoot $ProgId
New-Item -Path (Join-Path $ProgIdKey "DefaultIcon") -Force | Out-Null
New-Item -Path (Join-Path $ProgIdKey "shell\open\command") -Force | Out-Null
Set-ItemProperty -Path $ProgIdKey -Name "(Default)" -Value "Picasa Rebirth Image"
Set-ItemProperty -Path (Join-Path $ProgIdKey "DefaultIcon") -Name "(Default)" -Value $OpenIcon
Set-ItemProperty -Path (Join-Path $ProgIdKey "shell\open\command") -Name "(Default)" -Value $OpenCmd

foreach ($Ext in $SupportedExts) {
    Set-ItemProperty -Path (Join-Path $AppKey "SupportedTypes") -Name $Ext -Value ""
    $OpenWithKey = Join-Path $ClassesRoot "$Ext\OpenWithProgids"
    New-Item -Path $OpenWithKey -Force | Out-Null
    Set-ItemProperty -Path $OpenWithKey -Name $ProgId -Value ""
}

Add-Type -Namespace PicasaShell -Name Native -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("shell32.dll")]
public static extern void SHChangeNotify(int wEventId, int uFlags, System.IntPtr dwItem1, System.IntPtr dwItem2);
'@
[PicasaShell.Native]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)

Compress-Archive -Path "$DistDir\*" -DestinationPath "$RootDir\dist\PicasaRebirth-Windows.zip" -Force
Write-Host "Installed Picasa Rebirth to $InstallDir (registered per-user Open with entries) and packaged $RootDir\dist\PicasaRebirth-Windows.zip"
