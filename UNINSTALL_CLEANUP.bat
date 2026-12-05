@echo off
title Uninstall Cymatix
echo Stopping Cymatix and cleaning up startup/settings...
taskkill /im "electron.exe" /f >nul 2>nul
taskkill /im "Cymatix.exe" /f >nul 2>nul
powershell -NoProfile -Command "Get-CimInstance Win32_Process -Filter \"CommandLine LIKE '%%smtc_bridge.ps1%%'\" | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }; Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name '*cymatix*' -ErrorAction SilentlyContinue; Remove-Item \"$env:APPDATA\cymatix\",\"$env:LOCALAPPDATA\cymatix\" -Recurse -Force -ErrorAction SilentlyContinue"
powershell -NoProfile -Command "foreach ($d in @([Environment]::GetFolderPath('Desktop'),[Environment]::GetFolderPath('Programs'))) { Remove-Item -LiteralPath (Join-Path $d 'Cymatix.lnk') -Force -ErrorAction SilentlyContinue }"
echo.
echo Cymatix stopped and settings cleared. You can now safely delete this folder.
pause
