# Le moteur de Crazy Power Disc Perfect, et l'état du portage

Ce qu'on sait du jeu d'origine et où en est le portage. Document de travail, complété au fil de l'étude. Ce qui est **supposé** (pas encore vérifié dans le code) est marqué comme tel — franchement, pour ne pas bâtir sur du sable.

## Le jeu

*Crazy Power Disc Perfect* (クレイジーパワーディスク パーフェクト), du cercle **DONGURI**, **2006**. Un jeu de combat au disque volant. Le CD d'origine contenait aussi un second jeu, abrégé **MBB2** ; **seul CPDP est l'objet de ce portage**. Un patch v1.02 existe (c'est cette version qu'on étudie).

## L'exécutable (établi)

- Win32 natif **x86**, build **Release MSVC**, non packé, sans symboles (voir [../Tools/README.md](../Tools/README.md)).
- **Rendu** : Direct3D 9 (`Direct3DCreate9`). Shaders compilés par d3dx9 (statique). Le portage rend par **OpenGL via miniquad**.
- **Entrées** : DirectInput 8 (`DirectInput8Create`).
- **Temps** : `timeGetTime` (WINMM).
- **Son** : FMOD et un décodeur Vorbis (`wuvorbis.dll`) chargés dynamiquement. Les musiques sont des Ogg Vorbis (voir les crédits du README d'origine).
- **Fréquence / résolution** : *à déterminer* (lire la création du device D3D et la boucle de temps). Supposé 60 Hz.

## Architecture du moteur (établie)

Le cœur, décompilé (`decompiled/winmain.c`, `winmain2.c`, `loop.c`) :

- **WinMain** = `FUN_00420f70` (appelée par l'`entry` CRT) : alloue l'objet jeu (`operator_new(0x158)` = 344 octets), le construit (`FUN_00420c20`), puis lance la boucle `FUN_00404c30`, puis nettoie.
- **Construction** `FUN_00420c20` : crée la fenêtre/app (`FUN_004046b0` : `RegisterClassExA` + WndProc `FUN_00404aa0`, titre « CRAZY POWER DISC -PERFECT- », icône 0x66, accélérateurs ESC/F1), met les champs à zéro, lit `cpdp_data/key.bin` (11 entiers).
- **Boucle principale** `FUN_00404c30(objet)` : tant que le message ≠ `WM_QUIT` (0x12). À chaque tour, si `PeekMessageA` ne rend rien **et** que notre fenêtre est au premier plan : `FUN_004020a0()` (poll des entrées), puis les **trois méthodes virtuelles** de l'objet dans l'ordre — `vtable = [FUN_00417f00, FUN_00419540, FUN_00420a90]` = **logique / dessin / son** : `FUN_00417f00` est la machine à états, `FUN_00419540` dessine l'écran de l'état courant (voir « Le dessin de chaque écran »), `FUN_00420a90` vide la file de sons (32 slots à `+0x5e70`, remplie par `sound_push`) en jouant chaque id par le grand `switch` id → fichier `FUN_00830960`. Sinon `TranslateAccelerator`/`Translate`/`Dispatch`. **Aucun limiteur d'images** ni dans la boucle ni dans le dessin : `FUN_00419540` tient seulement un compteur d'images par seconde (`+0xa8` horodatage, `+0xac` images de la seconde en cours, `+0xb0` celles de la seconde passée), puis termine par `FUN_00421160` / `FUN_00401a20` (supposé : fin de scène et `Present`). La cadence vient donc vraisemblablement de la synchro verticale de `Present` — à confirmer dans la création du device.
- **Machine à états** = `FUN_00417f00` (vtable[0]) : `switch` sur l'état à l'offset **`+0xCC`** de l'objet. États lus jusqu'ici :
  - `0` → passe à `2` (amorçage).
  - `2` : charge les ressources de départ (`FUN_004099f0` pour les images, `FUN_0082f080` pour les sons : 46 bruitages et voix communs, de `goal.suk` à `d_srip.suk`, plus `bgm_title` et `bgm_charasel`, chacun par `FUN_00833d70`) → `1`.
  - `1` : compteur `+0x100` jusqu'à `0xF0` (240 frames ≈ 4 s de logo) → `3`.
  - `3` : **écran-titre/menu** ; lit `data/ranking.bin` (meilleurs scores, lu comme des entiers par `FUN_00401000`) ; selon la sélection `+0xD0` : `0` → état `4` (jouer), `1` → état `0xC`, `2` → `DestroyWindow` (quitter). Détails (`decompiled/title_menu.c`, `FUN_0041e310`, appelé à partir de la 30ᵉ image ; à la 1ʳᵉ, `FUN_004134d0(400)` demande la musique `bgm_title`, une seule demande en attente, dans la 32ᵉ et dernière place de la file des sons (`+0x5f68` occupée / `+0x5f6c` id), jouée par le même vidage que les bruitages) :
    - **les deux manettes naviguent** (haut/bas, son 10, le menu boucle sur 3), chacune avec ses verrous de front (`+0x111` J1, `+0x114` J2) ; **A** valide (son 11 sauf pour EXIT, `+0xd4 = 1`), mais **J2 ne peut pas lancer ARCADE** (sa validation est ignorée sur l'option 0) ;
    - **ARCADE ouvre un sous-menu à 3 options** (`+0xfe = 1`, choix `+0xe8`, dessiné par `FUN_008779a0` + `FUN_00877d70(choix)`), que seul J1 pilote : A confirme (`+0xff = 1` → état 4), B annule (`+0xd4 = 0`). C'est **le choix de la difficulté** (« DIFFICULTY SELECT » : EAZY, NORMAL, HARD ; 0, EAZY, au démarrage, gardé d'une partie à l'autre) : il fixe le niveau de l'ordinateur (voir « L'IA »). L'option surlignée du menu comme celle du sous-menu clignote : opacité `1 − (rand() % 2)·0,4`, un tirage par image chacune ;
    - à la validation, si le **premier entier** de `ranking.bin` dépasse **999999**, `+0x124 = 1` : c'est le déverrouillage de la 9ᵉ sorte. Le jeu n'écrit jamais ce fichier : les scores sont ceux de l'autre jeu du disque (`MBB2.exe`), et le fichier livré commence à 999999 tout juste (`0xf42a3`, brouillé de 100). Le portage s'en écarte, faute de cet autre jeu : il débloque la sorte 9 quand l'ARCADE est terminée, et le retient dans la sauvegarde (`src/progress.rs`).
  - `4` : **sélection des combattants** (ARCADE). À la 30ᵉ image, la voix `select_fighter` (son `0x2e`) et la musique `bgm_charasel` (`0x191`), comme en VERSUS (`0xC`). Fond « 1P SELECT FIGHTER 2P » (`FUN_00879300` : `SYSTEM_01` (641,0)-(1282,481)). Composée de nombreuses pièces, surtout des sous-rectangles de `SYSTEM_01` ; **portée** (`src/screens.rs`, logique dans `game.rs`), comme l'intro et l'écran VS, par les fonctions de dessin du jeu transcrites (`Tools/gen_game_sprites.py`) :
    - état par joueur : bloc de `0x15e8` octets ; curseur (sorte de perso 1—9) à `obj + 8 + joueur·0x15e8` (`FUN_00416d90(joueur)`) ;
    - **navigation** (`FUN_0041e710`) : graphe d'adjacence **fait main** (ex. droite : 1→2→3→7, 4→5, 5→1, 6→4…), les 9 persos autour de l'anneau, pas une grille régulière ; son `cursor.suk` (id 10) au déplacement, gardes `+0x10F`/`+0x111` ;
    - **curseur** : `FUN_008796d0(x,y,…)` (depuis `SYSTEM_01`), posé au slot survolé (9 positions relevées, en arc y≈414-444, x 48..591) ;
    - **emblème de stats** par perso : `FUN_0087fbb0` (bandes 152×49 de `SYSTEM_01`, « POWER/SPEED »…), **nom** `FUN_00880030`, gros art depuis `kyaraselect` ;
    - fond animé : des disques flottants (RNG `FUN_008cf6fd` toutes les 10 frames, mis à jour par `FUN_0088bba0`). La liste (`Match +0x2ca0`, un vecteur d'éléments de `0x34` octets) est parcourue par index pendant qu'elle s'efface : le disque qui suit un disque sorti de `[−500, 1000]` saute son image. Elle n'est vidée qu'à la fin de l'écran VS : les disques de la sélection continuent dans l'intro ;
    - **mode « au hasard »** : C le bascule ; le curseur saute alors toutes les 8 images sur une sorte tirée (`rand() & 7`, ou `% 9` la neuvième débloquée), B le quitte. En ARCADE, valider pose aussitôt « les deux choix faits » (`+0x116`) : le choix ne se défait plus, et la sélection se termine 40 images plus tard (`+0x11c`). → `5`.
  - `5` : charge le match → `6`. `FUN_0041ee00` tire l'adversaire et le stage et fixe le niveau de l'ordinateur (voir « L'IA ») ; `FUN_004177f0` initialise chaque joueur par la fonction de sa sorte (joueur 0 : `FUN_005346c0` pour jet, `004b8420`, `005947b0`, `005f4850`, `00651170`, `006ac960`, `0071b020`, `0077c5d0`, `007dc070` ; joueur 1 : `FUN_0054c970`, `004d95b0`, `005ac770`, `0060d6b0`, `006678a0`, `006c9920`, `00732660`, `00794510`, `007f6480`) ; puis `FUN_0086aa20(match, stage)`.
  - `6` : **intro** du match (~160 frames, écran « STAGE n ») — toutes les 4 images, un disque décoratif part d'un bord au hasard (`x = −200` vers la droite ou `x = 840` vers la gauche, vitesse `rand % 40 +` une constante, `y = rand % 480`, type `rand & 1`), l'annonce `next_fight` (son `0x22`) à la 20ᵉ image ; `obj+0x100` jusqu'à `0xA0` → `7`.
  - `7` : **écran VS** (~150 frames, `FUN_00420920`) : même pluie de disques mais toutes les 2 images et plus rapide (`rand % 60 +` une constante), l'annonce `vs` (son `0xc`) à la 1ʳᵉ image ; à `0x82`, `FUN_00420bf0` arrête la musique ; à `0x96` → `8`, en demandant la musique du combat (`FUN_00420b00`).
  - `8` : **chargement** — le stage (`FUN_0040adc0`), les images de J1 **seulement au premier match** (`+0xf0 == 0`, `FUN_0040ac60`), celles de J2 **à chaque match** (`FUN_0040ad10` : en ARCADE l'adversaire change), `Sleep(100)`, puis les voix (`FUN_0082fad0`) : J1 au premier match, J2 si sa sorte diffère → `9`.
  - `9` : **LE MATCH** (le combat au disque). Cœur du gameplay : **`FUN_0040afb0`, `FUN_00406b80`**. Chaque image hors pause : `FUN_00413020` rend la **secousse d'écran** (3 floats copiés en `+0xd8`/`+0xdc`/`+0xe0`, ajoutés à toutes les positions dessinées), `FUN_0086a9a0` la fonction de score du stage, `match_update`, puis `FUN_00406b80`.
    - **Pause** (portée : `Game::update_match`, Espace ou Start) : l'octet `[7]` du bloc d'entrées (Start) de l'un ou l'autre joueur (front géré par `+0x11d`/`+0x11e`) pose `+0x11c`. En pause, `FUN_0041f670` pilote le menu (`+0x104`), que les deux joueurs mènent (haut/bas) et valident (Start) : `0` reprendre, `1` recommencer la manche (`FUN_0040c220` + `FUN_008696e0`, la mise en place du stage), `2` quitter vers le titre (musique arrêtée par `FUN_00420bf0`, images libérées ; `FUN_00830950`, appelée pour chaque joueur, est une fonction vide : `FUN_0040b370`, `FUN_0040a370`, `FUN_0040a610`, `FUN_0040ab70`).
    - **Fin** quand `FUN_00421010() == 100` (le drapeau `+0x2bfc`). Si l'état du **joueur 0** (`FUN_00416e30(match, 0)`) vaut **`0xca`** (supposé : sa pose de victoire du match), le compteur d'adversaires battus `+0xf0` avance et on **repart à l'état 5** contre le suivant ; au **6ᵉ** (`+0xf0 == 6`), état `0xB`, la fin. Sinon, état `0xA` (continue), option par défaut `+0x104 = 1`.
    - **Disques décoratifs** (fond de l'intro et du match) : système de particules à part, déjà reversé. Un objet = `type@0, x@0xC, y@0x10, vx@0x18, vy@0x1C` ; `FUN_0088bba0` l'avance (`x+=vx; y+=vy`) et le retire hors écran (`[DAT_008de290, DAT_008dc47c]`). Compté par `FUN_004210b0`, objet i par `00421b10`, type/x/y par `00421670`/`004216d0`/`004216a0`, dessiné par `FUN_008809b0`. **Cosmétique, pas le jeu.** → **porté** (`screens::Decor` : position + vitesse, avance, disparaît hors `[-500, 1000]`).
    - **Le match est un jeu en vue de dessus** : `STAGE_N_0.ghp` (atlas 2048×1024) contient l'arène (le court vu d'en haut, bords en zigzag, le lanceur) à gauche, et les accessoires (buts, afficheur « TIME », déco) en sprites à droite (fond vert = color-key). `FUN_00884a10` dessine un overlay depuis `SYSTEM_02` en 6 strips (décalé par n° de stage) ; le dessin de l'arène elle-même (slot du `STAGE_*`) est dans le dessin de l'état 9 (à localiser).
    - **Disque jouable** (`FUN_0044db90`) : vue de dessus `(x, y)` + **hauteur `z`** ; lancé, il **arque** (gravité 0.28), reste dans le court (clamp aux bornes `obj+0x15F38..44`), **atterrit** quand `z` repasse à 0 (effet d'impact), et **rebondit** sur les murs (vitesse inversée × 1.1, repoussé en l'air à vz=5). Cycle de vie (`FUN_0044d2c0`) : vol → impact (`0x20a`, 0x22 images) → retombée (`0x20b`, 0x13) → disparaît. Porté dans `engine/flying.rs`.
    - **Les combattants = 9 implémentations séparées.** `FUN_004170f0` boucle sur les 2 joueurs et fait `switch(perso)` → appelle des fonctions **par personnage** (perso 1 → `FUN_005349b0`/`FUN_005457d0`, perso 2 → `FUN_004b86d0`/`FUN_004d1880`, perso 3 → `FUN_00594aa0`/`FUN_005a57c0`…), avec une variante P1/P2. Un joueur est un bloc de `0x15E8` octets (perso à `+8`, comme en sélection). **Pas de déplacement commun** :À chaque fighter a son propre code (déplacement, lancer, rattrape, coups), sur de grandes plages d'adresses (0x4B0000—0x5A0000+). C'est le **gros du binaire** et le vrai chantier du match : 9 moteurs de personnage à transcrire.
    - **Gros chantier** restant : les sprites et coups des 9 combattants, l'IA, le lancer/rattrape du disque, le score. `FUN_0040afb0` est la grande boucle : elle met à jour,À chaque frame, plusieurs **pools d'objets** — effets (`obj+0x15F9C` et `obj+0x1ADBC`, 500 chacun, stride 0x28, `FUN_0045f0e0`/`0045f240`), les **joueurs** (4, `FUN_0044d2c0`/`0044db90`), des projectiles/disques (`obj+0x2D98` ×100 et `obj+0x41E8` ×50, stride 0x34, `FUN_00466b70`/`00466fb0`) — puis les entrées (`FUN_004170f0`). C'est un moteur imbriqué : pas de bout portable isolément. **Ordre conseillé** : joueurs (charger+dessiner un, puis déplacement/poses) → disque jouable (physique) → coups, IA, score, 9 persos.
    - **Tableau des disques volants** (`FUN_0044db90` physique / `FUN_0044d2c0` durées, stride `0x30`, base `obj+0x2CCC + i·0x30`, 4 entrées ; chaque entrée commence en fait 4 octets plus tôt, à `+0x2CC8 + i·0x30`, par un octet **actif** mis à 1 au lancer et à 0 quand le disque disparaît) : `x@+0x2CCC`, `y@+0x2CD0`, `z@+0x2CD4`, `vx@+0x2CD8`, `vy@+0x2CDC`, `vz@+0x2CE0`, échelle `+0x2CE8`, **état** `+0x2CEC` (`0x1FE`/`0x208` en vol, `0x1FF` rebond, `0x20A`/`0x20B` impact puis retombée), timer `+0x2CF0`. Bornes du disque : `obj+0x15F38` (haut), `+0x15F3C` (gauche), `+0x15F40` (droite), `+0x15F44` (bas). Ce sont les disques volants du lancer triple et de certains supers (`engine/flying.rs`) ; à ne pas confondre avec le disque principal `+0x2C10` ni avec un joueur (bloc `0x15E8`).
  - `0xA` : **continue** (ARCADE perdu ; porté). `FUN_0041f3b0` pilote le choix `+0x104` ; à la validation : `1` → on rejoue le même match (retour en `9`, stage remis en place), sinon retour au titre (mêmes libérations que « quitter » en pause). L'écran reprend le menu de la pause sans son titre « POSE » : seules RETRY (`1`) et RETURN TO TITLE (`2`) s'y choisissent, à partir d'un choix gardé d'une défaite à l'autre (`DAT_008f2cc8`, 1 au lancement), alors que l'écran surligne d'abord RETRY. La voix `0x23` sonne à sa 20ᵉ image.
  - **Les gardes de Start** (`+0x11d` pour le joueur 0, `+0x11e` pour le joueur 1) retombent en tête de chaque image (`FUN_00417f00`) dès que le joueur relâche Start : un Start tenu n'agit qu'une fois, à la pause comme à sa reprise.
  - `0xB` : **la fin** (ARCADE gagné, 6 adversaires battus ; portée, `screens::Credits`). Dure **`0x23f0` = 9200 images** (≈ 2 min 33 s à 60 Hz) ou jusqu'au drapeau `+0x10e` (A, passé l'image 200 : passer), puis `FUN_00421110` et retour au titre. La musique `bgm_ed` (`0x195`) part à la première image. Le générique (`Match +0x21a8c`, un vecteur d'éléments de `0x14` octets : sorte, x, y, compteur) reçoit 67 lignes à des images fixes (`FUN_008916d0`) ; chacune monte de 0,5 par image et s'efface passé le haut, sauf le titre (`0x37`, qui attend 690 images), `0x21` et `0x38` (qui s'arrêtent à 600 et s'effacent passé 1000) et la dernière (`0x22`, « THANK YOU FOR PLAYING »). `FUN_00891fb0` parcourt la liste par index jusqu'à sa taille d'avant les effacements : la ligne qui suit une ligne effacée saute son image ; les places au-delà de la fin ne sont que des copies périmées, jamais dessinées et écrasées par l'ajout suivant (le cas d'un effacement au-delà de la fin, où la copie de MSVC s'emballerait, n'arrive pas avec ce générique). Dessin : `FUN_00885a90(0)`, `FUN_004208a0`, `FUN_00885a90(1)`, et `FUN_00885670` entre les images `0x79` et `0x12c`.
  - `0xC` : **sélection VERSUS** (2 joueurs). Comme l'état 4, avec la navigation `FUN_0041f960` (les deux curseurs) et un **choix du stage** : dessiné en carrousel (`FUN_00880dc0` du stage précédent, courant et suivant, à y = 200 / 250 / 300) dès qu'un joueur a validé (porté : `Game::update_versus_select`, `screens::versus_select`). Chaque joueur mène son curseur comme en ARCADE (gardes `+0x111`/`+0x10f` pour le joueur 0, `+0x114`/`+0x112` pour le joueur 1 ; mode « au hasard » `+0x115`/`+0x116`) et valide avec A ; B défait son choix (et la confirmation du stage), quitte son mode « au hasard », ou ramène au titre. Un joueur validé fait défiler le stage (haut : −1, bas : +1, en boucle sur 0..6) tant qu'il n'est pas confirmé ; A le confirme (`+0x10e`). Les deux combattants validés et le stage confirmé, la sélection se termine 40 images plus tard, comme en ARCADE. Les cartes voisines se dessinent en `SRCBLEND = SRCALPHA`, `DESTBLEND = ZERO` (à 0,6 : elles remplacent l'écran dessous, assombries ; `Blend::Replace`), et `FUN_00881350` fait pulser un éclat additif sur la carte tant que le stage n'est pas confirmé. Le stage `6` = **au hasard** (`rand() % 6` puis `FUN_004210d0`). `+0x120` reçoit un index par stage (`0→0, 1→1, 2→2, 3→4, 4→5, 5→6`) : l'index de la musique du combat. Pas d'intro « STAGE n » : chargement direct → `0xD`.
  - `0xD`, `0xE`, `0xF` : les équivalents VERSUS de `7`, `8`, `9` (même code), sauf que `0xE` recharge **toujours** les deux joueurs, et qu'à la fin d'un match `0xF` **relance une revanche** sur le même stage si l'un des joueurs **tient le bouton `[6]`** (C), sinon retourne au titre (porté). Au titre, le menu garde alors VERSUS surligné.

  L'objet de match n'est pas l'objet application : celui-ci le tient par un pointeur (`App.match`, `+0x20`), et c'est lui que reçoivent `match_update`, `sound_push` ou les accesseurs de joueur (`FUN_00416d90(match, joueur)`).

Champs de l'objet application repérés (`App`, `0x158` octets ; offsets en octets) : `+0x08` la fenêtre, `+0x0c` les accélérateurs, `+0x20` **le pointeur vers l'objet de match**, `+0x24` l'objet sur lequel sont appelées les fonctions de dessin (`FUN_0087xxxx`), `+0xa8`/`+0xac`/`+0xb0` le compteur d'images par seconde (horodatage `timeGetTime`, images de la seconde en cours, de la seconde passée), `+0x12c..+0x157` les 11 entiers de `key.bin` (que le pseudo-C indexait en mots : `obj[0x4b..0x55]`, et `obj[0x2a]` pour l'horodatage), `+0xd5` **1 en ARCADE, 0 en VERSUS** (passé à `match_update`), `+0xCC` l'état, `+0xD0` la sélection du menu, `+0xd4` menu validé, `+0xd8`/`+0xdc`/`+0xe0` la secousse d'écran, `+0xe4` un interrupteur basculé par l'octet `[0xc]` des entrées de J1 (rôle non établi), `+0xe8` le choix du sous-menu ARCADE, `+0xf0` les adversaires battus en ARCADE, `+0xf5..+0xfc` les sortes 1 à 8 déjà tirées comme adversaire, `+0xfe`/`+0xff` sous-menu ouvert / confirmé, `+0x100` le compteur de frames de l'état, `+0x104`/`+0x108` des compteurs, qui servent aussi de choix dans les menus de pause et de continue, `+0x10c`/`+0x10d` validations de J1/J2 en sélection, `+0x10e` passer, `+0x10f`..`+0x114` les verrous de front des boutons (J1 `0x10f`..`0x111`, J2 `0x112`..`0x114`), `+0x117`/`+0x118` les deux joueurs prêts et le délai qui suit (40 images avant de quitter la sélection), `+0x11c` pause, `+0x11d`/`+0x11e` front du bouton de pause, `+0x120` l'index lié au stage en VERSUS, `+0x124` la 9ᵉ sorte débloquée.

Ces champs, ceux du bloc joueur, du disque principal, des disques volants et de l'objet de match sont déclarés dans le projet Ghidra par `Tools/DeclareStructs.java` (structures `App`, `Match`, `Player`, `MainDisc`, `FlyingDisc`) : le pseudo-C de `decompiled/` les nomme (`this->match`, `this->players[j].state`, `this->disc.vx`). Un champ ajouté ici gagne à l'être aussi dans ce script. Une dizaine de fonctions (les réponses de l'ordinateur au super adverse, deux cerveaux ordinateur) sont laissées hors des classes : avec leur `this` typé, le décompilateur ne les finit plus (le tableau des deux joueurs le fait tourner sans fin), elles gardent donc leurs offsets bruts.

**Les blocs joueur commencent à `match + 8`.** Le bloc du joueur `j` occupe `match + 8 + j·0x15e8` à `match + 8 + (j+1)·0x15e8` ; sa sorte est son premier champ, son code de super (lu par l'IA) son dernier, et les deux blocs finissent à `0x2bd8`, là où commencent les champs de l'IA. Les 8 premiers octets sont à l'objet de match lui-même (`+4` : l'objet des entrées passé à `input_for`). Preuve : avec des blocs comptés depuis `match + 0`, un champ du joueur `j` tombait dans le bloc suivant (le pseudo-C écrivait `players[j + 1].field_0x4`), et aucun accès par joueur ne vise les 8 premiers octets d'un bloc. `DeclareStructs` déclare cette disposition.

**Notation des offsets de bloc joueur dans ce document et dans le portage** : ils sont comptés depuis `match + j·0x15e8` (l'adresse de l'état est `match + j·0x15e8 + 0x5c`), comme dans le code machine, qui calcule toujours `this + j·0x15e8 + offset`. Dans la structure `Player` de Ghidra, chaque champ est donc **8 de moins** : `+0x5c` l'état y est `state` en `0x54`, `+8` la sorte est `kind` en `0`, `+0xa0` le sous-compteur est `substate` en `0x98`.

## Le dessin de chaque écran (établi, `decompiled/loop.c`)

`FUN_00419540` (vtable[1]) efface l'écran en noir, puis fait un `switch(+0xCC)` sur **tous** les états affichés :

| État | Dessin |
|---|---|
| `1` logo | `FUN_00878b10` (bande « PRESENTED BY DONGURI GAMES », fondu après 160 images) + `FUN_00878f10` (la couche du haut, qui s'efface sur 80 images) |
| `3` titre | `FUN_00877100` fond + `FUN_008774d0(option)` ; le sous-menu ARCADE par `FUN_008779a0` + `FUN_00877d70(choix)` |
| `4` / `0xC` sélection | fond `FUN_00879300`, `FUN_0087a960`, les disques décoratifs (`FUN_008809b0`), 6 panneaux qui glissent pendant 20 images (`FUN_0087a100` ×4, `FUN_0087a510` ×2), le **grand art du perso** par une fonction par sorte (`FUN_0087aff0`, `0087b870`, `0087c0f0`, `0087c970`, `0087d1f0`, `0087da70`, `0087e2f0`, `0087eb30`, `0087f370` pour J1 ; `0087b430`… `0087f790` pour J2), le curseur `FUN_008796d0` (9 positions), l'emblème `FUN_0087fbb0` et le nom `FUN_00880030` ; `FUN_00882060` seulement si la 9ᵉ sorte est verrouillée |
| `6` intro | `FUN_00884640` fond, disques, panneaux, `FUN_00880dc0(320, 250, stage)`, `FUN_00881bb0`, `FUN_00884a10(320, 183, adversaire n°, t)` (« STAGE n »), `FUN_00885140(320, 380, t)` |
| `7` / `0xD` VS | `FUN_00882470`, les deux grands arts qui **tremblent** pendant 31 images (décalage `rand % 60`), les deux noms, `FUN_00882840`, `FUN_00882c90`, puis `FUN_008839e0` à partir de l'image 120 |
| `8` / `0xE` | écran de chargement `FUN_008756c0` |
| `9` / `0xF` match | voir ci-dessous |
| `0xA` continue | `FUN_00883e00` + les options `FUN_008841d0(choix)` (le même dessin que le menu de pause) |
| `0xB` fin | voir l'état `0xB` plus haut |

**Le dessin du match** (états 9 et `0xF`), dans l'ordre :

1. le décor et le tableau de score : `FUN_00861bf0` (`FUN_0086aa40` ne dessine rien) ;
2. **les ombres, au sol, sous tout le reste** : `FUN_00403df0(sorte, x, y, z)` pour chaque joueur, `FUN_00428570` pour le disque principal (sauf si son `+0x5d` est posé), pour les 50 objets et pour les 100 objets, `FUN_0042b430` pour les disques volants actifs ;
3. les ombres d'une liste dynamique (`+0x2cb4`, `FUN_00421520` éléments, pour les types 1/4/5/6 seulement : les obstacles des stages 3 à 5 n'en ont pas), puis `FUN_0086ae20` ;
4. **un tri du peintre** : tant qu'il reste quelque chose à dessiner, on prend l'élément de **plus petit `y`** (le plus haut à l'écran, donc le plus loin) parmi les deux joueurs, le disque principal, les 4 disques volants, les 100 et les 50 objets et la liste dynamique, et on le dessine (les éléments de la liste, parcourus en dernier, ne prennent la place qu'avec un `y` strictement plus petit : à égalité, ils passent après le reste, et dans leur ordre) :
   - **un joueur** : `FUN_00453310` / `FUN_00456c60` (J1 / J2), sa traînée `FUN_00415cc0(joueur, sorte)`, son corps `FUN_00413bf0(joueur)`, puis `FUN_00454aa0` / `FUN_00458230` ;
   - **le disque principal** : sa **traînée** (un anneau d'entrées, chacune dessinée par `FUN_00426000`), puis le disque (`FUN_00423ab0`) ;
   - **un disque volant** `i` : sa traînée (les entrées `0x32 + 20·i` à `0x31 + 20·(i+1)`, plus pâles à mesure qu'elles vieillissent), puis le disque (`FUN_00428ea0`) ;
   - **un objet du pool de 100** : une fonction par type (`FUN_004682e0`, `00468850`, `00468dc0`, `00469330`, `004698a0`, `00469e10` pour les types 0 à 5) ;
   - **un objet du pool de 50** : `FUN_0046a980` deux fois (angle 0 ou 180°), puis `FUN_0046a380` ;
   - **un élément de la liste** : `FUN_0088bdd0`, une fonction par sorte (le garde-but du stage 3 `FUN_0088c9d0`, le déflecteur du stage 4 `FUN_0088d6f0` ; rien pour les plots du stage 5, que dessine le fond) ;
5. au-dessus : le premier plan du stage `FUN_00868cc0`, l'arbitre `FUN_00765b40` (la « judge girl » sur son estrade, feuilles `0x32` à `0x34`), puis **le repère du point de chute** `FUN_004289f0` : à la position du disque s'il est dans l'état `0x32`, `0x8f` ou `0x90`, sinon à la position prédite par `FUN_00495bc0(20)`, qui l'écrit dans la partie (voir « Le dessin du match ») ; et un repère pour chaque disque volant qui en porte un ;
6. le premier plan et l'interface : `FUN_0086aa60`, `FUN_0086b650`, `FUN_0045a230` ; en pause, `FUN_00878240`, `FUN_00878610` et les options `FUN_008841d0(choix)`.

Tout ce qui est dessiné reçoit la **secousse d'écran** (`+0xd8` en x, `+0xe0` en y). C'est ce tri qui fait passer un joueur devant ou derrière le disque et l'autre joueur : le portage doit dessiner dans le même ordre.

Autre fichier de données : `data/ranking.bin` (scores), dans `data/` et non `cpdp_data/`, lu par le même `FUN_00401000` (entiers).

## Entrées (établi, `decompiled/input_title.c`)

`FUN_004020a0` lit les entrées DirectInput 8 dans un objet d'entrée : un bloc **par joueur** (stride `0x98`). Clavier (`GetDeviceState(0x100, …)`, 256 scancodes DIK ; des touches précises → boutons de J1 et de J2) et manettes (`GetDeviceState(0x110, …)` = `DIJOYSTATE`) : axes X/Y avec **zone morte ±200** (et une rampe analogique jusqu'à ±800), boutons via une **table remappable** à `obj+0x998`. Chaque bloc porte des drapeaux de boutons (octets 0/1) et des axes flottants cumulés (`+0x88`, `+0x8c`, `+0x90`, `+0x94`).

→ Portage : manettes du Port Kit + clavier, vers le même jeu de boutons logiques. Les touches d'origine (`FUN_004020a0`), en position sur un clavier QWERTY :

| | Joueur 1 | Joueur 2 |
|---|---|---|
| Directions | W, S, A, D | flèches |
| A, B, C | G, H, J | 1, 2, 3 du pavé numérique |
| Start | Entrée | pas relevé |

Les boutons des manettes viennent de `key.bin` (voir [formats.md](formats.md)). Le portage a ses propres touches (voir « Différences voulues avec l'original »).

## Logo et écran-titre (établi, vérifié à l'œil)

Les atlas `SYSTEM_01`/`SYSTEM_02` font **2048×1024** ; on en dessine un sous-rectangle. Découpés aux rects relevés, ils donnent exactement :

- **Logo** (état 1, `SYSTEM_02`) : la bande (0,0)-(641,67) = « PRESENTED BY DONGURI GAMES » (splash de l'éditeur), dessinée à y=206, **fondu** après la frame 160 ; une couche additive (source (0,69)-(320,293)) en fond.
- **Titre** (état 3, `SYSTEM_01`) : la zone (0,0)-(641,481) = l'écran-titre « CRAZY POWER DISC PERFECT » avec le menu **MODE SELECT : ARCADE / VERSUS / EXIT** (sélection `+0xD0` : 0→jouer/état 4, 1→VERSUS/état 0xC, 2→quitter).

Portés dans `game.rs` (`draw_logo`, `draw_title`).

### Chargement et détails

- **Chargement** (`FUN_004099f0`, état 2) — images enregistrées dans des slots : `SYSTEM_00`→`0x3c`, `SYSTEM_01`→`0x3d`, `kyaraselect`→`0x3e`, `SYSTEM_02`→`0x3f`, `kyaraselect1`→`0x40`, `P_SHADOW`→`0x28`, `EFFECT_00..05`→`0x5a..0x5f`. La texture d'un id est rangée à `obj[id+1]` ; un vertex buffer partagé (112 o = 4 sommets `0x144`) est créé à `obj[0x321]`.
- **Chargement du stage 1** (`FUN_0040a8d0`, `decompiled/stage_load.c`) : `DISK_01`→`0x29`, `JUDGE_GIRL_00..02`→`0x32..0x34`, `STAGE_1_0`→`0x46`, `Kankyaku_00` (le public)→`0x50`.
- **Fond** (`FUN_00877100`) : `SYSTEM_01` dessiné **plein écran**, alpha normal (SRCBLEND=SRCALPHA, DESTBLEND=INVSRCALPHA), couleur blanche.
- **Menu** (`FUN_008774d0(option)`) : l'option choisie, prise dans l'atlas sous l'écran-titre, est posée sur sa ligne (y = 362 / 386 / 409) en **additif** (`SRCBLEND = SRCALPHA`, `DESTBLEND = ONE`), son opacité tirée au hasard à chaque image (1 ou 0,6). Le sous-menu ARCADE (`FUN_008779a0`, `FUN_00877d70`) pose son cadre en alpha normal, puis son option de la même façon.

## Les assets (établi par pe_strings)

Tout est dans `cpdp_data/`, référencé en dur dans l'exe. Les images (`.ghp`) et les sons (`.suk`) sont brouillés par un **`+100` par octet** (on décode en retranchant 100) ; après ça ce sont des formats standard. Détails et état vérifié dans [formats.md](formats.md).

- `key.bin` (44 o) — onze entiers décalés de 100 : les boutons de manette des deux joueurs, le plein écran et les deux volumes (détail dans `formats.md`).
- `*.ghp` — **images** : après `-100`, un BMP (petits fichiers) ou un conteneur BMP + JPEG (gros fichiers). Nommées par combattant et état. Les neuf combattants portent les préfixes `J`, `C`, `D`, `T`, `H`, `B`, `W`, `A`, `B2`. Autres : `CUT_IN_*` (cut-ins d'attaque), `STAGE_1_0..6_0` (décors), `kyaraselect` / `kyaraselect1` (sélection), `SYSTEM_00..02`, `EFFECT_00..05`, `DISK_01`, `JUDGE_GIRL_00..02`, `Kankyaku_00` (public), `P_SHADOW`. Les variantes `_2` sont les feuilles du joueur 1 (emplacements `0x14` à `0x1e` et `0x23`).
- `*.suk` — **sons**. Bruitages (`shoot`, `hit`, `goal`, `3_point`, `game_set`, `time_up`...), voix et coups spéciaux par combattant (`j_hissatu_*`, `c_hissatu_*`, `thw_*`, annonces `ravi`, `jet`, `maguna`...), et **musiques** `bgm_*` (`bgm_title`, `bgm_charasel`, `bgm_s_normal`, `bgm_boss`, `bgm_s_china`, `bgm_s_india`, `bgm_s_ejpt`, `bgm_ed`, `bgm_boss2`...). Après `-100` : **Ogg Vorbis** standard (vérifié).

La liste complète des noms sort de : `python -I Tools/pe_strings.py <exe> "cpdp_data"`.

## Le portage

Réécriture en Rust, fidèle au jeu d'origine : rejouer exactement le même comportement, ne corriger que les vraies erreurs du code (chacune listée dans le README quand il y en aura). « Au goût du jour » = natif Windows **et** Linux, sans Direct3D/FMOD, fenêtrage et plein écran modernes — **sans toucher au gameplay** (ce n'est pas un remake).

### Pile technique (voir Cargo.toml)

Mêmes crates que le portage Dokuro-chan, pas d'autre dépendance tierce. Le code commun aux portages est dans le **Port Kit** ([port-kit](https://github.com/Nyaldee/port-kit)) : `pad` (manettes), `window` (fenêtre centrée, plein écran), `audio` (sortie, décodage), `original` (recherche de l'image CD), `save` (sauvegarde), `message` (message d'erreur), `png` (captures).

- `miniquad` — fenêtre, souris, OpenGL. **En place** (ouvre la fenêtre, vérifie `cpdp_data`, affiche une image décodée).
- `miniz_oxide` — inflate du ZIP de l'installeur (`disc.rs`), deflate des captures PNG (Port Kit). **En place**.
- `cpal` — sortie du son, sur un fil prioritaire. **En place** (Port Kit ; mixage dans `audio.rs`).
- `symphonia` (ogg + vorbis seulement) — décodage des `.suk`. **En place** (Port Kit). Décision du 2026-11-07 : symphonia (maintenu, aoû. 2026) plutôt que `lewton` (dormant depuis 2021) ou un décodeur maison ; `default-features = false` le réduit à l'Ogg/Vorbis (exe release ≈ 0,7 Mo).

### Principes repris de Dokuro-chan

- Plein écran **sans bordure** (borderless) basculé à Alt+Entrée / F11 (Port Kit, `window`), mémorisé dans la sauvegarde ; en fenêtre, le jeu s'ouvre toujours centré.
- **Manettes** à la façon de Dokuro (Port Kit, `pad`) : XInput sous Windows, `/dev/input` sous Linux ; le clavier double la manette. La vibration est possible, manette par manette, mais le jeu ne s'en sert pas.
- Boucle à cadence fixe avec rattrapage, harnais de tests par captures (env. `DOKURO_*` → ici `CPDP_*`).

### Modèle de rendu (établi, `decompiled/sprite.c`)

- L'original dessine des **quads texturés** : sommets `XYZRHW | DIFFUSE | TEX1` (FVF `0x144`, 28 octets), coordonnées **pré-transformées en écran 640×480**, couleur par sommet, une paire UV. `FUN_008809b0(objet, x, y, variante)` verrouille un vertex buffer, pose les 4 sommets (positions via `FUN_00404370`, UV = sous-rect / largeur `[0x210]` et hauteur `[0x211]` de la texture), `SetTexture`, puis `DrawPrimitive(TRIANGLESTRIP, 2)`. **Alpha blending** activé autour.
- Effacement : `FUN_004019d0(couleur)` → `IDirect3DDevice9::Clear(TARGET [|ZBUFFER], couleur)` (noir `0xFF000000` en début de frame).
- Transposition miniquad : un batch de quads texturés en espace orthographique 640×480, couleur par sommet, blending alpha — généralisation du quad déjà dans `main.rs`.
- **Filtrage** : le jeu ne règle jamais le filtrage des textures (aucun `SetSamplerState`), qui restent au texel le plus proche, le réglage par défaut de Direct3D 9. Le portage fait de même ; seul l'agrandissement final de l'image 640×480 à la fenêtre est lissé.

### État

| Partie | État |
|---|---|
| Fenêtre + vérification des données | en place |
| Boucle 60 Hz à cadence fixe (rattrapage) | **en place** (`main.rs`) |
| Rendu : batch de quads texturés 640×480 + blit letterbox | **porté** (`render.rs`) : mélanges normal, additif, assombrissant et lueur |
| Images → textures (cache par nom) | **porté** (`gfx.rs`) |
| Plein écran sans bordure (Alt+Entrée / F11) | **porté** (Port Kit, `window`) |
| Obfuscation `cpdp_data` (`-100`) | **portée** (`data.rs`), testée |
| `.ghp` (images) = BMP, color-key vert | **décodeur porté** (`bmp.rs`), testé sur les vrais fichiers |
| `.suk` (sons) = Ogg Vorbis | **décodés** (symphonia, `audio.rs`) ; testé sur de vrais fichiers ; table id→son récupérée |
| `key.bin` | **compris**, pas utilisé : les réglages de la manette, du plein écran et du volume (voir `formats.md`) ; le portage a les siens |
| Architecture moteur + machine à états | **cartographiée** (voir plus haut) |
| Machine à états portée : amorçage → logo → titre | **en place** (`game.rs`) ; sous-rects/fondus relevés, vérifiés à l'œil |
| Menu-titre (MODE SELECT) navigable + surligné | **porté** (`game.rs`/`input.rs`) : haut/bas bouclent, EXIT quitte, ARCADE ouvre le sous-menu de la difficulté ; surlignage fidèle vérifié |
| Entrées clavier + manette | **en place** (`input.rs`, manettes du Port Kit, fusionnées dans `main.rs`) ; Start+Select quitte |
| Dessin du match : joueurs, disques, traînées, ombres, repère | **porté** (`matchview.rs`, `body/`, `disc_frames.rs`) ; voir « Le dessin du match » |
| Mixage + sortie audio (cpal, musique + bruitages) | **en place** (`audio.rs`) |
| Sons du titre : BGM + cursor/kettei | **branchés** (`game.rs`) : `bgm_title` en boucle, `cursor.suk`/`kettei.suk` |
| ARCADE → écran de sélection (fond + `bgm_charasel`) | **en place** (`game.rs`) ; fond vérifié à l'œil |
| Sélection 1P : navigation + curseur + emblème + nom | **porté** (`game.rs`) : anneau gauche/droite (adjacence exacte), curseur « 1P » tournant, emblème de stats + **nom** du perso survolé (9 rects relevés/vérifiés), sons cursor/kettei/voix, × → titre |
| Sélection : validation → match | **portée**, en ARCADE comme en VERSUS (deux joueurs, choix du stage) |
| Boucle de jeu, combat au disque | **portée** (`src/engine`) pour les neuf sortes ; voir « Le match dans le jeu » |
| File de sons du jeu (`FUN_00420a90`) + SE/voix de match | **portée** (`sound.rs`), jouée par `game.rs` |

Structure : lib (`src/lib.rs` : couches réutilisables/testables — `disc`, `data`, `bmp`, `render`, `gfx`, `audio`, `input`, `engine`, `body`, `disc_frames`, `matchview`, `world` : la partie et ses écrans, `game` : ses fichiers, ses sons et son dessin…) + binaire (`src/main.rs`), sur le Port Kit. Tests via `cargo test` ; ceux qui lisent les données ne tournent que si l'**image CD de dev** (`*.bin`) est à la racine (ignorée par git), comme l'ISO chez Dokuro-chan.

Accès aux assets (comme Dokuro lit l'ISO) : le joueur fournit **un fichier**, l'image CD `.bin` (MODE2/2352). `disc.rs` y trouve l'installeur `CPDP_MBB.EXE` (ISO9660), lit son **SFX ZIP** (`CPDP&MBB2/game_data/cpdp_data/<...>`, inflate par `miniz_oxide`) sans tout extraire ; `data.rs` déobfusque (`-100`). Rien à extraire à la main.

## Différences voulues avec l'original

Aucune ne touche au déroulement d'un match ; les corrections qui y touchent sont dans la section suivante.

- **Le système** : Windows et Linux, OpenGL à la place de Direct3D 9, sans FMOD ; les fichiers du jeu se lisent dans l'image CD, sans installation.
- **L'affichage** : la fenêtre s'agrandit, l'image de 640 × 480 gardant ses proportions entre deux bandes noires ; elle s'ouvre centrée ; plein écran sans bordure (Alt+Entrée ou F11), retenu d'une fois à l'autre.
- **La sauvegarde** : `save.json`, dans `Documents\My Games\Crazy Power Disc Perfect` (`~/.local/share` sous Linux), ou dans `saves` à côté de l'exécutable si un `portable.txt` y est. Elle a quatre groupes : `settings` (l'affichage), `stats` (le boss), `online` (le relais, le salon et l'adresse tapés en dernier) et `assets` (`path`, le chemin de l'image CD si le joueur en donne un, et `checked`, sa marque une fois vérifiée).
- **Les commandes** : au clavier, joueur 1 aux flèches et Z, X, C, joueur 2 à W, A, S, D et J, K, L ; manettes Xbox, à la croix comme au stick, Start+Select pour quitter.
- **Le boss** se débloque en finissant l'ARCADE (`progress.rs`). Dans le jeu, il faut un score que seul l'autre jeu du disque, *MBB2*, peut écrire.
- **D'un match à l'autre**, l'horloge de l'IA et les anneaux de commandes repartent de zéro ; le jeu les garde.

## Erreurs du jeu corrigées

Le jeu a un exemplaire de code par côté, et celui du joueur 1 garde par endroits le mauvais joueur ou le mauvais sens. Le portage corrige ce qui se trompe de cible ou de sens, et ce qui ne peut pas arriver. Chaque erreur a un nom (`Flaw`, dans `engine/flaws.rs`) qu'on retrouve à l'endroit du code où elle agit. Un match les corrige toutes (`Flaws::NONE`) ; le banc les remet toutes (`Flaws::ALL`), pour comparer au jeu tel qu'il est. « Joueur 0 » est celui de gauche, « joueur 1 » celui de droite.

Dans le déroulement du match :

| Nom | Sortes | Dans le jeu | Corrigé |
|---|---|---|---|
| `FrozenPlayer` | 1 à 4 | L'arrêt des coups spéciaux (`+0x21a5c`, `+0x21a60`) tombe toujours sur le même joueur : le 1 pour jet (`0x8c`, `0x96`) et la sorte 2 (`0x96`), le 0 pour les sortes 3 (tirs) et 4 (`0x6e`) | L'adversaire pour jet et la sorte 2, le lanceur pour les sortes 3 et 4 : ce que fait le joueur 0 |
| `StoppedPlayer` | 6, 9 | Un missile (`FUN_00466fb0`) ou la boule de feu (`FUN_00889bb0`) qui touche le joueur 0 arrête la course du joueur 1 | Le joueur touché |
| `RemoteCharge` | 2 | Le disque téléguidé, tiré ou lobé, remet à 1 la charge du joueur 1, même quand il a touché le joueur 0 | La charge du joueur touché |
| `ForeignRing` | 1 à 6 | Certains lancers du joueur 1 (`0x2e` ; aussi `0x26`, `0x27`, `0x2a`, `0x2b` selon la sorte) lisent ses touches avec le code du joueur 0 et avancent son anneau ; le super de la sorte 6 en joueur 0 lit les siennes avec le code de la sorte 9 (`FUN_007f2170`) | Chacun lit et avance le sien |
| `DiveBrake` | 7 à 9 | Un rattrapage en plongeon freine le joueur 1 quand il va vers le filet | Quand il va vers son but |
| `Recoil` | 2, 5, 8, 9 | Le joueur 1 recule vers la gauche, donc vers le filet : sorte 2 `0x78`, sorte 5 `0x78`, sorte 8 `0x78` et `0x96`, sorte 9 téléportation et boule de feu | Vers son but |
| `CurveStart` | 1 à 7 | Des courbes du joueur 1 partent à l'envers pendant une image (`0x2a`, `0x2b` ; spirale vers le bas de la sorte 5) ; celle de la ruée de la sorte 2 (`0x67`, `0x68`) a aussi son élan à l'envers | Vers l'adversaire |
| `WallStart` | 9 | Le mur qui finit les rayons (`0xab`) du joueur 1 part vers son propre but, puis se retourne | Vers l'adversaire |
| `CpuRush` | 7 | L'ordinateur prend la gauche pour la droite dans quatre de ses huit ruées : il court d'un côté et frappe de l'autre | L'état suit la course |
| `CpuCorner` | toutes | L'ordinateur au filet ne vise jamais le coin du bas : la limite est écrite `bas + 90`, hors du court | `bas − 90`, comme en haut |
| `RemovedObstacle` | 9 | Quand un obstacle se retire (`FUN_00886de0`), le suivant bouge deux fois dans l'image ; le dernier bouge encore, une fois retiré | Un obstacle retiré ne bouge plus |

Au son et à l'image :

| Nom | Sortes | Dans le jeu | Corrigé |
|---|---|---|---|
| `LostCry` | 4, 5, 7, 8 | Le cri du tir en tenue (100, et `0x65` pour la sorte 5) ne sonne jamais : il attend une image que le compteur, qui avance de deux, saute | Il sonne à l'image suivante |
| `ForeignEffects` | 1 à 9 | Des coups du joueur 1 émettent leurs effets dans les réserves du joueur 0 (gerbes d'impact, éclats de la sorte 8, rayons du super en l'air) ou de la scène | Dans les siennes |
| `HaloPull` | 2 | La sorte 2 en joueur 1 entraîne les anneaux `0x1d` du joueur 0 | Les siens |
| `RemoteRays` | 2 | Les traits `0x23` (réserve `+0xf5bc`) du disque téléguidé du joueur 1 meurent aussitôt | Ils suivent le disque |
| `TrailOwner` | 7 à 9 | Les coups du joueur 1 allument la traînée du joueur 0 | La sienne |
| `OpaqueTrail` | 7 | La traînée du joueur 1 est blanche et opaque (`FUN_00716280`) | Bleue et translucide |
| `Flair` | toutes | Des éclairs, gerbes et fumées du joueur 1 gardent le sens ou la place de ceux du joueur 0 ; la sorte 6 a en plus une hauteur de 180 au lieu d'un angle, 17° pour 170° et deux écarts échangés | En miroir |
| `FlyingSparks` | toutes | Les étincelles d'un disque volant contre un mur suivent la direction du disque principal | La sienne |
| `ShockTimer` | 3 | L'onde `0x26` du joueur 1 lit son âge à la même place d'une autre réserve (`+0xa888`, `FUN_00458230`) : elle ne s'anime pas | Son propre âge |
| `SuperSheet` | 4 | L'élan `0x79` du joueur 1, et une image de son plongeon (`0x15`), se dessinent sur une feuille du joueur 0, donc avec l'image d'une autre sorte | Sur la sienne |

**Laissé tel quel**, faute de pouvoir dire si c'est voulu : les écarts de réglage entre les deux joueurs (la fenêtre de 2 images de A chez jet en joueur 1 au lieu de 10, les poids, les angles, les délais, les compteurs que le joueur 1 ne remet pas à zéro), l'élan en x des courbes ordinaires, la boîte d'un pixel du mur de la sorte 9, la jauge comptée deux fois par le coup reçu de la sorte 5, les coups que l'ordinateur ne tire jamais, et la réserve choisie par les effets que le disque émet seul.

**Le jeu plante** quelquefois : une division par zéro (`00434adb`) et des boucles sans fin arrêtent le vrai exe ; le portage continue.

## Le moteur de combat : clés de lecture

Les combattants semblaient intransposables : le pseudo-C montrait des appels `FUN_008cf5cc()` **sans argument**. En cause, le code x86 MSVC : la conversion flottant→entier passe par le helper **`ftol`**, qui prend son opérande **sur la pile du coprocesseur (`ST0`)** et non dans un registre ; Ghidra ne le propageait pas. Le `rand()` du jeu (`FUN_008cf6fd`) posait le problème inverse : 0 argument, mais Ghidra lui en inventait. `Tools\SetHelpers.java` corrige les deux (prototype + renommage `ftol` / `game_rand`), lancé une fois après l'import par `decompile.bat` ; depuis, chaque cerveau se lit en entier.

### Le vocabulaire partagé

Chaque état de chaque sorte s'écrit avec le même petit vocabulaire de fonctions du moteur. `NameEngine.java` les renomme dans Ghidra.

| Fonction (origine) | Nom donné | Rôle | Côté Rust |
|---|---|---|---|
| `FUN_008cf5cc` | `ftol` | conversion flottant→entier (MSVC, via `ST0`) | `as i32` |
| `FUN_008cf6fd` | `game_rand` | `rand()` du jeu (LCG MSVC), sur une graine (`DAT_008fd820`) à 1 au lancement et jamais réensemencée : `srand` n'est pas appelé | `rng.rs` |
| `FUN_0044d240` / `FUN_0044d280` | `cosf_deg` / `sinf_deg` | `cos` / `sin` d'un angle en radians, passés en `double` | `engine::math` |
| `FUN_00420ff0` | `input_for` | bloc d'entrées du joueur (`j*0x98 + base`) : octets `[0..3]` haut/bas/gauche/droite, `[4..6]` A/B/C | `input::Buttons` |
| `FUN_00548ee0` | `resolve_move` | entrées → état + vitesse, anneau des commandes | `engine::fighter::resolve` |
| `FUN_00401b20` | `collide_box` | chevauchement au sol + écart en hauteur | `engine::collide_box` |
| `FUN_00413470` | `sound_push` | pousse un id de son dans la file (`+0x5e70`, 32 places : les 31 premières pour les sons, la dernière pour la musique) | `sound::SoundQueue::push` |
| `FUN_004134d0` | — | demande une musique : la 32ᵉ place de la file, si elle est libre | `SoundQueue::push_music` |
| `FUN_00420a90` | — | en fin d'image, joue les 32 places (`FUN_00830960`) et efface leur drapeau ; l'id de la 32ᵉ reste : c'est la musique en cours | `Game::play_queued` |
| `FUN_00420bf0` | — | arrête la musique en cours (`FUN_0082f9a0` → `StopEx` DirectMusic) | `Audio::stop_music` |
| `FUN_00420b00` | — | demande la musique du combat selon `App +0x120` : `0x192`..`0x194`, `0x196`..`0x19a` (3 = boss, 7 = boss2) | `sound::match_music` |
| `FUN_0046b080` / `FUN_0046f410` / `FUN_00473790` | `fx_emit` / `fx_emit_p1` / `fx_spawn` | effets typés : chaque type a sa plage dans une réserve, une par joueur et une pour la scène | `engine/effects.rs`, dessin `effects_view.rs` |
| `FUN_00413360` | `fx_emit_a` | banc de 500 particules (`+0x15f9c`) | `particles.rs` |
| `FUN_00413250` | `fx_emit_b` | second banc de 500 particules (`+0x1adbc`), vivant 20 images (`FUN_0045f240`, `FUN_0045f2a0`) | `particles::DriftBank` |
| `FUN_00892c00` / `FUN_008940c0` | — | la file d'affichage : une réserve par catégorie, et sa vie | `engine/overlays.rs` |
| `FUN_00495bc0` | — | prédiction du disque sur n images | `Match::predict_disc` |
| `FUN_00495a80` | `disc_shadow` | point de chute du disque | `Match::disc_shadow` |

### Les cerveaux par sorte

`players_update` (`FUN_004170f0`) appelle, pour chaque joueur, le cerveau puis la physique de sa sorte, sauf pendant son gel. Les cerveaux du joueur 1 par sorte (second joueur / ordinateur) : 1 (jet) `FUN_0054cc60` / `005643e0`, 2 `004d9860` / `004f9ed0`, 3 `005aca60` / `005c3ec0`, 4 `0060d9a0` / `00625d00`, 5 `00667c80` / `0067d750`, 6 `006c9db0` / `006e5ca0`, 7 `00732950` / `00749420`, 8 `00794800` / `007abc30`, 9 `007f68a0` / `0080ff50`. Les décisions de l'ordinateur des autres sortes sont `FUN_00512330`/`00517ce0`, `005d4570`/`005d9a70`, `00636ca0`/`0063bf30`, `0068ca70`/`00691820`, `006fa930`/`006ffa80`, `00759470`/`0075e660`, `007bbef0`/`007c0f70`, `00822320`/`00827a70` (les équivalents de `FUN_00574b20` / `FUN_0057a0b0` de jet).

### Le parcours d'ARCADE et le niveau de l'ordinateur (porté, `screens.rs`)

- **Le niveau** = `Match +0x2bec`, posé par `FUN_00421920` au chargement de chaque match d'ARCADE (`FUN_0041ee00`, état 5), selon le choix du sous-menu ARCADE (`App +0xe8`) et le nombre d'adversaires battus (`App +0xf0`). Plus il est petit, plus l'ordinateur agit vite et souvent : le sous-menu est le choix de la difficulté, de l'option 0 (la plus facile) à l'option 2. Les niveaux, du premier au sixième match (le boss) : EAZY 18, 17, 17, 16, 15, 15 ; NORMAL 15, 14, 13, 12, 11, 10 ; HARD 11, 9, 8, 7, 6, 6. Le portage joue le premier match du parcours, au premier niveau de la difficulté choisie. `FUN_0041ee00` tire aussi l'adversaire, parmi les huit personnages pas encore affrontés (`App +0xf5..+0xfc`), le boss au sixième, puis le stage (`rand() % 6`) et sa musique.

  | `+0xe8` | 1ᵉʳ | 2ᵉ | 3ᵉ | 4ᵉ | 5ᵉ | 6ᵉ (sorte 9) |
  |---|---|---|---|---|---|---|
  | `0` | 18 | 17 | 17 | 16 | 15 | 15 |
  | `1` | 15 | 14 | 13 | 12 | 11 | 10 |
  | `2` | 11 | 9 | 8 | 7 | 6 | 6 |

- **Le parcours** (`FUN_0041ee00`) : les 5 premiers adversaires sont tirés au hasard parmi les sortes 1 à 8 pas encore affrontées (drapeaux `App +0xf5..+0xfc` ; la sorte du joueur n'est pas exclue), le 6ᵉ est toujours la sorte 9 ; le stage est tiré au hasard (`rand % 6`, `FUN_004210d0`) ; `App +0x120` (l'index de la musique du combat) vaut 3 contre la sorte 6, 7 contre la sorte 9, sinon un index par stage (`0,1,2,4,5,6`).
## Le nouveau moteur (`src/engine`) : transcrit fonction par fonction

Le cerveau ordinateur de jet n'est pas une couche posée sur le combattant : c'est sa machine à états complète, où seul `resolve_move` est remplacé par une décision. Il faut donc d'abord porter jet en entier. `src/engine` le fait **fonction par fonction**, sur une structure `Match` qui reprend les champs de l'objet de match d'origine (noms de Ghidra, offsets en commentaire).

Établi en le faisant (et faux dans le portage actuel) :

- **Précision des calculs** : le jeu crée son device Direct3D sans `D3DCREATE_FPU_PRESERVE` (`FUN_00401600`, drapeaux `0x40` puis `0x20`). Le FPU x87 tourne donc en simple précision : chaque opération s'arrondit comme un `f32`. Seuls `cos`, `sin`, `atan2` et `sqrt` passent en `double` par la bibliothèque C.
- **Le facteur degrés → radians `+0x21a54` vaut `0x3c8ee7a7` = 0,017444445 = 3,14 / 180**, posé à la construction du match (`mov [edx+0x21a54], imm`, trouvé dans le code machine). Ce n'est pas π / 180. `FUN_00413510` (l'angle vers un point) divise par la même valeur (`DAT_008dc2d4`).
- **`collide_box` accepte un écart en hauteur égal à la portée** (`|dz| <= portée` ; Ghidra écrit `a < b != (a == b)` pour `a <= b`, et `a < b == (a == b)` pour `a > b`).
- **La marche de jet est dans les états `1` à `8`, à la vitesse 5** (`DAT_008dc4dc`). Les états `0xb` à `0x13` sont **le saut (B)** : 3 au sol dans la direction tenue, un élan vertical `speed` de 12 (sur place) ou 11,5, dont la physique retire 0,7 par image avant de l'ôter à `z`, et l'état 10 à la retombée (son 3).
- **Une commande reconnue efface l'anneau des boutons** (`FUN_004960c0` : `+0x1410` compté depuis le match = `+0x1408` du bloc joueur), pas celui des directions. Au joueur 0, les coups `↓↑C` et `C` de l'état prêt ne l'effacent pas.
- **Ce que l'état prêt fait de chaque commande** (`resolve_move` mode `< 10`) : `↓↑C` → `0x62` (ou `0x8c` si le compteur d'animation dépasse 100, qui le paie), `C` → `0x62` (ou `100`, au-dessus de 40), B → saut, A → plongeon `0x15..0x1c` à la vitesse 22 (A sans direction : `0x32`), rien → marche `1..8`. Les autres modes sont détaillés dans `src/engine/fighter/resolve.rs`.

Porté et testé : les maths (`engine/math.rs`), le bloc joueur et son anneau (`engine/player.rs`), le disque (champs), la prédiction du disque `FUN_00495bc0` et `disc_shadow`, `collide_box`, `resolve_move` de jet en entier (`engine/fighter/resolve.rs`), `jet_get_hit` et la gerbe d'impact `FUN_0054c7c0` (`engine/fighter/hit.rs`, la gerbe dans `engine/jet/specials.rs`), **le cerveau `FUN_005349b0` en entier** (`engine/fighter/brain.rs`, `throws.rs`, `receive.rs`, `moves.rs` ; ses coups spéciaux dans `engine/jet/specials.rs`), **sa physique `jet_physics`** (`FUN_005457d0`, `engine/fighter/physics.rs`, ses coups dans `engine/jet/physics.rs`) et **le lâcher du super**, commun aux neuf sortes (`FUN_00496110` au sol, `FUN_0049a810` en l'air, `engine/supers.rs`).

Ce que le cerveau a appris de plus :

- **Le super lancé dépend du disque rattrapé.** Le code de super du joueur est l'état du disque au rattrapage, et le lâcher choisit le super d'après lui : on renvoie le super du coup reçu. Un code sans super (dont ceux de `FUN_004a1f00`/`FUN_004a1fa0`) remet le disque au repos, et le joueur fait un lancer ordinaire.
- **L'image du cri coupe le cerveau.** Dans les lancers `0x28..0x2d`, l'image où part le cri (sons 0..2, 0x39/0x3a), le cerveau s'arrête : ni compteur ni coup reçu cette image-là.
- **La préparation d'un lancer chargé avance selon la charge** : une image de plus quand le sous-compteur atteint `(charge − 1) × facteur` (10, 18 ou 17,5 selon le lancer), deux images par image à charge 1. Un lancer faible fige le joueur plus longtemps (la charge remonte de 0,1 par image jusqu'à 2).
- **Reculé derrière sa propre ligne de but après un rattrapage**, le joueur est projeté et le disque est posé en `x = 0` : le but est pour l'adversaire (sauf ruée, droite tenue).
- **A sans direction (`0x32`) est une parade** qui renvoie le disque ; C à l'état prêt (`100`) et en saut (`0x6e`) sont des frappes au vol ; C en tenue avec une charge entamée (`0x82`) lance trois disques en éventail (le disque principal et deux disques volants).

- **La physique tient le joueur 0 entre la ligne de but gauche et le bord gauche du filet** (`+0x15f48`), à 30 près, par sa boîte de portée (celle d'avant le déplacement de l'image) ou par sa position selon l'état. Les plongeons s'arrêtent contre les murs (états `0x1e..0x21`, son `0xe6`, éclats `+0x15f64`/`+0x15f6c`/`+0x15f74`). Le compteur d'animation, qui sert de jauge aux coups spéciaux, est borné à [0, 100] et rapporté à 1 dans `+0x50`.
- **La frappe du `↓↑C` renvoie le disque droit sur le joueur 1** (codé en dur dans la physique du joueur 0), à la vitesse `5 + charge` : chaque appui sur A pendant la montée du disque ajoute 3.

Porté ensuite, et branché dans l'image de match :

- **le cerveau du disque** (`FUN_0042b8c0` puis `FUN_0043ad80`, `engine/disc_brain.rs`) pour les états que jet produit, et **le score des stages 0 à 2** (`FUN_0086a9a0`, `engine/stage.rs`) ;
- **les disques volants** (`discs_timers` `FUN_0044d2c0`, `discs_physics` `FUN_0044db90`, `engine/flying.rs`). Le jeu y touche deux fois le disque principal : l'état 9 fait tomber le disque principal au lieu du volant, et les rebonds sur la ligne de but posent la gravité du disque principal à 0,28. C'est repris tel quel ;
- **le pool d'objets** (`FUN_00466b70`, `FUN_00466ba0`, `engine/items.rs`) : les gros débris éclatent en trois petits en touchant le sol ;
- **la manche** (`round_flow`, `round_serve`, `engine/round.rs`) ;
- **le déroulé du match** (`FUN_00406b80`, `engine/flow.rs`) : présentation, échange en 15 points, chrono de 999 décompté toutes les 4 images, manche donnée au chrono (aux deux à égalité), deux manches gagnantes, manche décisive au premier point après deux égalités ;
- **l'image complète** (`engine/frame.rs`) : `step` enchaîne la caméra, le score du stage, `match_update` (`players_update` avec le gel, `players_trail`, disques volants, objets, manche, cerveau du disque, vieillissement des effets), puis le déroulé. La traînée de chaque joueur (`+0x4c34`, `+0x5030`) et ses drapeaux (`+0x543c`/`+0x543d`, `+0x542c`/`+0x5430`, `+0x5434`/`+0x5438`) sont tenus par joueur, comme les écrit le cerveau ordinateur de jet pour le joueur 1. Un match entier tourne jusqu'à sa fin.

### Le joueur 1 : un second exemplaire du code, pas un miroir

Le jeu n'a pas de code « par joueur » : chaque sorte a un exemplaire de son cerveau et de sa physique pour chaque côté, écrits à la main. Pour jet : `FUN_005349b0` + `resolve_move` (`FUN_00548ee0`) + `FUN_005457d0` pour le joueur 0 ; `FUN_0054cc60` + `FUN_00560930` (second joueur) ou `FUN_005643e0` + l'IA `FUN_00574b20` (ordinateur), et `FUN_0055d1c0` pour le joueur 1 ; `jet_get_hit` est commun. Le portage garde un seul code par état, qui porte le côté (`fighter::side`) et reprend chaque écart du jeu, signalé sur place, sauf les erreurs corrigées (« Erreurs du jeu corrigées »). Établi en comparant les exemplaires (diff normalisé) :

- **Chaque joueur a son anneau de commandes** : `DAT_008fea14` pour le joueur 0, `DAT_008fea1c` pour le joueur 1. Le doc disait l'index commun aux deux joueurs : c'est faux. Seule exception, la relance B (`0x2e`) du second joueur lit ses entrées avec l'exemplaire du joueur 0, et avance l'anneau du joueur 0 (`ForeignRing`, corrigé).
- **Les commandes du joueur 1** (`FUN_0054c970`) échangent gauche et droite, et ne laissent à A qu'une fenêtre de 2 images (10 pour le joueur 0).
- **Le cri du lancer** a un drapeau par exemplaire (`DAT_008fea10`, `…18`, `…20`). Les effets du joueur 1 passent par `FUN_0046f410` (sa plage de chaque réserve), sauf les rayons du super en l'air.
- **Écarts de jeu** : au joueur 1, `↓↑C` et C à l'état prêt effacent l'anneau des boutons ; le lancer triple garde une charge nulle ; la courbe basse paie la jauge avant de borner la charge ; les lancers chargés, courbes et la relance A ne remettent pas le compteur du disque à zéro ; le smash sauté ne replace pas le disque devant lui ; la frappe peut le toucher dès le début de l'image ; il n'est plus touchable après le smash sauté ; son balayage frappe à 40 de hauteur (50 au joueur 0) et lance le disque en `0x68` (`0x66`) ; la frappe du `↓↑C` pèse 30 (20) ; projeté derrière sa ligne, il repart à l'échelle 1 et le disque est posé en `x = 640`.
- **Les coups spéciaux gèlent toujours le joueur 1** (`+0x21a60`), qu'ils soient du joueur 0 ou du joueur 1 lui-même ; la charge du `↓↑C` gèle bien l'adversaire (`FrozenPlayer`, corrigé).
- **La physique** tient le joueur 1 entre le bord droit du filet et la ligne de but droite, mais par sa position (et non sa boîte) en tenue, en parade et au super ; son pas de frappe part vers l'avant ; son rebond au sol a des bords stricts ; son plongeon teste le haut et le bas même après avoir heurté le filet, et fait vibrer le filet en butant sur sa propre ligne de but.
- **Le cerveau ordinateur** lit `ai_move` (`+0x2bd8`) au lieu des directions, et chaque coup la lit à sa façon : une grille 3 × 3 (ligne : haut / milieu / bas, colonne : avant / centre / arrière) pour les lobs, une liste de cinq directions pour le lancer chargé, 1 haut / 2 bas pour les autres ; le lancer triple et les lâchers de super la retirent au hasard. Il a ses propres lâchers de super (`FUN_0049c690`, `FUN_004a0360`), ne lit rien pendant la ruée, tire sa charge au hasard après le `↓↑C`, et finit son image par une réaction au disque `0x6b` (`cpu_tail`) que certains états sautent. Sa décision vise par l'angle vers une cible (le point prévu du disque, le plus souvent), ramené à huit secteurs de 45 degrés ; elle n'écrit pas d'anneau de commandes. Sa patience (niveau + 10 + un écart tiré toutes les dix images) règle le temps qu'il laisse au disque posé avant d'y réagir, et toutes les 240 images il choisit d'attendre au fond (mode 0) ou de monter au filet (mode 1).
Écarts connus :

- **L'IA est transcrite** (`engine/ai.rs`, tronc commun de `FUN_00574b20` pour jet, `FUN_00512330` pour la sorte 2 et `FUN_005d4570` pour la sorte 3, avec les cas jet et sorte 2 de leurs parades `FUN_0057a0b0` et `FUN_00517ce0`, identiques ; leur `switch` porte sur la sorte de l'adversaire moins un) ; face à un joueur 0 immobile, elle rattrape, tient et gagne le match 2 à 0. Ses parades contre les sortes 2 à 9 le sont aussi. Ne le sont pas ses lâchers de super `FUN_0049c690`/`FUN_004a0360` : **le jeu ne les atteint jamais**, la décision écrasant dans la même image le choix `0x46`/`0x47` par un lancer ou une relance (seule reste la remise au repos du disque). Les sortes 2 à 9 sont portées, avec leur ordinateur (voir la section de chacune).


### Le moteur commun et le profil de chaque sorte

Le jeu a un exemplaire complet du combattant par sorte et par joueur. Le portage écrit une seule fois ce qu'ils ont en commun (`engine/fighter`, d'après jet, confronté à la sorte 2). Ce qui distingue une sorte est dans son profil (`fighter/profile.rs`) : ses constantes, ses écarts de code sous forme de drapeaux nommés, et trois points d'entrée vers son module (`Moves` : ses états propres dans le cerveau et la physique, ses commandes). Chaque sorte a son module (`engine/jet`, puis `engine/kind2` à `engine/kind8`). L'ordinateur suit le même modèle : `engine/ai.rs` est le tronc commun des décisions, le groupe `Cpu` du profil en porte les écarts (marges, drapeaux) et les coups propres de la sorte (`jet/cpu.rs`, `kind2/cpu.rs`, `kind3/cpu.rs`) ; ses vitesses et ses boîtes sont celles du joueur.

### La sorte 2

Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_004b8420` / `FUN_004d95b0`, le cerveau `FUN_004b86d0` / `FUN_004d9860`, la lecture des entrées `FUN_004d57f0` / `FUN_004f6130`, la physique `FUN_004d1880` / `FUN_004f21d0`, l'ordinateur `FUN_004f9ed0`, sa décision `FUN_00512330` et sa parade `FUN_00517ce0`. Son cerveau, son ordinateur, sa physique et les états du disque de ses coups (`0x6a` à `0x6c`, `0x6f` à `0x74`) sont portés, comme son corps (`FUN_004a2040` / `FUN_004ad230`, traînée `FUN_004a7c00` / `FUN_004b2df0`, feuilles `C_*` et `J_03` de jet, chargées par `FUN_00409bd0` / `FUN_00409c40`) et sa bannière (`FUN_004a76c0` / `FUN_004b28b0`, `CUT_IN_C`).

- La parade de l'ordinateur contre elle (cas 2 de `FUN_0057a0b0`) : pendant son disque téléguidé (état `0x97` du joueur 0), il s'écarte selon l'angle du disque prévu vers lui et sa place (à 80 du fond, des murs, du filet), à pied ou une fois sur `7 × niveau + 10` en plongeon ; sur le lancer piloté (disque `0x6a`) passé le filet, il plonge à 100 devant le disque, à ±30° ; sur le disque `0x97`, vers lui à ±45° ou vers sa position prévue 8 images plus loin. Une branche compare un tirage `% 2` à 2 et 3 : elle ne change rien.
- Les états `0x8f` et `0x90` ne sont écrits par aucun code : ils ne sont pas portés.
- La glisse retourne les traînées de lancer (type 5) à chaque rebond, la courbe les efface ; c'est vrai pour toutes les sortes.
- La réserve `0xf5bc` (type `0x23`) ne vit qu'avec les états du disque du joueur 0 : les traits du joueur 1 meurent aussitôt (`RemoteRays`, corrigé).
- Son cerveau ordinateur passe au plongeon le mode `0x3c` (le joueur, `0x46`), et à ses coups les tranches `0x46` à `0x78` de sa décision. Il s'y dirige à la boussole de `ai_move` (1 vers la droite, sens horaire jusqu'à 8), pousse de 1 même en l'air, relâche C au hasard et tire ses lâchers.
- Il ne tire jamais le disque téléguidé : la condition (`rand % 50 + 6 × niveau == 0`) est fausse aux niveaux du jeu (6 à 18).

### La sorte 3

Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_005947b0` / `FUN_005ac770`, le cerveau `FUN_00594aa0` / `FUN_005aca60`, la lecture des entrées `FUN_005a8c70` / `FUN_005c03c0`, la physique `FUN_005a57c0` / `FUN_005bcf20`, l'ordinateur `FUN_005c3ec0`, sa décision `FUN_005d4570` et sa parade `FUN_005d9a70`. Son cerveau, son ordinateur, sa physique et les états du disque de ses coups (`0x75` à `0x7c`) sont portés, comme son corps (`FUN_00581590` / `FUN_0058aea0`, traînée `FUN_005864e0` / `FUN_0058fdf0`, feuilles `D_*` et `J_03` de jet, chargées par `FUN_00409cb0` / `FUN_00409d20`) et sa bannière (`FUN_00585fa0` / `FUN_0058f8b0`, `CUT_IN_D`).

- Son plongeon a sa propre forme (`kind3/dive.rs`) : il pare d'abord, rattrape ensuite, et finit en reprise dans une secousse.
- Le super (disque `0x79`) creuse un cratère (`0x7a`) ; l'effet `0x27` y crache de la fumée pendant 30 images et rallonge l'arrêt sur image de 2 toutes les deux images (`FUN_00460fa0`).
- Le rebond du lob (`0x7c`) renverse qui se trouve dans le camp d'en face.
- Son corps tire au hasard son image aux états 200 et 202 (`rand() % 3`) : le dessin reçoit le générateur du match, comme pour le tremblement.
- La parade de l'ordinateur contre elle (cas 3 de `FUN_0057a0b0`) : sur la frappe (disque `0x78`), il plonge selon le secteur du disque ; sous le super (`0x79`), il gagne le milieu de son camp, ou plonge au hasard.

### La sorte 4

Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_005f4850` / `FUN_0060d6b0`, le cerveau `FUN_005f4b40` / `FUN_0060d9a0`, la lecture des entrées `FUN_006098b0` / `FUN_00621f00`, la physique `FUN_006064d0` / `FUN_0061eb20`, l'ordinateur `FUN_00625d00`, sa décision `FUN_00636ca0` et sa parade `FUN_0063bf30`. Tout est porté, avec les états du disque de ses coups (`0x7d` à `0x80`), son corps (`FUN_005e0f50` / `FUN_005eabd0`, traînée `FUN_005e6050` / `FUN_005efcd0`, feuilles `T_*` et `J_03` de jet, chargées par `FUN_00409d90` / `FUN_00409e00`) et sa bannière (`FUN_005e5b10` / `FUN_005ef790`, `CUT_IN_T`).

- C et une direction, prêt : l'élan (`0x78` à `0x7f`, huit directions, 30 de jauge) ; il rattrape le disque en chemin (disque `0x80`).
- →←C en tenant le disque : le super (`0x8c`), qui plane (`0x7f`) puis fonce (`0x80`) ; l'ordinateur le dirige vers le milieu.
- ↓↑C en saut : la charge (`0x96`), qui garde la jauge pleine 1 500 images ; la pose de fin de manche (200) la perd.
- Son corps tire des images au hasard (`rand() % n`) : `gen_body_sprites.py` les transcrit en tirages sur le générateur du match.
- La parade de l'ordinateur contre elle (cas 3 du `switch`) : sous le super qui plane (`0x7f`), il se place à la hauteur du disque ; une fois en trombe (`0x80`), il saute parfois vers lui.

### La sorte 5

Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_00651170` / `FUN_006678a0`, le cerveau `FUN_00651550` / `FUN_00667c80`, la lecture des entrées `FUN_00663ce0` / `FUN_00679b90`, la physique `FUN_00661220` / `FUN_00677070`, le coup reçu `FUN_006608f0`, l'ordinateur `FUN_0067d750`, sa décision `FUN_0068ca70` et sa parade `FUN_00691820`. Tout est porté (`engine/kind5/`), avec les états du disque de ses coups (`0x81` à `0x86`), son corps (`FUN_00643410` / `FUN_0064a2c0`, traînée `FUN_00646e30` / `FUN_0064dce0`, feuilles `H_*`, `J_02` et `J_03` de jet, chargées par `FUN_00409e70` / `FUN_00409ee0`) et sa bannière (`FUN_006468f0` / `FUN_0064d7a0`, `CUT_IN_H`).

- Elle a dix blocs de commande, et non huit. Coups en tenue : ↓→C et ↑→C, la spirale (100, `0x65`, disque `0x81`) ; C, le créneau (`0x6e`, disque `0x82`) ; ←→C, le super (`0x8c`, disque `0x85`). Au rattrapage : C, la frappe en saut (`0x78`, disque `0x83`) ; ←→C, le marteau (`0x96`, disque `0x84`). Les ordinaires coûtent 25 de jauge.
- Le super ne se rattrape pas ; paré, il passe à `0x86`, repart, puis revient sur celui qui l'a paré.
- Son coup reçu ajoute deux fois 20 à la jauge de l'adversaire ; ses coups en tenue appellent la copie de jet, qui ne l'ajoute qu'une fois.
- L'ordinateur ne teste pas le coup reçu pendant ses six coups propres, et ne les charge pas.
- La parade contre elle (cas 4) : dans son camp, il plonge sur les disques `0x83` et `0x84`.

### La sorte 6

Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_006ac960` / `FUN_006c9920`, le cerveau `FUN_006acdf0` / `FUN_006c9db0`, la lecture des entrées `FUN_006c5b60` / `FUN_006e1ee0`, la physique `FUN_006c25a0` / `FUN_006de940`, le coup reçu `FUN_006c1ca0`, l'ordinateur `FUN_006e5ca0`, sa décision `FUN_006fa930` et sa parade `FUN_006ffa80`. Tout est porté (`engine/kind6/`), avec les états du disque de ses coups (`0x87`, `0x88`), son corps (`FUN_00698d00` / `FUN_006a2b30`, traînée `FUN_0069dee0` / `FUN_006a7d10`, feuilles `B_*`, chargées par `FUN_00409f50` / `FUN_00409ff0`) et sa bannière (`FUN_0069d9a0` / `FUN_006a77d0`, `CUT_IN_B`).

- Elle a onze blocs de commande. À l'état prêt : C, le rayon (100, 50 de jauge) ; ↓↑C, le surrégime (`0x8c`, 100). En tenue : C, le foret (`0x6e`, 30, disque `0x88`) ; →↑←↓→C, le super (`0xa2`, `0xa0`, `0xa1`, 100). Au rattrapage : C, le tir au sol (`0x78`, 20, disque `0x87`) ; ←→C, le pilonnage (`0x96`, `0x97`, 100).
- Ses lancers vers le haut et vers le bas ont leurs états (`0x2e`, `0x2f`) ; sa relance B est en `0x26`. Son plongeon pare le disque ses trois premières images, comme celui de la sorte 3.
- Le surrégime (`+0x6c`, son compteur `+0x90`) dure 899 images : l'adversaire saute une image quand le sous-état de la sorte 6 est pair, et sa jauge à elle reste vide.
- Le super tire des missiles, le pool de 50 (`+0x41e8` ; touche `FUN_00466fb0`, vol `FUN_00467930`, dessin `FUN_0046a980` puis `FUN_0046a380`), et un rayon (`+0x4c10`, `FUN_00467e80`), tous dans `kind6/missiles.rs`.
- Le pilonnage dirige une mire (effet `0x3c`, `FUN_00463000`, `FUN_00463060`) et tire des obus (`0x39`, `FUN_00461c00`, `FUN_00462010`) qui explosent (`0x3a`, `FUN_00462bb0`) : `kind6/shells.rs`. Un obus range sa vitesse à la place de la teinte ; l'explosion renverse le joueur de son côté du filet, quel qu'il soit.
- Les halos et le sceau du surrégime, et la mire, sont dessinés au sol par `FUN_0086ae20` (`effects_view::draw_floor`) ; les halos prennent les places 80 à 99 de la réserve `+0xc04c`, qu'aucun type ne parcourt.
- La parade contre elle (cas 5) : il suit le disque `0x88`, et plonge sans arrêt sous le pilonnage.

### La sorte 7

Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_0071b020` / `FUN_00732660`, le cerveau `FUN_0071b310` / `FUN_00732950`, la lecture des entrées `FUN_0072ea90` / `FUN_00745850`, la physique `FUN_0072be00` / `FUN_00742bc0`, le coup reçu `FUN_0072b500`, l'ordinateur `FUN_00749420`, sa décision `FUN_00759470` et sa parade `FUN_0075e660`. Tout est porté (`engine/kind7/`), avec les états du disque de ses coups (`0x89`, `0x8a`, `0x9c`, `0x9e`, dans `kind7/disc.rs`), son corps (`FUN_00706f60` / `FUN_00710f90`, traînée `FUN_0070c220` / `FUN_00716280`, feuilles `W_*`, chargées par `FUN_0040a090` / `FUN_0040a100`) et sa bannière (`FUN_0070bce0` / `FUN_00715d40`, `CUT_IN_W`).

- À l'état prêt : C avec une direction, la ruée (`0x6e..0x75`, 30 de jauge), qui frappe le disque. En tenue : C, le zigzag (100, 30, disque `0x89`) ; ←→C, le super (`0x8c`, 100, disque `0x9c`). Au rattrapage : C, le tir en l'air (`0x78`, 35, disque `0x8a`) ; ←→C, la comète (`0x96`, 100, disque `0x9e`). Deux de ses huit blocs de commande ne sont cherchés nulle part.
- La comète ouvre une zone interdite au milieu du camp où elle tombe : la sorte 5 de la liste `+0x2cb4` (`FUN_0088a6c0`, `Kind::Zone` dans `obstacles.rs`). Elle repousse les joueurs et éjecte un disque posé ; elle n'a pas de dessin, seulement de la poussière. `Player +0x6a` la signale à l'ordinateur.
- Ses effets : `0x3d` (`FUN_00491b00`) et `0x42` (`FUN_004939d0`).
- Le joueur 1 garde plusieurs éclats et marques au sol du joueur 0 sans les retourner (`p1_mirrors_spread`, `p1_super_flair`, `p1_turned`, `p1_mirrors_skids`). Sa traînée est blanche et opaque ; toutes les autres sont en bleu translucide (`Flair` et `OpaqueTrail`, corrigés).
- L'ordinateur ne décide rien tant que son propre super vole vers l'adversaire. Sa ruée emploie les états gauche et droite échangés, et file à l'opposé de l'angle du disque (`CpuRush`, corrigé).
- La parade contre elle (cas 6) : l'ordinateur ignore le super avant le filet, plonge dessus après, et sort en biais d'une zone.

### La sorte 8

Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_0077c5d0` / `FUN_00794510`, le cerveau `FUN_0077c8c0` / `FUN_00794800`, la lecture des entrées `FUN_00790320` / `FUN_007a7a40`, la physique `FUN_0078d360` / `FUN_007a4a80`, le coup reçu `FUN_0078ca60`, l'ordinateur `FUN_007abc30`, sa décision `FUN_007bbef0` et sa parade `FUN_007c0f70`. Tout est porté (`engine/kind8/`), avec les états du disque de ses coups (`0x8b`, `0x8d`, `0x93`, `0x9d`, dans `kind8/disc.rs`), son corps (`FUN_00767ab0` / `FUN_00772040`, traînée `FUN_0076d020` / `FUN_007775b0`, feuilles `A_*`, chargées par `FUN_0040a170` / `FUN_0040a1e0`) et sa bannière (`FUN_0076cae0` / `FUN_00777070`, `CUT_IN_A`).

- À l'état prêt : C, le vent (`0x6e..0x70`, 20 de jauge, puis 0,2 par image tant que C est tenu), qui repousse l'adversaire à 450 ou moins. En tenue : C, le tir lent (100, 30, disque `0x8b` puis `0x8c`) ; ←→C, la tornade (`0x8c`, 100, disque `0x93`). Au rattrapage : C, le rebond (`0x78`, 30, disque `0x8d` puis `0x9f`) ; ←→C, le disque téléguidé (`0x96`, `0x97`, 100, disque `0x9d`), que A ou C retournent pendant 480 images. En l'air : B, le vol dirigé (`0xbe..0xc6`).
- La tornade et les joueurs au sol se repoussent mutuellement, à 250 ou moins.
- Au téléguidage et en vol, rien ne peut la toucher.
- Sa victoire (`0xca`) s'envole : c'est la seule pose à avoir sa physique.
- Ses effets : `0x3e` (`FUN_004920a0`, réserve `+0x14044`) et `0x44` (`FUN_004946e0`, réserve `+0x1504c`, mélange `SRCBLEND = ONE`, `DESTBLEND = SRCALPHA`).
- Le joueur 1 émet les éclats du retournement par l'émetteur du joueur 0, et recule vers la gauche comme lui au lâcher du rebond et du téléguidage (`ForeignEffects` et `Recoil`, corrigés).
- L'ordinateur ne vole pas. Il souffle quand le disque retombera dans le camp adverse, et retourne sa spirale au hasard.
- La parade contre elle (cas 7) : il plonge au hasard ou détourne les yeux du tir lent, plonge sur la tornade, saute vers le disque téléguidé.

### La sorte 9

Le boss, sixième adversaire de l'ARCADE. Ses fonctions (joueur 0 / joueur 1) : les commandes `FUN_007dc070` / `FUN_007f6480`, le cerveau `FUN_007dc490` / `FUN_007f68a0`, la lecture des entrées `FUN_007f2170` / `FUN_0080bc40`, la physique `FUN_007eef40` / `FUN_00808a20`, le coup reçu `FUN_007ee640`, l'ordinateur `FUN_0080ff50`, sa décision `FUN_00822320` et sa parade `FUN_00827a70`. Tout est porté (`engine/kind9/`), avec les états du disque de ses coups (`0x8e` à `0x92`, `0x9b`, dans `kind9/disc.rs`), son corps (`FUN_007c8450` / `FUN_007d2260`, traînée `FUN_007cd600` / `FUN_007d7410`, feuilles `B2_*`, chargées par `FUN_0040a250` pour le joueur 0) et sa bannière (`FUN_007cd0c0` / `FUN_007d6ed0`, `CUT_IN_B2`).

- À l'état prêt : C, la bombe (`0x8c`, 50 de jauge). En tenue : C, le tir qui revient (`0x6e`, 30, disque `0x8e`) ; ↑←C ou ↓←C, la boucle (100, 45, disque `0x8f` puis `0x90`) ; ←→C, le mur (`0x96`, 100, disque `0x92`) ; →↑←↓→C, les rayons (`0xac`, `0xaa`, `0xab`, 100), qui finissent par le mur. Au rattrapage : C, la téléportation (`0x78..0x7b`, 25). En l'air : C, le coup de pied (`0x82`, `0x83`, 30, disque `0x91` puis `0x9b`) ; ←→C, la boule de feu (`0xa0`, 100). Elle ne plane pas.
- Le mur couvre à l'écran toute la hauteur du court, mais le disque part d'une hauteur tirée au hasard et sa boîte n'a qu'un pixel de rayon (18 pour les autres).
- La bombe, la boule de feu, les rayons et leur charge sont des obstacles de la liste `+0x2cb4` (sortes 1, 4, 6 et 7, dans `engine/obstacles.rs`) : bombe `FUN_00887720` et `FUN_008880a0`, boule de feu `FUN_00888ea0` et `FUN_00889bb0`, rayon `FUN_0088b3a0` et `FUN_0088b8f0`, charge `FUN_0088bac0` et `FUN_0088bb60`. Ils se dessinent (`FUN_0088bdd0`) sur les feuilles des effets.
- Ses effets : `0x40` (`FUN_00492dc0`, réserve `+0x14a1c`), `0x41` (`FUN_00493410`, `+0x14a64`) et `0x43` (`FUN_00494000`, `+0x14f2c`, un rideau qui tient le haut et le bas du court dans `y` et `z`).
- Écarts du joueur 1 : le mur qui suit ses rayons part vers la droite, comme celui du joueur 0, et recule d'abord ; il recule vers la gauche après la téléportation et la boule de feu (`WallStart` et `Recoil`, corrigés).
- L'état `0x6f`, une variante du tir qui revient, n'est écrit par aucun code : il n'est pas porté.
- L'ordinateur prépare en sautant sa boule de feu ou son coup de pied (`+0x2bd8` à `0x6e` ou 100).
- La parade contre elle (cas 8) : il saute vers la boucle à portée ou plonge dessus, et plonge devant le mur passé dans son camp.

### Ce qui correspond à quoi

Chaque fonction portée cite son adresse d'origine dans `src/` ; chercher `FUN_` et l'adresse mène de l'une à l'autre. Les adresses citées dans le code ou dans ce document couvrent 97 % du code du jeu (en octets, sous `0x895000`). Le reste, par famille :

| Fonctions | Rôle | Côté portage |
|---|---|---|
| `FUN_004d0f80`, `FUN_005a4ec0`, `FUN_00605bd0` | le coup reçu des sortes 2, 3 et 4, copies de `FUN_00544ed0` | `engine::fighter::hit` |
| `FUN_0040ce60` | la remise à zéro des réserves du match | `Match::new` |
| `FUN_0045f680` à `FUN_00463c30`, dont `FUN_004613a0` et `FUN_00463490` | la vie d'une place d'effet, une fonction par réserve, appelées par `FUN_0047be10`, `FUN_0047cf10` et `FUN_0044f9b0` | `Effects::age` |
| `FUN_00463cf0` à `FUN_00465620` | la vie d'une inscription, une par catégorie, appelées par `FUN_008940c0` | `engine/overlays.rs` |
| `FUN_0086dc00`, `FUN_0086e010` | les panneaux des jauges | `gauge_panel::draw` |
| `FUN_0086ed20`, `FUN_0086f310` | les grands et les petits chiffres des jauges | `gauge_panel::value` |
| `FUN_00495180`, `FUN_00463b30`, `FUN_00463b90` | les rayons d'un but (`+0x15094`) : dessin, vie, mouvement | `engine/goal_rays.rs`, `effects_view.rs` |
| `FUN_0088e500`, `FUN_0088ea00` | la zone au sol de la sorte 7 : le trou, sa lueur | `stage_view::draw_zone` |
| `FUN_00428570`, `FUN_00403df0` | l'ombre d'un disque (aussi sous une bombe et une boule de feu), celle d'un joueur (aussi sous un rayon du boss) | `matchview.rs`, `disc_frames::shadow` |
| `FUN_008756c0` | l'écran de chargement (états `8` et `0xE`), en bas à droite, sur `SYSTEM_00` | pas repris : le chargement ne se voit pas |
| `FUN_0045b760` à `FUN_0045f0a0`, `FUN_0086c250` à `FUN_0086d810` | des accesseurs : un champ d'une place de réserve | l'accès direct au champ |
| `FUN_00404e20` à `FUN_00406050`, `FUN_00834bd0` à `FUN_00835620` | les tables nom → texture et nom → son (conteneurs C++) | `gfx.rs`, `audio.rs` |
| `FUN_004012a0`, `FUN_00401d30`, `FUN_0082ef50`, `FUN_00836bf0` | la fenêtre, DirectInput, FMOD et `wuvorbis.dll` | `main.rs`, `audio.rs`, Port Kit |
| `FUN_0082f390` | charge tous les sons d'avance ; jamais appelée | — |
| `FUN_008864f0`, `FUN_0084e770`, `FUN_00856090`, `FUN_0085b630`, `FUN_0086d830`, `FUN_00409090`, `FUN_00409340`, `FUN_004095f0` | des dessins que rien n'appelle | — |

Le jeu compte 367 fonctions qui posent un sprite. Le code porté en cite 354 ; les treize autres sont les quatre des panneaux des jauges, l'écran de chargement et huit que rien n'appelle. Le banc en a vu 301 dessiner dans des matchs, sans écart ; du match, seules `FUN_008722b0`, `FUN_00872840` et `FUN_00875a90` (des inscriptions) ne sont jamais apparues.

### Méthode

Les états se lisent avec `Tools/cases.py` : `compare` entre jet et une autre sorte sépare les états communs des états propres, `diff` montre les écarts (entre les deux joueurs, ou entre deux états du disque : `f.c:0x6f f.c:0x72`), `calls` fait correspondre les adresses d'une sorte à l'autre. Les constantes absentes des exports se lisent dans l'exe (`Tools/readfloat.py`). Un effet est dessiné à travers un accesseur `FUN_0045xxxx(this + 0x20, i)` : le décompiler donne sa réserve. Avant de porter un état, vérifier que quelque chose l'écrit. Ghidra écrit les comparaisons du coprocesseur à sa façon : `a < b == (a == b)` se lit `a > b`, et `a < b != (a == b)`, `a <= b`. Le dessin d'une sorte se trouve par sorte dans `FUN_00413bf0` (corps), `FUN_00415cc0` (traînée), `FUN_00414750` (bannière) et `FUN_0040ac60` (feuilles), puis se génère (`gen_body_sprites.py`, `gen_game_sprites.py`) ; la parade de l'ordinateur contre elle est son cas dans `FUN_0057a0b0`.

**Le banc** (`tests/original.rs`, `Tools/oracle/`) fait jouer la même partie au portage, erreurs du jeu comprises, et au vrai code du jeu, même graine et mêmes entrées, et compare, image par image, les sprites posés (feuille, mélange, teinte, place, ordre) et l'objet de match : joueurs, disque, disques volants, obstacles, missiles, réserves d'effets, particules, file d'affichage, traînées, score, IA et tirages. Il provoque à l'identique des deux côtés ce que le hasard amène rarement (jauge pleine, disque posé sur un joueur, coups spéciaux, supers). Il ne couvre pas les sons, les menus, ni l'image finale à l'écran ; les corrections ont leurs propres tests (`engine/flaws.rs`). L'horloge de l'IA et les anneaux de commandes, que le jeu garde d'un match à l'autre, repartent de zéro à chaque match dans le portage.

Ce qu'il a établi :

- **La fenêtre des supers dépasse l'anneau** : un super se cherche sur 80 images dans un anneau de 60 ; avant sa première place, le jeu lit des blocs vides, et ne reconnaît rien.
- **π vaut 3,14** dans les conversions d'angle : un coup du joueur 1 se calcule à l'angle du joueur 0, puis son `x` est retourné ; partir de l'angle opposé donne un autre résultat.
- **Un coup reçu change l'état au milieu du cerveau** : le jeu relit l'état et le sous-compteur après `get_hit`.
- **La vie des effets** suit un ordre propre à chaque émetteur (`effects::LIVES`), qui décide des tirages.
- **Repoussé derrière sa ligne**, le joueur 1 reprend l'échelle 1 avec les sortes 1 à 5, avec la 6 seulement après une poussée simple (`0x30`, `0x31`), jamais avec les suivantes.
- **Le disque téléguidé de la sorte 2**, tiré ou relobé, remet à 1 la charge du joueur 1, même quand c'est lui qui le dirige (`RemoteCharge`, corrigé).
- **La téléportation de la sorte 9** est arrêtée dès qu'elle atteint le filet ou le but ; les autres coups, une fois le bord dépassé.
- **La fin du super de la sorte 6** (`0xa1`) garde la charge.
- **Contre la frappe de la sorte 3** (disque `0x78`), l'ordinateur plonge d'après le disque lui-même, et non sa position prévue.
- **La bannière** entre à la place de sa sorte (`x` du joueur 1, `y` ; le joueur 0 à `640 − x`) : 1 à 4 (760, 330), 5 (700, 30), 6 (790, −20), 7 (740, 30), 8 (790, 0), 9 (690, −20).
- **Les éclats des coups de la sorte 8** vont tous dans la réserve du joueur 0 (`ForeignEffects`, corrigé).
- **L'effet `0x26` du joueur 1** prend son image au compteur d'une autre réserve (`+0xa888`, même place) : il ne s'anime pas (`ShockTimer`, corrigé).
- **L'élan `0x79` de la sorte 4 en joueur 1**, et une image de son plongeon (`0x15`), se dessinent sur une feuille du joueur 0, donc avec l'image d'une autre sorte (`SuperSheet`, corrigé).
- **Les noms de fichiers** ne tiennent pas compte de la casse : le jeu demande `W_00_2.ghp`, le disque contient `w_00_2.ghp`.
- **L'ordinateur de la sorte 7** charge son zigzag si C est resté tenu, ce que fait la conduite d'un super renvoyé (disque `0x6b`).

## Le match dans le jeu

Le jeu joue ses matchs sur le moteur (`src/engine`) : depuis la sélection, un match entre les sortes choisies, le joueur 1 piloté par l'ordinateur en ARCADE, par le second joueur en VERSUS. Chaque image, `game.rs` donne au moteur les entrées des deux joueurs (joueur 0 : flèches, Z, X, C au clavier ; joueur 1 : W A S D, J, K, L ; à la manette, A, B, X, la première manette au joueur 0, la deuxième au joueur 1), fait tourner `frame::step`, et joue ses sons ; le match fini (phase 100 du déroulé) revient à la sélection. Les anciens modules approchés du combat (`fighter`, `maindisc`, `movement`, `playdisc`, `round`, `matchflow`, `matchplay`, `collision`, `command`, l'ancien `stage`) sont retirés.

Le parcours d'ARCADE est porté : un match gagné repart à l'état 5 (tirage, intro, VS) contre le suivant, plus fort ; un match perdu mène à l'écran d'après défaite ; la pause est portée. Le sixième match gagné mène à la fin (état `0xB`). Le mode VERSUS est porté aussi : sélection à deux (combattants et stage), écran VS, match, revanche si un joueur tient C à la fin. Le tirage d'ARCADE (`FUN_0041ee00`, `screens::Arcade`) est celui du jeu, la sorte 9 au sixième match, avec la musique propre à la sorte 6 et à elle (`sound::arcade_music_index`). Le jeu n'a qu'un `rand()`, de la mise en route à la fin : le portage le suit (`Game` le tient, le match en prend la suite et la rend) à travers le titre, la sélection, l'intro et l'écran VS.

### Rejouer un match

Tout l'état d'une partie est dans `Match` : une copie, avancée avec les mêmes touches, redonne le même match, sous Windows comme sous Linux (test `un_match_repris_en_arriere_se_rejoue_a_l_identique`). Une exception : le dessin tire dans le même `rand()` que la logique, comme dans l'original. En ligne, c'est donc une copie de la partie qui est dessinée (`Game::show`).

Toute la partie, menus compris, est dans `World` (`world.rs`), que le Port Kit (`online`) fait avancer sur les deux machines : seules les touches passent par le réseau, et une touche arrivée en retard fait rejouer les images depuis la sienne (test `deux_copies_en_ligne_restent_les_memes`). `online.exe` (`src/online.rs`), F2 ou la ligne de commande (`--local`, `--relay <adresse> <salon>`, `--host`, `--join <code>`) ouvre la rencontre ; les deux jeux repartent alors du titre, et reviennent seuls au titre quand la partie est coupée. Le relais d'essai du kit (`cargo run --example relay`) peut retarder et perdre des paquets.

### Le dessin du match (`matchview.rs`)

Un `.ghp` est un BMP (l'atlas entier, color-key vert) : il ne contient aucune table d'images. Les rectangles sont écrits en dur dans les fonctions de dessin, une par chose dessinée et par joueur. Chaque fonction choisit son image selon l'état et le compteur, pose un quad à l'écran et son rectangle source (en pixels divisés par la taille de la feuille), choisit sa couleur et son mélange, puis dessine.

**Coordonnées.** Tout est posé aux coordonnées du jeu (l'écran logique 640 × 480), décalées par la secousse de l'écran (`+0xd8` en x, `+0xe0` en y, `Match::camera[0]` et `[2]`). Il n'y a pas de projection : un objet en l'air est dessiné en `(x, y + z)`.

**Ce que le dessin change dans la partie.** Le dessin n'est pas passif, sur deux points :
- **le repère d'atterrissage** du disque lancé (`+0x48`) appelle `FUN_00495bc0(20)`, qui range la position prévue du disque dans `ai_target`, lue par l'ordinateur à l'image suivante. Le moteur le fait à la fin de chaque image (`frame::drawn`) ;
- **74 fonctions de dessin tirent `game_rand()`**, dont 2 tirages par corps et par entrée de traînée de joueur (un tremblement `rand % 10`), les effets, le panneau des jauges et les menus (pas le décor du stage 0). Ces tirages décalent le `rand()` de la partie : le portage les fait sur le générateur du match, dans l'ordre du dessin, comme le jeu.

**Les joueurs.** `FUN_00415cc0(joueur, sorte)` dessine la traînée : `trail_length × trail_step` entrées (`+0x542c`/`+0x5430` × `+0x5434`/`+0x5438`, entrées à `+0x4c34`), une sur `pas`, de la plus ancienne à la plus récente, sauf les entrées cachées (`y = −1000`). Chacune est additive, de couleur `(0,4 ; 0,4 ; 1 ; 1 − âge)`. `FUN_00413bf0(joueur)` dessine le corps, par sorte : pour jet, `FUN_0051f1c0` (joueur 0) et `FUN_00529c40` (joueur 1), en alpha normal, de couleur `(1 ; 1 − fondu ; 1 − fondu ; 1)`. Les traînées sont `FUN_00524aa0` et `FUN_0052f520`. Les feuilles de chaque sorte sont chargées par un chargeur par joueur, choisi par `FUN_0040ac60` (jet : `FUN_00409af0` / `FUN_00409b60`) : emplacements 0 à 3 et 10 (`J_00` à `J_03`, `J_10`) et la bannière `0x0f` pour le joueur 0, `0x14` à `0x17`, `0x1e` (`J_00_2`…) et `0x23` pour le joueur 1 ; le rectangle source est rapporté à la première feuille du joueur. Ces quatre fonctions font 7 000 lignes de `if` sur l'état et le sous-compteur : `Tools/gen_body_sprites.py` les transcrit en Rust (`src/body/`, un module par sorte), instruction par instruction (`python -I Tools/gen_body_sprites.py <fichier.c> <adresse> <nom>`, puis `rustfmt`). Le fondu du coup reçu (`0x62`, `0x63`) est `(10 − sous-compteur) × 0,1`, un double que le script lit dans l'exe.

**L'ombre d'un joueur** (`FUN_00403df0`) : toute la texture `P_SHADOW.ghp` (emplacement `0x28`), centrée sous lui et décalée de `z / 2`, agrandie de 60 pour la sorte 9, de gris `(z / 30) · 0,1 + 0,8`. Elle est assombrissante (`SRCBLEND = ZERO`, `DESTBLEND = INVSRCCOLOR`).

**Les disques** (`src/disc_frames.rs`, feuille `DISK_01.ghp`, emplacement `0x29`). Trois fonctions de mille lignes chacune partagent le choix de l'image : le disque principal (`FUN_00423ab0`), une entrée de traînée (`FUN_00426000`) et un disque volant (`FUN_00428ea0`). L'état du disque donne un aspect (tourner, rouler, vaciller, tournoyer, l'aspect des supers…), son compteur (`+0x44`) l'image de l'animation, et sa hauteur un grossissement (`1 − z · 0,005`). Leurs écarts :
- la traînée et les disques volants rangent l'état `0x78` avec « rouler » et `0x8d` avec « tourner en l'air », et bouclent « rouler » sur 54 images au lieu de 55 ;
- la traînée lit le compteur sans le ramener au cycle pour deux aspects, grossit « vaciller », et pose « dérouler » à sa façon ; elle est grandie de 3 de chaque côté, additive, de couleur `(1 ; 0,3 ; 0,3 ; 1 − âge)` ;
- un disque volant est estompé de son opacité (`+0x20`), sauf pour cinq aspects ; à la hauteur −10 dans les états `0x6c`/`0x6d`, il garde sa taille ;
- le disque principal, blanc, passe en lueur (`SRCBLEND = SRCCOLOR`, `DESTBLEND = ONE`) dans l'état `0x5a`.

Le disque tenu ou au repos est posé hors de l'écran (`x − 1000`). La traînée du disque principal compte `+0x5e68` entrées, une sur `+0x5e6c` (le lancer les pose) ; celle d'un disque volant `i` est faite des entrées `0x32 + 20·i + 1` à `+ 19`, une sur deux, de plus en plus pâles avec l'âge et la transparence du disque. Le disque principal a une ombre sauf si `+0x5d` est posé (`FUN_00428570`) : les deux tiers de `P_SHADOW`. Les disques volants actifs en ont une aussi, assombrie de leur transparence (`FUN_0042b430`).

**Le repère d'atterrissage** (`FUN_004289f0`) : un carré de 50 au sol, sous le disque lancé pendant la parade et les rebonds de super (`0x32`, `0x8f`, `0x90`), sinon au point prévu ; un autre sous chaque disque volant qui en porte un (`+0x2c`). Il rougit avec la hauteur. Son animation suit un compteur global de ses dessins (`DAT_008fe9d8`, 3 images de 4 dessins).

**Le tri du peintre** prend à chaque tour, parmi les joueurs, le disque, les 4 disques volants (actifs ou non, puisque leur traînée se dessine encore) et les objets actifs du pool de 100, celui dont le `y` est le plus petit ; à égalité, le dernier parcouru. Un objet (un éclat de rocher projeté par le but ou le filet) est dessiné par une fonction propre à sa sorte (`FUN_004682e0` à `FUN_00469e10`, de la plus grande à la plus petite, sur `EFFECT_03.ghp`, emplacement `0x5d`), qui reçoit sa position décalée de la secousse, sa hauteur, son compteur (il roule sur lui-même), son angle et sa teinte (`+0x28`) ; son ombre, celle d'un disque, est posée juste après les impacts au sol.

**Après le tri** : les repères d'atterrissage ; le **panneau des jauges** (`FUN_0086aa60`, `src/gauge_panel.rs`, `SYSTEM_00.ghp` à l'emplacement `0x3c`), hors secousse et hors phases 4 et 5 du déroulé : pour chaque joueur un panneau, la barre de sa jauge (`+0x50` du bloc joueur, la barre du joueur 1 retournée) et sa valeur en pour cent à un chiffre après la virgule (`jauge × 1000` tronqué), ou « Excite!! » quand elle vaut 1. Panneaux et barres alternent au hasard entre deux teintes, la barre pleine passe en additif une fois sur deux, « Excite!! » tremble : 6 à 10 tirages de `game_rand()` par image. Puis la file d'affichage (`FUN_0086b650`) et les effets (`FUN_0045a230`), qui finissent par les **particules** (`FUN_00478820`) : un point de 3 de `EFFECT_00.ghp` (emplacement `0x5a`), grandi avec la hauteur, de la couleur de la particule, en lueur.

**Le décor et le tableau de score** (`src/stage_view.rs`, `src/game_sprites.rs`). Le fond du stage 0 (`FUN_00861bf0`, cas 0) est une suite d'appels à une trentaine de petites fonctions, une par élément : le sol, des groupes de spectateurs (`Kankyaku_00.ghp`, emplacement `0x50`) animés par le compteur du stage (`+0x15f8c`, décalé pour chaque groupe) et retournés selon un angle de 0 ou 360°, les palmiers, les objets du court, qui reçoivent la boîte du filet, le milieu du court et leur tremblement (`+0x15f68`…`+0x15f88`), puis le **tableau de score** : les points de chaque joueur en deux chiffres (`+0x21a80`, `+0x21a84`), une marque animée par manche gagnée (`+0x2c08`, `+0x2c0c`, deux au plus), le chrono en trois chiffres (`+0x2c00`). Le premier plan (`FUN_00868cc0`, cas 0) ajoute les bords du court et deux palmiers tournés d'un quart de tour, en parallaxe (déplacés par la secousse 1,4 et 1,6 fois plus). Aucun de ces dessins ne tire au hasard.

**Les autres stages.** Chaque stage a sa feuille de décor, `STAGE_1_0.ghp` à `STAGE_6_0.ghp`, que son chargement (`FUN_0040a8d0`, `FUN_0040a940`, `FUN_0040a9b0`…) range toujours à l'emplacement `0x46` : le portage la charge selon le stage du match. Le stage 1 (le temple, cas 1 des deux fonctions) suit le même plan que le stage 0, avec ses propres sprites : son fond, une quarantaine de groupes de spectateurs, ses objets du court (le filet ne reçoit que le haut de sa boîte), son tableau de score ; son premier plan n'a pas de palmiers en parallaxe, mais un rocher posé en (100, 350). Le stage 2 (l'usine, cas 2) ajoute deux éléments qui traversent le fond en sens contraires (`(compteur % 420) × 2`, l'un depuis la gauche, l'autre depuis la droite) et un viseur laser croisé sur le disque : quatre rayons (`FUN_0084a290`, aux angles 0, 90, 180 et 270) posés à la position du disque (`FUN_00421240`/`FUN_00421260` lisent `+0x2c10`/`+0x2c14`), qui tirent leur teinte au hasard (`1 − (rand % 3) · 0,1`) sur le générateur de la partie ; ses marques de manche gagnée sont dessinées au premier plan, sans être retournées pour le joueur 1, et tirent au hasard elles aussi. Le tableau de score des stages est décrit par des données (`stage_view::BOARDS` : les fonctions des chiffres, des marques et du chrono, leurs positions, l'angle des marques et leur plan).

**Les scores des stages 1 et 2.** Celui du stage 1 (`FUN_00847e70`) est le code du stage 0 (`FUN_00841e50`, comparés par diff normalisé), à ces écarts près : tout but vaut 5 points, sur les bords de la ligne comme au milieu, et un but aérien aussi (l'image des points est 2, et non 0 ou 1) ; les dix éclats d'un but du joueur 1 partent par l'émetteur du joueur 0 (`fx_emit`), et non par celui de la scène ; le but du joueur 0 pose à 2 le compteur des traînées de lancer de la scène (`+0x676c`, emplacements 4 et 5, qui cessent ainsi de suivre le disque) et secoue l'écran plus fort et moins longtemps (amplitude `0x28`, 10 images, au lieu de 15 et 15) ; les éclats d'un but aérien du joueur 1 s'écartent sur 160° au lieu de 60. Établi au passage : l'image des points d'un but aérien du joueur 1 ne glisse pas (ses trois valeurs d'émission sont nulles, au stage 0 comme au stage 1). Celui du stage 2 (`FUN_0084ecd0`) inverse la règle des buts : 3 points au milieu de la ligne, 5 sur les bords, avec une bande de 15 % de la hauteur du court (30 % au stage 0) ; ses buts aériens valent 4 ; comme au stage 1, les éclats d'un but du joueur 1 partent par l'émetteur du joueur 0, le but du joueur 0 secoue l'écran à `0x28` pendant 10 images, et les éclats d'un but aérien du joueur 1 s'écartent sur 160° ; il ne détache pas les traînées. Aux stages 0 et 2, un disque pile sur la limite basse de la bande compte au milieu (le jeu teste `y ≤ bas − bande` ; le portage écrivait `<`).

**Les stages 3 à 5.** Leur mise en place (`FUN_008696e0`, cas 3 à 5) pose en plus des obstacles dans une liste du match (`+0x2cb4`, un `std::vector` d'éléments de `0x34` octets : sorte, variante, compteur, position, sens, boîte), remplie par `FUN_00421b50` depuis un gabarit (`+0x5f70`) et vidée par le match neuf (`FUN_0040c220`) ; `match_update` la parcourt après le disque (`FUN_00886de0`), avant le vieillissement des effets (`src/engine/obstacles.rs`).

- **Stage 3, deux garde-buts** (sorte 0, en x = 10 et 630, y = 260, l'un descendant, l'autre montant). `FUN_00886f20` repousse les joueurs par leur boîte de portée (`+0x3c`, `+0x44`) à 30 du garde-but, sur 50 de part et d'autre de son `y`, puis renvoie le disque bas (`z < 10`, hors tenue, disque posé, parade et points marqués) qui l'atteint à 16 près : au sol (`z = −10`) il repart vers le milieu (état 1), sinon il tombe (`0x15`) à mi-vitesse ; le compteur du garde-but repart de zéro. `FUN_008875a0` le fait avancer d'un pixel par image quand ce compteur dépasse 40, et faire demi-tour à 42 des murs.
- **Stage 4, deux déflecteurs** (sorte 2, sur la ligne du milieu, à 70 des murs, boîte de ±15 × ±5). `FUN_00888250` : le disque qui touche la boîte (à 30 de hauteur près) est dévié. Pris par le haut ou le bas (sa direction vue du déflecteur entre 30 et 150° ou 210 et 330°), il rebondit sur l'axe vertical (`360 − cap`, ou l'angle opposé à l'arrivée si son cap est pile horizontal) ; pris par le côté, il rebondit sur la tangente du déflecteur, à moins que le virage ne dépasse 1,5 (la distance entre les deux caps unitaires, environ 97°) : il tombe alors (`0x15`) au cinquième de sa vitesse. Puis deux éclats (`0xe`), dix étincelles, deux images d'arrêt sur image et dix images de répit. Le dessin du déflecteur suit le tremblement du filet et son compteur.
- **Stage 5, cinq plots** (sorte 3, en quinconce, boîte de ±5). Chacun tire au hasard sa variante à la mise en place (cinq tirages qui décalent le `rand()` de la partie) puis à la 30e image de chaque point marqué. `FUN_008889f0` : le disque qui passe au-dessus, à toute hauteur, est accéléré de 20 % (variante 0, gerbe orange) ou, s'il va plus vite qu'un pixel par image, freiné de 10 % (variante 1, gerbe bleue) ; le plot attend ensuite 5 images. Le fond dessine les plots (`FUN_0085f9a0`, `FUN_0085fdc0`), selon leur variante.

Les scores des stages 3 (`FUN_00854aa0`) et 4 (`FUN_0085a040`) sont le même code, celui du stage 0 à la bande près : une largeur fixe de 90 pixels, 3 points au milieu de la ligne et 5 sur les bords. Celui du stage 5 (`FUN_008601e0`) découpe la ligne de but en bandes horizontales de 36 pixels, de 190 à 370 : 5 points jusqu'à 190, puis 3 et 5 en alternance, 5 au-delà de 370 (une limite appartient à la bande du dessus). Leurs décors (cas 3 à 5) suivent le plan des autres : au stage 3, des spectateurs du haut que le fond ne dessine que si la caméra est descendue (`0 < sy`), deux panneaux, et un chrono en colonne ; aux stages 3 et 4, un élément du filet passe après le tableau de score.

Ces 34 fonctions, comme l'arbitre et les effets, sont transcrites dans `src/game_sprites.rs` par `Tools/gen_game_sprites.py` (`python -I Tools/gen_game_sprites.py <fichier.c> src/game_sprites.rs @Tools/game_sprites.txt`, puis `rustfmt` ; le manifeste liste les adresses du module) : quad, coordonnées de texture, mélange, couleur et feuille, instruction par instruction, y compris ceux que le jeu pose sous condition, et les tournures du compilateur (reste et division signés, conversion `ftol`). Dix-neuf tournent leur quad : le jeu range chaque sommet dans la ligne de translation d'une matrice identité et la multiplie par une rotation, ce que le pseudo-C ne montre pas (le code machine, par `Tools/DisassembleAt.java`, le fait voir : le sommet occupe les octets de cette ligne).

**L'arbitre** (`FUN_00765b40`, transcrite par le même outil, `stage_view::referee`), commune à tous les stages, est dessinée après le premier plan. Elle est assise sous le bord bas du court, au milieu : sa position (`+0x2d88`, `+0x2d8c`) est celle où le disque revient entre deux points et d'où elle le sert. Sa pose est la phase de la manche (`+0x2d90` : elle regarde de quel côté est le disque, sert à droite ou à gauche, désigne le joueur qui marque…) et son image avance avec le compteur de la manche (`+0x2d94`). La feuille dépend de la pose ; la taille reste celle de la première.

**Les effets typés** (`src/engine/effects.rs`, `src/effects_view.rs`). Chaque type d'effet vit dans une réserve de l'objet de match, partagée par plages : le joueur 0 émet dans la première (`fx_emit`, `FUN_0046b080`), le joueur 1 dans la suivante (`FUN_0046f410`), la scène (`FUN_00473790` : le disque, les stages, les supers) dans la dernière ; deux types partagent parfois une réserve (`0x13`/`0x14`, `0x15`/`0x16`). Un emplacement large range l'angle (`+4`), la position (`+8..+0x10`), le compteur (`+0x14`, parti de la valeur d'émission) et la teinte (`+0x18`) ; un étroit (types 0 à 3) le sens, la position et le compteur. À la fin de chaque image, `FUN_0047be10`, `FUN_0047cf10` et `FUN_0044f9b0` font vivre les plages de chaque émetteur : le compteur avance et l'effet disparaît passé une limite propre à la réserve (de 7 à 29 images), ou, pour `0x17`, il décompte jusqu'à 0 ; quelques types bougent (glisser, reculer, partir en ralentissant, tourner). Plusieurs effets de la scène suivent le disque : la traînée d'un lancer (5) prend son cap et, tant que son compteur reste à 0, sa position ; la glisse retourne son angle à chaque rebond sur un mur, la courbe l'efface ; celles des supers (`0x21`, `0x29`, `0x3f`, `0x1e`) se recollent à lui chaque image, en tournant ou en éventail autour de son cap. Ils vivent selon l'état du disque : la plupart disparaissent quand il revient au repos, à un but, dans une main ou à la parade ; `0x1e` et `0x25` ne durent que pendant leur super. Le dérapage du disque posé (type 0) va dans une moitié de sa plage selon l'angle d'émission : nul derrière le disque, sinon devant. Une dernière plage de quelques réserves tient les effets de premier plan, que le jeu écrit directement : l'éclair blanc d'un coup spécial qui frappe le disque (`0x8c`, `0x96`) ou du « GO », au premier emplacement libre des places 70 à 79 des effets `0x15`. `FUN_00478570` les fait vivre au début de l'image de match, avant le test de l'arrêt sur image : l'éclair s'anime pendant le gel que le coup déclenche, quand tout le reste attend. Seule l'occupation des étincelles (`0x13`/`0x14`) compte pour la partie : le coup `0x8d` de jet y pose directement une étincelle à une place tirée au hasard, si elle est libre.

Le dessin suit le tri du peintre : chaque joueur pose ses effets derrière lui avant sa traînée (`FUN_00453310` pour le joueur 0, `FUN_00456c60` pour le joueur 1 : types `0x10`, `0x12`, `0x13`, `0xc`, `0x15`, `0x1d`, `0x1a`, `0x1f`, `0xf` ; le joueur 1 saute `0x1f`, qu'il émet pourtant) et devant lui après son corps (`FUN_00454aa0`, `FUN_00458230` : ses éclats, `0x22`, `0x16`, `0xe`, 7, 1, `0xd`, 6, 2, 3, 8, 9, `0xa`, `0xb`, `0x11`, `0x14`, `0x17`), certains plusieurs fois (deux, cinq pour `0xb`) pour additionner leur lueur. Le disque pose de même les effets de la scène derrière lui, avant sa traînée (`FUN_00450760` : 7, `0x21`, `0x29`, `0x1d`, `0xf`, les dérapages de derrière, 5, 9, `0xc`, `0xe`, `0x1c`, `0x1e`, `0x23`, `0x3f`), et devant lui après son dessin (`FUN_00452590` : les éclats de la scène, `0xa`, `0x24`, `0x20`, les autres dérapages, 4, `0x15`, `0x25`). Les éclats ont leur propre réserve de 150 places, 50 par émetteur. Les effets de premier plan viennent après tout le reste, juste avant les particules (`FUN_0045a230`), l'éclair deux fois. Les trente-huit fonctions de dessin (`EFFECT_00.ghp` à `EFFECT_02.ghp`, emplacements `0x5a` à `0x5c`) reçoivent la position décalée de la secousse (sauf le `x` du type 6), la hauteur, le compteur, l'angle et la teinte. Quatre tirent au hasard (5, `0x21`, `0x25`, `0x3f` : un reflet retourné, un tremblement), sur le générateur du dessin ; deux emploient des mélanges propres, l'inverse de `0x25` (`(1−src.a)·src + (1−src)·dst`) et le voile de `0x3f` (`src·src + src.a·dst`).

Les 68 types sont décrits, avec les seuls émetteurs que le code emploie ; émettre par un autre est une erreur de programmation. Dans `fx_emit`, la plage du type `0x16` commence à 15, après celle de `0x15`.

**La file d'affichage** (`src/engine/overlays.rs`). `FUN_00892c00` n'a pas une file unique : chaque catégorie (`0x65` à `0x7a` : les points marqués, « READY », « GO », les inscriptions de fin de manche, les impacts…) a sa réserve, d'une à six places (vingt pour les points, que partage `0x79`, dont le compteur part de 1), au premier emplacement libre. Un emplacement range l'angle, la position (la hauteur servant souvent de variante), le compteur et trois valeurs d'émission, dont les points tirent leur sens de glisse. Au début de chaque image de match, avant le test de l'arrêt sur image et dans cet ordre : `FUN_008940c0` fait vivre la file, catégorie après catégorie (durées de 20 à 300 images ; `0x75` ne s'efface jamais d'elle-même) ; puis les deux bancs de particules ; puis `FUN_00478570`, les bannières et les effets de premier plan. Ces vies touchent la partie : les points sonnent à leur première image (`0x2f` à `0x31` selon la variante) ; `0x6b` (image 12) et `0x6e` (image 14, avec le son `0x11`) lancent un éclair au centre de l'écran ; `0x6d`, et les impacts `0x77` (passé 9 images), `0x78` et `0x7a`, tirent leur angle sur le générateur de la partie, chaque image.

La bannière d'un coup spécial (`+0x15ea4`, une place par joueur), écrite directement par les coups `0x8c` et `0x96`, entre de son côté de l'écran (50 par image, 0,5 de l'image 6 à 40) et s'efface après 50 images. `FUN_00465ea0` la fait semer : pendant 31 images, six particules du second banc autour du joueur, soit douze tirages ; à l'image 1, cent de plus, un éclair de bannière (`+0x15eec`, qui décompte 60 images), et les effets de premier plan `0x17`, trois `0x18` et six `0x19` ; aux images 18, 20 et 22, un `0x1b` (et un éclair `0x15` à la première). Parmi eux, `0x18` tourne au hasard, sur le générateur de la partie.

Le dessin (`src/overlays_view.rs`) suit le jeu à trois moments de l'image : les impacts au sol (`FUN_0086ae20` : `0x78`, `0x77`, `0x7a`), juste après les ombres et décalés de la secousse ; la file (`FUN_0086b650`), après le panneau des jauges et sans secousse, en vingt et une passes dans un ordre fixe, dont certaines ne prennent qu'une place de leur réserve (la troisième place de `0x73` n'est jamais dessinée) ; puis, en tête de `FUN_0045a230`, les éclairs de bannière et la bannière de chaque joueur, l'image de son personnage (`FUN_00414750`, par sorte ; jet : `CUT_IN_J.ghp` à l'emplacement `0x0f` et `CUT_IN_J_2.ghp` à `0x23`). Viennent ensuite les effets de premier plan `0x19` et `0x1b` ; la mise en scène du coup spécial (`FUN_00415020`) : tant que sa bannière passe, le joueur est redessiné par-dessus, avec ses deux groupes d'effets, comme dans le tri du peintre mais sans sa traînée ; puis `0x17`, `0x15` et `0x18` (chaque effet de premier plan deux fois), les particules, et le second banc (`FUN_0047e010`, deux fois), qui pâlit en vieillissant.

Deux passes de `FUN_0045a230` ne sont pas reprises : les places 90 à 109 de la réserve `+0xb0d4` (`FUN_00482cc0`) et 30 à 39 de `+0x9490` (`FUN_00480320`). Aucune écriture directe de premier plan ne les remplit dans l'exe, et le banc ne les a jamais vues occupées.

**Outils.** Le proxy `Tools/d3d9proxy/` (une `d3d9.dll` posée à côté de l'exe, qui observe sans rien changer) relève dans le jeu qui tourne la texture, le rectangle source, la position et la couleur de chaque sprite ; il identifie les atlas par leur contenu, le numéro de création d'une texture changeant d'un lancement à l'autre. En build debug, `CPDP_DUMP=<sortie.png> CPDP_IMAGE=<X.ghp> cargo run` décode un `.ghp` en PNG, et `CPDP_SNAPSHOT=<images>:<sortie.png>` joue sans son ce nombre d'images puis enregistre la fenêtre (`CPDP_INPUT=<image>[-<image>]:<bouton>;…` appuie, `p2.` devant pour le joueur 2 ; `CPDP_EVERY=<n>` ajoute une capture toutes les n images ; voir `snapshot` du Port Kit).
