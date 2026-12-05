@echo off
title Cymatix — Windows Desktop Widget
cd /d "%~dp0"

where node >nul 2>nul
if %errorlevel% neq 0 (
  echo [ERROR] Node.js is not installed. Download LTS from https://nodejs.org/
  pause
  exit /b 1
)

if not exist "node_modules\electron\dist\electron.exe" (
  echo Installing Cymatix runtime ^(first run only^)...
  call npm install
  if %errorlevel% neq 0 (
    echo [ERROR] npm install failed. Check your internet connection and try again.
    pause
    exit /b 1
  )
)

rem Launch electron.exe directly (no orphaned cmd/npm background wrapper locking the folder)
start "" "%~dp0node_modules\electron\dist\electron.exe" "%~dp0."
exit /b 0
