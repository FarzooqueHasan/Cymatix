@echo off
title Weyv - media bridge test
cd /d "%~dp0"
echo ============================================================
echo  Weyv media bridge test
echo  1) Start playing a song in Spotify (app or Chrome) NOW.
echo  2) Within a few seconds you should see lines like:
echo       {"stage":"manager-ok"}
echo       {"active":true,"title":"...","artist":"...","isPlaying":true,...}
echo  3) If you see an ERROR or nothing at all, copy everything
echo     in this window and send it. Press Ctrl+C to stop.
echo ============================================================
echo.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0smtc_bridge.ps1" -ParentPid 0 -Test
echo.
echo [bridge exited with code %errorlevel%]
echo.
echo Trying again in MTA mode...
powershell.exe -Mta -NoProfile -ExecutionPolicy Bypass -File "%~dp0smtc_bridge.ps1" -ParentPid 0 -Test
echo.
echo [bridge exited with code %errorlevel%]
pause
