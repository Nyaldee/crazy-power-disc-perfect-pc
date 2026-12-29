# Proxy d3d9 — décodeur de sprites

Outil d'analyse (pas une partie du portage) pour relever les **vrais rectangles
d'atlas** des sprites, lus dans le jeu qui tourne — et non devinés à l'œil.

## Pourquoi ça marche là où RenderDoc a échoué

Le jeu (2006, PE32 x86) importe `d3d9.dll` uniquement via `Direct3DCreate9`. En
posant **notre** `d3d9.dll` à côté de l'exe, le chargeur Windows la prend avant
celle de System32 : le jeu appelle notre code pour tout Direct3D. On forwarde
tout vers le vrai d3d9 (chargé depuis System32), et on **patche quelques entrées
de vtable** pour observer sans rien changer :

- `IDirect3D9::CreateDevice` → pour accrocher le device ;
- device `CreateTexture` (n° de création = quel atlas), `SetTexture` (texture
  liée), `SetFVF`, `Present` (compteur d'images), et les `Draw*`.

Le jeu n'a aucun code contre ça : le chargement de DLL par le dossier de
l'appli est un mécanisme Windows fondamental, antérieur de loin au jeu.
RenderDoc y échoue pour une raison d'environnement, pas à cause d'une défense
volontaire.

## Construire

```
Tools\d3d9proxy\build.bat
```

Produit `d3d9.dll` (32 bits, PE32), dépendances KERNEL32 + msvcrt seulement
(toujours présents) → autonome. MinGW 32 bits requis
(`D:\Apps\MSYS2\mingw32\bin\gcc.exe`, sinon ajuster `build.bat`).

## Utiliser

1. Copier `d3d9.dll` dans le dossier du jeu, à côté de
   `CRAZY POWER DISC PERFECT.exe`.
2. Lancer le jeu, faire un match **jet contre jet** (perso 1), stage 1.
3. Enchaîner des gestes **nets, un par un, en marquant une pause** sur chacun :
   rester immobile (repos), marcher, lancer B (base), C (chargé), etc.
4. Quitter.
5. Récupérer `d3d9proxy.log` (écrit à côté du d3d9.dll) et le passer à l'analyse
   (`parse_log.py`).
6. **Pour revenir en arrière** : supprimer `d3d9.dll` et `d3d9proxy.log` du
   dossier du jeu. Rien d'autre n'est touché.

## Ce que le log contient

- `CREATETEX #n ptr WxH` : chaque texture créée, dans l'ordre = l'ordre de
  chargement des atlas (J_00→#?, J_01→…). Recoupé avec les dumps d'atlas
  (`CPDP_DUMP=<png> CPDP_IMAGE=J_00.ghp cargo run`), ça identifie chaque texture.
- Par dessin de sprite (`UP`/`IUP`) : l'image, la texture (n° + taille), le type
  de primitive, le `stride`, le `FVF`, la **boîte écran** `(x,y)` et surtout la
  **boîte UV** → convertie en **pixels d'atlas** `px=(x0,y0)-(x1,y1)` = le rect
  de la frame réellement dessinée.
- `DP/DIP (buffered)` : dessins via vertex-buffer (UV non lisibles sans suivre
  le stream). Si le jeu passe surtout par là, on ajoutera le suivi du stream.

## Fidélité

On n'altère jamais le jeu (chaque hook appelle l'original et renvoie son
résultat). On lit des valeurs produites par le jeu lui-même : les rects obtenus
sont exacts, pas une imitation. Convention de lecture des UV : sommet style
sprite `XYZRHW|…|TEX1` → `x,y` = 2 premiers floats, `u,v` = 2 derniers du sommet.
Le `stride` et le `FVF` sont journalisés pour vérifier/adapter cette convention.
