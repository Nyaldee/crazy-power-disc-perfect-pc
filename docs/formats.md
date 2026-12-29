# Les formats de données de Crazy Power Disc Perfect

Les formats des fichiers de `cpdp_data/`. Ce qui est **vérifié** (sur une copie réelle) et ce qui reste à confirmer sont distingués franchement.

## Obfuscation : `+100` par octet (vérifié)

Les images (`.ghp`) et les sons (`.suk`) sont brouillés par une addition de **100** (0x64) à chaque octet, modulo 256. On décode en **retranchant 100**. C'est un décalage **plat**, pas cyclique. Après décodage, ce sont des formats standard (voir plus bas). Les autres fichiers sont en clair : `key.bin`, `save.bin`, `save.txt` (un nombre en texte) et l'icône. Ceux de *MBB2*, dans `data/`, sont brouillés de la même façon.

Outil : `python -I Tools/extract.py <image.bin>` sort tous les fichiers de l'image CD, `.ghp` et `.suk` décodés.

### `key.bin` (44 octets)

Onze entiers 32 bits petits-boutiens : `[100, 101, 102, 105, 100, 101, 102, 105, 100, 200, 200]`.

Lu par `FUN_00401000("cpdp_data/key.bin", dst, 11)`, au lancement (`FUN_00420c20`), qui retire 100 à chaque entier (`FUN_00401240`), d'où `[0, 1, 2, 5, 0, 1, 2, 5, 0, 100, 100]` :

| Entiers | Rôle | Valeur |
|---|---|---|
| 0 à 3 | les boutons A, B, C et Start de la première manette (`FUN_004020a0`) | 0, 1, 2, 5 |
| 4 à 7 | les mêmes pour les autres manettes | 0, 1, 2, 5 |
| 8 | plein écran (`FUN_004018d0`) | 0, en fenêtre |
| 9 | le volume des bruitages et des voix (`FUN_008347c0`) | 100 |
| 10 | le volume de la musique (`FUN_008348b0`) | 100 |

Le portage ne s'en sert pas : il a ses propres réglages. Le décalage des images et des sons (voir ci-dessous) est indépendant de ce fichier.

## `*.suk` — sons (vérifié)

Après `-100` : un **Ogg Vorbis** standard (commence par `OggS`, vendor « Xiph.Org libVorbis »). Décodable par n'importe quel décodeur Vorbis ; le portage emploie `symphonia` (`audio.rs`). Loaders : `FUN_008347c0` (bruitage/voix) et `FUN_008348b0(chemin, boucle)` (musique, `boucle=1` sauf `bgm_ed` à 0). Le gestionnaire `FUN_00830960` est un grand `switch` **id → fichier `.suk`** entièrement récupéré (voir `decompiled/loaders.c`) : SE 0x00—0x13, voix/annonces 0x28—0x2e, points 0x2f—0x31, coups par combattant (J 0x32+, C 0x50+, D 0x6e+, T 0x8c+, H 0xaa+, B 0xc8+, W 0x1f4+, A 0x212+, B2 0x230+), BGM 0x190—0x19a.

## `*.ghp` — images (vérifié)

Loader `FUN_0040ae80(objet, chemin, id)` : lit tout le fichier, le **décode par `FUN_0040ae40` (le `-100`)**, puis crée une texture Direct3D depuis la mémoire (`FUN_00895cc0` ≈ `D3DXCreateTextureFromFileInMemoryEx`) avec un **color-key `0x00FF00` (le vert devient transparent)**, et lit les dimensions (`FUN_008949b4` ≈ `D3DXGetImageInfoFromFileInMemory`). D3DX détecte le format tout seul ; après `-100`, les 123 images de `cpdp_data/` sont toutes des **BMP** (`BM`), chacun de la taille exacte du fichier : un `.ghp` = une image, sans rien derrière. Dans le portage : décoder `-100`, lire le BMP, traiter le vert `0x00FF00` comme transparent.

## Méthode

1. `python -I Tools/extract.py <image.bin>` : les fichiers du jeu, décodés, dans `Tools/work/disc/`.
2. `python -I Tools/pe_strings.py <exe> "cpdp_data"` : les fichiers que l'exe référence.
3. `python -I Tools/suk_peek.py <fichier décodé> --scan` : signatures (OggS, BM, JPEG...) et leurs positions.
4. Pour l'usage d'un fichier : décompiler la fonction qui l'ouvre, repérée à l'adresse de la chaîne (`DecompileRefsTo.java`).
