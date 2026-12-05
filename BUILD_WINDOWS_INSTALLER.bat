@echo off
title Build Cymatix Windows Installer (.exe)
cd /d "%~dp0"

where node >nul 2>nul
if %errorlevel% neq 0 (
  echo [ERROR] Node.js is required to build the Windows .exe installer.
  echo Download Node.js LTS from https://nodejs.org/
  pause
  exit /b 1
)

if not exist "node_modules" (
  echo Installing dependencies...
  call npm install
)

echo Building standalone Windows installer and portable .exe...
call npm run build:win

echo.
if exist "dist" (
  echo Build complete! Your .exe files are inside the "dist" folder.
  explorer dist
) else (
  echo Build failed. Please review the messages above.
)
pause
