@echo off
rem Lance un script Ghidra de ce dossier sur le projet deja analyse
rem (Tools\work\ghidra, cree par decompile.bat), sans fenetre. Ce que le
rem script affiche sort dans la console, au milieu du journal de Ghidra.
rem
rem Usage : Tools\ghidra.bat <dossier de Ghidra> <script> [arguments]
rem   ex. Tools\ghidra.bat C:\ghidra DecompileAt.java decompiled\extra.c 524aa0
rem       Tools\ghidra.bat C:\ghidra ListCallers.java 524aa0
rem Un script qui modifie le projet (SetHelpers, NameEngine) l'enregistre.

setlocal
set "GHIDRA=%~1"
set "SCRIPT=%~2"
if "%GHIDRA%"=="" goto :usage
if "%SCRIPT%"=="" goto :usage
set "PROJECT=%~dp0work\ghidra"
if not exist "%PROJECT%\CPDP.rep" (
    echo Pas encore de projet Ghidra : lance d'abord Tools\decompile.bat.
    exit /b 1
)

rem Les fichiers temporaires de Ghidra (plusieurs centaines de Mo pendant
rem CommitParams) restent a cote du projet, pas dans le dossier temporaire
rem du systeme.
if not exist "%~dp0work\tmp" mkdir "%~dp0work\tmp"
set "TEMP=%~dp0work\tmp"
set "TMP=%~dp0work\tmp"

rem Le lanceur de Ghidra coupe les chemins aux espaces : leurs noms courts.
for %%I in ("%PROJECT%") do set "PROJECT=%%~sI"
for %%I in ("%~dp0.") do set "SCRIPTS=%%~sI"

rem Les arguments du script : tout ce qui suit son nom.
set "ARGS="
shift
shift
:collect
if "%~1"=="" goto :run
set ARGS=%ARGS% "%~1"
shift
goto :collect

:run
call "%GHIDRA%\support\analyzeHeadless.bat" "%PROJECT%" CPDP -process CPDP.exe -noanalysis -scriptPath "%SCRIPTS%" -postScript %SCRIPT%%ARGS%
exit /b %errorlevel%

:usage
echo Usage: Tools\ghidra.bat ^<Ghidra folder^> ^<script^> [arguments]
exit /b 1
