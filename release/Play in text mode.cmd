@echo off
setlocal
title Legendary Resort
if not exist "%~dp0base\App\py\python.exe" (
 echo Something is missing. Extract the whole download into its own folder first,
 echo for example D:\Legendary, and start this file from there.
 pause
 exit /b 1
)
"%~dp0base\App\py\python.exe" -IB -u "%~dp0resort\play.py" %*
set "RESULT=%errorlevel%"
if "%RESULT%"=="77" exit /b 0
if "%RESULT%"=="0" exit /b 0
echo.
pause
exit /b %RESULT%
