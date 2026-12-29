@echo off
rem Importe et analyse l'executable de Crazy Power Disc Perfect avec Ghidra
rem (sans fenetre), puis ecrit dans decompiled\ :
rem   - les fichiers .c decrits par Tools\decompiled.txt ;
rem   - functions.tsv : la liste de toutes les fonctions ;
rem   - extra.c : si des prefixes sont donnes (une fois qu'on a renomme des
rem     fonctions par theme), leur pseudo-C, avec les fonctions appelees.
rem
rem Le binaire n'a AUCUN symbole (build Release strippe, .pdb non livre) : au
rem depart Ghidra nomme tout " FUN_xxxx ". L'analyse RTTI (activee par defaut
rem pour un PE) retrouve les classes C++, ce qui donne la premiere structure.
rem Ensuite on decompile a la demande par adresse (ghidra.bat avec
rem DecompileAt.java), depuis les adresses reperees par pe_strings.py
rem (ex. " cpdp_data/ravi.suk ").
rem
rem Ce dossier est ignore par git : reference de lecture pour le portage,
rem jamais publie.
rem
rem Usage : Tools\decompile.bat <dossier de Ghidra> <exe v1.02> [prefixes]
rem   exe v1.02 : CRAZY POWER DISC PERFECT.exe du patch 1.02 (dossier
rem     CPDP_PATCHver1.02\game_data), la version etudiee. Celui du CD est
rem     la 1.0 : son code et ses donnees ne sont pas aux memes adresses.
rem   prefixes : fonctions a exporter en .c, separees par " : ".
rem Il faut Ghidra (10+) et Java (JAVA_HOME ou celui de Ghidra).

setlocal
set "GHIDRA=%~1"
if "%GHIDRA%"=="" goto :usage
set "EXEPATH=%~2"
if "%EXEPATH%"=="" goto :usage
set "WORK=%~dp0work"
if not exist "%EXEPATH%" (
    echo Executable du patch 1.02 introuvable : %EXEPATH%
    exit /b 1
)

if not exist "%WORK%\ghidra" mkdir "%WORK%\ghidra"
rem Copie sous un nom sans espace : le lanceur de Ghidra coupe aux espaces.
copy /y "%EXEPATH%" "%WORK%\CPDP.exe" >nul

set "OUT=%~dp0..\decompiled"
if not exist "%OUT%" mkdir "%OUT%"

rem Le lanceur de Ghidra coupe les chemins aux espaces : leurs noms courts.
for %%I in ("%WORK%") do set "WORK=%%~sI"
for %%I in ("%OUT%") do set "OUT=%%~sI"
for %%I in ("%~dp0.") do set "SCRIPTS=%%~sI"

rem Import + analyse, une seule fois (le projet est repris s'il existe deja).
if not exist "%WORK%\ghidra\CPDP.rep" (
    call "%GHIDRA%\support\analyzeHeadless.bat" "%WORK%\ghidra" CPDP -import "%WORK%\CPDP.exe"
    if errorlevel 1 exit /b 1
    rem Annote les helpers x87 (ftol) et rand() du jeu : sans ca, le
    rem decompilateur cache les operandes flottants des combattants (valeur sur
    rem la pile du coprocesseur ST0) et invente des arguments a rand().
    call "%~dp0ghidra.bat" "%GHIDRA%" SetHelpers.java
    if errorlevel 1 exit /b 1
    rem Nomme les fonctions-moteur partagees (sound_push, fx_emit, input_for,
    rem resolve_move, cos/sin...) pour que le pseudo-C des combattants se lise
    rem de lui-meme. Noms etablis par lecture, cf docs\moteur.md.
    call "%~dp0ghidra.bat" "%GHIDRA%" NameEngine.java
    if errorlevel 1 exit /b 1
    rem Enregistre les parametres trouves par le decompilateur : sans ca, les
    rem appelants ne montrent pas les arguments (sound_push() au lieu de
    rem sound_push(10)). Apres SetHelpers, dont il garde les prototypes.
    call "%~dp0ghidra.bat" "%GHIDRA%" CommitParams.java
    if errorlevel 1 exit /b 1
    rem Declare les structures etablies dans docs\moteur.md (App, Match,
    rem Player...) : le pseudo-C lit this->disc.x au lieu d'offsets bruts.
    call "%~dp0ghidra.bat" "%GHIDRA%" DeclareStructs.java
    if errorlevel 1 exit /b 1
)

rem Toujours : les fichiers decrits par decompiled.txt, puis la liste des
rem fonctions.
call "%~dp0ghidra.bat" "%GHIDRA%" ExportManifest.java "%SCRIPTS%\decompiled.txt" "%OUT%"
if errorlevel 1 exit /b 1
call "%~dp0ghidra.bat" "%GHIDRA%" ExportFunctions.java "%OUT%\functions.tsv"
if errorlevel 1 exit /b 1

rem Si des prefixes sont donnes, leur pseudo-C.
if not "%~3"=="" (
    call "%~dp0ghidra.bat" "%GHIDRA%" ExportByPrefix.java "%OUT%\extra.c" "%~3" 1
    if errorlevel 1 exit /b 1
)
exit /b 0

:usage
echo Usage: Tools\decompile.bat ^<Ghidra folder^> ^<exe v1.02^> [prefixes]
exit /b 1
