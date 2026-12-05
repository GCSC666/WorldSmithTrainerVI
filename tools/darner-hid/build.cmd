@echo off
rem Builds hid.dll (the worldsmith loader proxy) from hid_proxy.c.
rem Run from an "x64 Native Tools Command Prompt for VS" (Visual Studio or Build Tools,
rem 2019 or newer). It needs cl.exe and the Windows SDK on PATH, which that prompt sets.
setlocal
title build hid.dll
if not exist "%~dp0hid_proxy.c" (
  echo   hid_proxy.c was not found next to this script.
  pause
  exit /b 1
)
where cl >nul 2>nul
if errorlevel 1 (
  echo   cl.exe was not found.
  echo   Start an "x64 Native Tools Command Prompt for VS" and run this script there.
  pause
  exit /b 1
)
pushd "%~dp0"
cl /nologo /LD /O2 hid_proxy.c /link /DEF:hid.def /OUT:hid.dll user32.lib
if errorlevel 1 (
  echo   Build failed.
  popd
  pause
  exit /b 1
)
echo.
echo   Built %~dp0hid.dll
echo   Copy hid.dll, hid_orig.dll and worldsmith.dll beside darner.exe.
popd
pause
