# Outils d'étude de Crazy Power Disc Perfect (PC)

Les outils qui servent à étudier *Crazy Power Disc Perfect* (DONGURI, 2006) pour le portage. Ils lisent l'image CD, l'exécutable ou les données du jeu **sans rien exécuter**, sauf deux : l'oracle, qui fait tourner la logique de match et le dessin du jeu, et le proxy `d3d9proxy`, qui observe le jeu pendant qu'on y joue (voir plus bas). Aucun fichier du jeu n'est publié : ce qui est extrait ou décompilé reste dans `Tools/work/` et `decompiled/`, ignorés par git.

## Organisation

```
crazy-power-disc-perfect-pc\
  src\                 le portage
  decompiled\          le pseudo-C du jeu (ignoré par git)
  Tools\               ces outils
    decompiled.txt     ce que contient chaque fichier de decompiled\
    game_sprites.txt   les fonctions transcrites dans src\game_sprites.rs
    oracle\            la logique de match et le dessin du jeu, pilotés par les tests
    d3d9proxy\         le relevé des sprites dans le jeu qui tourne
    work\              fichiers de travail (ignoré par git)
      disc\            les fichiers du jeu, sortis de l'image CD par extract.py
      ghidra\          le projet Ghidra
      CPDP.exe         la copie de l'exe analysée par Ghidra (celui du patch 1.02)
      oracle.exe       l'oracle compilé
```

## Le binaire, en bref

- Exécutable **Win32 natif x86**, build **Release MSVC**, **non packé**.
- **Aucun symbole** : le chemin du `.pdb` est dans l'exe (`c:\renshu\...\Release\...pdb`) mais le `.pdb` n'est pas livré. Ghidra nomme donc tout `FUN_xxxx` au départ ; on nomme les fonctions en lisant leur comportement. La **RTTI** (présente) récupère les classes C++ : c'est le premier levier de structure.
- Dépendances (imports) : `d3d9.dll` (Direct3DCreate9), `DINPUT8.dll` (DirectInput8Create), `WINMM` (timeGetTime), plus le Win32 courant. FMOD et le Vorbis (`wuvorbis.dll`) sont chargés dynamiquement (`LoadLibraryA`).
- Assets dans `cpdp_data/` : `*.ghp` (images), `*.suk` (sons), `key.bin` (boutons des manettes, plein écran, volumes). Détails dans [../docs/formats.md](../docs/formats.md).

## Extraire

```
python -I Tools\extract.py <image.bin>
```

Sort tout le contenu de l'installeur de l'image CD dans `work\disc\`, comme le portage le lit (`src/disc.rs`) : ISO9660, puis le ZIP auto-extractible `CPDP_MBB.EXE`. Les `.ghp` et les `.suk` sont décodés au passage (`-100` par octet) et prennent l'extension de leur vrai format : `.bmp` ou `.jpg`, `.ogg`. Les autres fichiers sortent tels quels. Le dossier est vidé à chaque extraction.

Le jeu est dans `work\disc\CPDP&MBB2\game_data\` : `CRAZY POWER DISC PERFECT.exe` et `cpdp_data\`. L'image contient aussi *MBB2* (`MBB2.exe`, `data\`). Cet exe est la version 1.0 ; on étudie celle du patch 1.02 (voir plus bas), qui ne change que l'exe.

## Décompiler

```
Tools\decompile.bat <dossier de Ghidra> <exe v1.02> [prefixes]
```

Importe et analyse une fois l'exe du **patch 1.02** (`CPDP_PATCHver1.02\game_data\CRAZY POWER DISC PERFECT.exe`, copié en `work\CPDP.exe`). Pas celui du CD : la 1.0 n'a ni son code ni ses données aux mêmes adresses (les chaînes et les constantes de `.rdata` y sont 0x1000 plus loin), et toutes les adresses citées dans le portage sont celles de la 1.02. Le projet est gardé dans `work\ghidra` ; le script écrit ensuite dans `decompiled\` :

- les fichiers `.c` décrits par [`decompiled.txt`](decompiled.txt), une ligne par fichier (son nom, `at` + des adresses de fonctions, ou `refs` + des adresses de données) ; pour garder un nouveau fichier, il suffit d'y ajouter sa ligne ;
- `functions.tsv`, la liste de toutes les fonctions ;
- si des préfixes sont donnés (séparés par `:`), leur pseudo-C dans `extra.c`.

Comme le binaire n'a pas de symboles, le travail se fait surtout **à la demande par adresse**, depuis les adresses repérées par `pe_strings.py`. `ghidra.bat` lance n'importe quel script Ghidra de ce dossier sur le projet déjà analysé :

```
Tools\ghidra.bat <dossier de Ghidra> DecompileAt.java decompiled\extra.c 524aa0 51f1c0
Tools\ghidra.bat <dossier de Ghidra> ListCallers.java 524aa0
```

`DecompileAt.java`, `DecompileRefsTo.java`, `DisassembleAt.java` et les scripts `Export…` écrivent dans le fichier (ou le dossier) donné. Les autres scripts affichent leur résultat dans la console, au milieu du journal de Ghidra.

Il faut Python, Ghidra (10+) et Java (JAVA_HOME ou celui de Ghidra).

## Scripts Ghidra

| Script | Rôle |
|---|---|
| `DecompileAt.java` | décompile dans un fichier les fonctions à des adresses (ou noms) donnés, avec les constantes qu'elles lisent : l'outil principal ici. Arguments : fichier de sortie, puis les adresses |
| `DecompileRefsTo.java` | décompile dans un fichier les fonctions qui référencent des adresses de données (une chaîne, une table) : l'entrée naturelle depuis un chemin d'asset. Arguments : fichier de sortie, puis les adresses |
| `DisassembleAt.java` | écrit dans un fichier le code machine des fonctions à des adresses données : tranche là où le pseudo-C perd des arguments. Arguments : fichier de sortie, puis les adresses |
| `ListCallers.java` | liste les fonctions qui référencent des adresses, appels directs ou pointeurs stockés : retrouve l'appelant d'une fonction appelée indirectement |
| `ProgramInfo.java` | affiche ce que le projet a importé : chemin et MD5 de l'exe, base d'image, blocs de mémoire. Vérifie que le projet analyse bien la 1.02 (MD5 `2755ff38d8426a105009250b502bd049`) |
| `FindOffsetRefs.java` | liste les fonctions dont une instruction accède à l'un des déplacements donnés (ex. `15f7c`) : qui lit ou écrit un champ de l'objet de jeu |
| `FindDiscRefs.java` | même principe sur les champs du disque (position `+0x2c10`, vitesse `+0x2c28`) : a servi à trouver son intégrateur |
| `ExportManifest.java` | réécrit en un seul passage tous les fichiers décrits par `decompiled.txt`, chacun par `DecompileAt.java` ou `DecompileRefsTo.java`. Arguments : le manifeste, puis le dossier de sortie ; lancé par `decompile.bat` |
| `ExportFunctions.java` | liste toutes les fonctions (adresse, nom, taille, appels, pointée par une donnée) dans `functions.tsv` |
| `ExportByPrefix.java` | exporte les fonctions d'un préfixe et celles qu'elles appellent, avec les constantes lues (une fois qu'on a renommé par thème) |
| `SetHelpers.java` | **indispensable avant de lire les combattants** : annote `ftol` (`FUN_008cf5cc`), `game_rand` (`FUN_008cf6fd`) et les `cos` / `sin` / `sqrt` de la bibliothèque C (`FUN_008cfab4` / `FUN_008cfb64` / `FUN_008cf944`, sans quoi l'angle de `cosf_deg` / `sinf_deg` et les coordonnées de la distance `FUN_004135a0` disparaissent). `decompile.bat` le lance une fois après l'import ; à relancer si on recrée le projet |
| `NameEngine.java` | nomme les fonctions-moteur partagées (`sound_push`, `fx_emit`, `input_for`, `resolve_move`, `cosf_deg`/`sinf_deg`, `collide_box`, `match_update`…) pour que le pseudo-C des persos se lise seul ; lancé après `SetHelpers` par `decompile.bat` |
| `CommitParams.java` | enregistre dans le projet les paramètres que le décompilateur trouve à chaque fonction encore sans signature, avec les types qu'il en déduit (`SetHelpers` et les bibliothèques intacts). Sans ça, les appelants ne montrent pas les arguments : `sound_push()` au lieu de `sound_push(10)`. Traite le graphe d'appels de bas en haut et décide la convention d'après le code machine (`__thiscall` si `ECX` est lu en premier, `__stdcall` si `RET n`, sinon `__cdecl`) ; lancé par `decompile.bat` après `NameEngine` |
| `DeclareStructs.java` | déclare les structures établies dans `docs/moteur.md` (`App`, `Match`, `Player`, `MainDisc`, `FlyingDisc`) et range dans les classes `App` et `Match` les fonctions qui les reçoivent (`App` : une liste fermée ; `Match` : celles qui lisent au moins deux champs propres au match sur leur `this`). Le pseudo-C lit alors `this->disc.vx` au lieu de `*(float *)(this + 0x2c28)`. Ressort ensuite des classes les fonctions que le décompilateur ne finit plus en 120 s avec leur `this` typé (une dizaine, qui gardent leurs offsets bruts). Lancé en dernier par `decompile.bat` |

### Le piège x87 (helpers `ftol` / `rand`)

Le jeu est compilé MSVC x86 : les conversions flottant→entier passent par le helper `ftol`, qui lit son opérande **sur la pile du coprocesseur (`ST0`)**, et non dans un registre ou sur la pile normale. Sans aide, le décompilateur de Ghidra montre donc `FUN_008cf5cc()` **sans argument** : l'opérande (souvent `(int)joueur.y`, `(int)joueur.x`) est invisible, ce qui rend le code des combattants illisible (117 appels aveugles rien que pour le perso 1). De même, le `rand()` du jeu (`FUN_008cf6fd`, LCG `graine*0x343fd + 0x269ec3`) ne prend **aucun** argument, mais Ghidra lui en **invente** (registres résiduels).

`SetHelpers.java` corrige les deux en posant leur prototype (et en les renommant `ftol` / `game_rand`). Après ça, le pseudo-C des persos est complet et fidèle : `ftol((float10)joueur.y)` au lieu de `FUN_008cf5cc()`. C'est ce qui rend le portage des 9 combattants possible.

## Scripts Python

À lancer avec `python -I` (chaque script donne son usage en tête de fichier).

| Script | Rôle |
|---|---|
| `extract.py` | sort les fichiers du jeu de l'image CD, images et sons décodés (voir plus haut) |
| `crc32.py` | CRC32 d'un fichier (pour reconnaître une version) |
| `pe_info.py` | en-têtes du PE : machine, sections, table des imports |
| `pe_strings.py` | chaînes ASCII et Shift-JIS de l'exe (`work\CPDP.exe`, la 1.02), avec adresse virtuelle (chemins d'assets, textes des menus) |
| `cases.py` | lit et compare les machines à états décompilées (cerveaux, physiques, lectures des entrées, cerveau du disque), état par état. Lire : `show` (un état, données remplacées par leur valeur), `dat`, `clamps` (les maintiens dans le camp d'une physique), `inputs` (le squelette d'une lecture des entrées). Comparer deux exemplaires : `compare`, `diff` (aussi deux états d'un même fichier : `f.c:0x6f f.c:0x72`), `whole`, `calls` (la correspondance des adresses), `mirror` (le joueur 1 contre le miroir du joueur 0), `sides`. Comparer les neuf sortes : `across` (la forme de chaque état), `vary` (les constantes qui varient). L'usage complet est en tête du script |
| `split_export.py` | découpe un export de `DecompileAt.java` en un fichier par fonction, pour `cases.py` |
| `readfloat.py` | lit un float32 à des adresses virtuelles de l'exe (`work\CPDP.exe`, la 1.02) : relève les constantes du jeu (angles, vitesses, gravités) |
| `suk_peek.py` | inspecte un fichier décodé : hexdump et signatures connues, avec `--scan` pour toutes leurs positions |
| `sprite_boxes.py` | boîtes englobantes des sprites d'un atlas `.png` (par l'alpha), pour chercher ensuite leurs rectangles dans l'exe ; demande numpy et Pillow |
| `find_rects.py` | cherche dans l'exe des rectangles relevés par `sprite_boxes.py` (à recopier dans sa liste `boxes`), pour localiser une table de rects codée en dur ; demande numpy |
| `gen_body_sprites.py` | transcrit en Rust une fonction de dessin du corps d'un combattant (`python -I Tools/gen_body_sprites.py <fichier.c> <adresse> <nom> > sortie.rs`, puis `rustfmt`) ; lit les doubles dans `work/CPDP.exe` |
| `gen_game_sprites.py` | transcrit en Rust les fonctions de dessin d'un sprite du match : décor, tableau de score, arbitre, effets typés, bannières (`python -I Tools/gen_game_sprites.py <fichier.c> src/game_sprites.rs @Tools/game_sprites.txt`, puis `rustfmt`) ; `<fichier.c>` est l'export par `DecompileAt.java` des adresses du manifeste |
| `game_sprites.txt` | le manifeste de `gen_game_sprites.py` : les adresses des fonctions de `src/game_sprites.rs`, dans l'ordre du module |
| `gen_stage_calls.py` | transcrit un cas du dessin d'un stage (fond `FUN_00861bf0`, premier plan `FUN_00868cc0`) en appels aux sprites de `src/game_sprites.rs` (`python -I Tools/gen_stage_calls.py <stages.c> src/game_sprites.rs <fonction> <cas>`, `--list` pour les sprites à transcrire d'abord) |

## L'oracle

```
Tools\oracle\build.bat
cargo test --release --test original
```

`oracle.exe` se compile avec un MinGW 32 bits (son chemin est dans `build.bat`). Il charge `work\CPDP.exe` et en appelle la logique de match et le dessin, sans fenêtre ni son : une fausse carte Direct3D relève chaque sprite. Le test `tests/original.rs` joue la même partie des deux côtés, compare l'état du match et les sprites de chaque image, et nomme la fonction du jeu dont le dessin diffère. Le portage y garde les erreurs du jeu qu'il corrige ailleurs (« Erreurs du jeu corrigées » dans [../docs/moteur.md](../docs/moteur.md)). Sans `work\oracle.exe`, `work\CPDP.exe` ou l'image CD (le `.bin`, à la racine du projet), il ne compare rien.

| Variable | Rôle |
|---|---|
| `CPDP_ORACLE_KINDS` | les sortes du joueur 0, séparées par des virgules (toutes par défaut) |
| `CPDP_ORACLE_RUNS` | le nombre de séries de 81 parties (1 par défaut) |
| `CPDP_ORACLE_FROM` | le numéro de la première série (0 par défaut) : d'autres graines, donc d'autres parties |

« Le jeu lui-même plante » signale une partie où l'exe original divise par zéro, ou boucle sans fin (arrêtée après 3 secondes) : elle ne compte pas comme un écart.

## Le proxy d3d9

`d3d9proxy\` compile une `d3d9.dll` à poser à côté de l'exe du jeu : elle relève, pendant qu'on joue, la texture, le rectangle et la couleur de chaque sprite. Voir [son README](d3d9proxy/README.md).
