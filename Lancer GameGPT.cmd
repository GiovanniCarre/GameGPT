@echo off
setlocal
chcp 65001 >nul
title GameGPT - Garder cette fenetre ouverte
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\launch-game.ps1" %*
if errorlevel 1 (
    pause
    exit /b 1
)
endlocal
exit /b 0
