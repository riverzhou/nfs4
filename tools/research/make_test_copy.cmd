@echo off
rem Create a writable NFS4 test copy (E:\NFS4 stays read-only).
rem Run from the repo root. Uses a junction for DATA and copies SAVEDATA.
setlocal
set ROOT=%~dp0..\..
set DST=%ROOT%\build\game_test
set SRC=E:\NFS4
if not exist "%SRC%\nfs4.exe" (
  echo NFS4 not found at %SRC%
  exit /b 1
)
if not exist "%DST%" mkdir "%DST%"
copy /Y "%SRC%\nfs4.exe" "%DST%\" >nul
if exist "%SRC%\eacsnd.dll" copy /Y "%SRC%\eacsnd.dll" "%DST%\" >nul
if exist "%SRC%\drivers" xcopy /E /I /Y "%SRC%\drivers" "%DST%\drivers" >nul
if not exist "%DST%\DATA" mklink /J "%DST%\DATA" "%SRC%\DATA" >nul
if not exist "%DST%\SAVEDATA" xcopy /E /I /Y "%SRC%\SAVEDATA" "%DST%\SAVEDATA" >nul
rem Skip the MAD intro so the frontend can be tested without the movie patch.
> "%DST%\nfs4.ini" (
  echo [NFS4]
  echo Language=english
  echo NoMovies=1
  echo ThrashDriver=vulkan
  echo SingleProcAffinity=1
  echo OwnHeapLimitMb=64
  echo NoErrorReporting=0
  echo Variant=0
)
echo Test copy ready: %DST%
echo Run:
echo   set THRASH_DRIVERNAME=D:\GitHub\nfs4\target\i686-pc-windows-msvc\release\nfs4_thrash_driver.dll
echo   %DST%\nfs4.exe
