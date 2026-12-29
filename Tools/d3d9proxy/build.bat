@echo off
rem Compile le proxy d3d9.dll (32 bits) avec le MinGW 32 bits.
rem Produit une dll standalone (deps KERNEL32 + msvcrt, toujours presents).
rem Usage : build.bat  (ajuster GCC si MinGW est ailleurs)
setlocal
set "GCC=D:\Apps\MSYS2\mingw32\bin\gcc.exe"
set "HERE=%~dp0"
"%GCC%" -m32 -O2 -Wall -shared -o "%HERE%d3d9.dll" "%HERE%d3d9proxy.c" "%HERE%d3d9proxy.def" -Wl,--enable-stdcall-fixup -Wl,--kill-at -static -s -lkernel32
if errorlevel 1 (echo ECHEC & exit /b 1)
echo OK : %HERE%d3d9.dll
