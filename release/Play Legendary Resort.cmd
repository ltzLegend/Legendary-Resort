@echo off
setlocal
title Legendary Resort
if not exist "%~dp0base\App\py\python.exe" (
 echo Something is missing. Extract the whole download into its own folder first,
 echo for example D:\Legendary, and start this file from there.
 pause
 exit /b 1
)
set "ENTRY=%~dp0resort\play.py"
if exist "%~dp0welcome\host.py" set "ENTRY=%~dp0welcome\host.py"
"%~dp0base\App\py\python.exe" -IB -u "%ENTRY%" %*
set "RESULT=%errorlevel%"
if "%RESULT%"=="77" exit /b 0
if "%RESULT%"=="0" exit /b 0
echo.
pause
exit /b %RESULT%
