@echo off
title Cymatix - Create Desktop Shortcut
cd /d "%~dp0"

where node >nul 2>nul
if %errorlevel% neq 0 (
  echo [ERROR] Node.js is not installed. Download LTS from https://nodejs.org/
  pause
  exit /b 1
)

if not exist "node_modules\electron\dist\electron.exe" (
  echo Installing Cymatix runtime ^(first time only^)...
  call npm install
  if %errorlevel% neq 0 (
    echo [ERROR] npm install failed. Check your internet connection and try again.
    pause
    exit /b 1
  )
)

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0MAKE_SHORTCUT.ps1" -AppDir "%~dp0."
if %errorlevel% neq 0 (
  pause
  exit /b 1
)
echo.
pause
