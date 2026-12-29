@echo off
rem Compile le portage en release et prepare l'archive a partager :
rem   target\Crazy.Power.Disc.Perfect.Windows.zip
rem   (Crazy Power Disc Perfect\crazy_power_disc_perfect.exe et online.exe)
rem L'archive ne contient que les executables : chaque joueur fournit sa propre
rem image CD du jeu (voir README.md).
rem Pour Linux : build_linux.bat (WSL) ou build.sh.

setlocal
cd /d "%~dp0"

cargo build --release
if errorlevel 1 goto :fail

set "ZIP=target\Crazy.Power.Disc.Perfect.Windows.zip"
set "DIR=target\package\Crazy Power Disc Perfect"
if exist "%ZIP%" del "%ZIP%"
if exist "target\package" rmdir /s /q "target\package"
mkdir "%DIR%"
for %%f in (crazy_power_disc_perfect online) do (
    copy /y "target\release\%%f.exe" "%DIR%\" >nul
    if errorlevel 1 goto :fail
)
powershell -NoProfile -Command "Compress-Archive -Path '%DIR%' -DestinationPath '%ZIP%'"
if errorlevel 1 goto :fail
echo %ZIP% est disponible.
exit /b 0

rem En cas d'echec, la fenetre reste ouverte sur le message d'erreur.
:fail
pause
exit /b 1
