@echo off
rem Collects RedWine's logs (user name and PC name taken out) into a zip on the Desktop
rem and opens the page to report the problem. Run it after closing the game.
setlocal
set "PS1=%~dp0report-logs.ps1"
if not exist "%PS1%" set "PS1=%~dp0scripts\report-logs.ps1"
if not exist "%PS1%" (
  echo report-logs.ps1 not found beside this file.
  pause
  exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%PS1%" %*
echo.
pause
