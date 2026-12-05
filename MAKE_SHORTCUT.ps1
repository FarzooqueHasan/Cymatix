param([string]$AppDir = "")

# Creates "Cymatix" shortcuts (Desktop + Start Menu) that start the widget directly:
# no console window, no folder, no .bat. Safe to run again (it just refreshes them).

$ErrorActionPreference = "Stop"
if (-not $AppDir) { $AppDir = Split-Path -Parent $MyInvocation.MyCommand.Path }
$AppDir = (Resolve-Path -LiteralPath $AppDir).Path.TrimEnd('\')

$electron = Join-Path $AppDir "node_modules\electron\dist\electron.exe"
$icon     = Join-Path $AppDir "assets\icon.ico"

if (-not (Test-Path -LiteralPath $electron)) {
    Write-Host "[ERROR] electron.exe not found. Run RUN_WIDGET.bat once (it installs the runtime), then run this again." -ForegroundColor Red
    exit 1
}

$shell = New-Object -ComObject WScript.Shell
$targets = @(
    [Environment]::GetFolderPath("Desktop"),
    [Environment]::GetFolderPath("Programs")
)

foreach ($dir in $targets) {
    if (-not $dir -or -not (Test-Path -LiteralPath $dir)) { continue }
    $path = Join-Path $dir "Cymatix.lnk"
    $lnk = $shell.CreateShortcut($path)
    $lnk.TargetPath       = $electron
    $lnk.Arguments        = '"' + $AppDir + '"'
    $lnk.WorkingDirectory = $AppDir
    $lnk.Description      = "Cymatix - Sound Visualizer Widget"
    if (Test-Path -LiteralPath $icon) { $lnk.IconLocation = "$icon,0" }
    $lnk.WindowStyle      = 1
    $lnk.Save()
    Write-Host ("Created: " + $path) -ForegroundColor Green
}

Write-Host ""
Write-Host "Done. Double-click 'Cymatix' on your Desktop (or search it in the Start menu)." -ForegroundColor Green
Write-Host "If you move this folder later, run CREATE_DESKTOP_SHORTCUT.bat again."
