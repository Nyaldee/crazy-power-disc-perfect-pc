@echo off
rem Compile oracle.exe (32 bits) avec le MinGW 32 bits, dans Tools\work.
rem Usage : build.bat  (ajuster GCC si MinGW est ailleurs)
setlocal
set "GCC=D:\Apps\MSYS2\mingw32\bin\gcc.exe"
set "HERE=%~dp0"
set "PATH=D:\Apps\MSYS2\mingw32\bin;%PATH%"
"%GCC%" -m32 -O1 -std=gnu11 -Wall -o "%HERE%..\work\oracle.exe" "%HERE%oracle.c" -Wl,--image-base,0x20000000 -Wl,--dynamicbase -static -s
if errorlevel 1 (echo ECHEC & exit /b 1)
echo OK : %HERE%..\work\oracle.exe
