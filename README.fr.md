# Crazy Power Disc Perfect — portage PC

<p align="center">
  <img src="crazy-power-disc-perfect-pc.png" alt="Crazy Power Disc Perfect" width="300">
</p>

[English](README.md) · Français · [日本語](README.jp.md) · [简体中文](README.zh-CN.md)

Portage Windows et Linux non officiel de *Crazy Power Disc Perfect* (クレイジーパワーディスク パーフェクト), un jeu de combat au disque volant du cercle doujin **DONGURI** (PC, 2006). Il est réécrit en Rust à partir du code décompilé : le même jeu, sans les anciennes dépendances, et avec les bugs de l'original corrigés.

L'ARCADE et le VERSUS (à deux) se jouent du début à la fin, avec les neuf combattants et les six stages. Le portage est encore en test.

> [!IMPORTANT]
> **Aucun fichier du jeu n'est fourni.** Il vous faut votre propre copie de l'original.

## Démarrer

1. Posez l'image CD de votre jeu (le fichier `.bin`, quel que soit son nom) à côté de `crazy_power_disc_perfect.exe` (`crazy_power_disc_perfect` sous Linux).
2. Lancez le programme. Il n'y a rien à extraire ni à installer.

## Commandes

| | Joueur 1 | Joueur 2 | Manette (Xbox) |
|---|---|---|---|
| Se déplacer | Flèches | W A S D | Croix ou stick gauche |
| A · B · C | Z · X · C | J · K · L | A · B · X |
| Pause | Espace | I | Start |

Dans les menus, A valide et B annule. Alt+Entrée ou F11 : plein écran. Échap (ou Start + Select) : quitter.

## Jouer en ligne

Deux joueurs, chacun avec sa copie du jeu, peuvent s'affronter en VERSUS par internet. Lancez `online.exe`, à côté du jeu, ou appuyez sur F2 dans le jeu ; il faut la même version du portage des deux côtés.

- **Sur le même réseau** : cliquez tous les deux sur Local, et les jeux se trouvent.
- **Par un relais** : tapez l'adresse d'un relais et le même nom de salon. Aucun joueur ne voit l'adresse IP de l'autre.
- **Directement** : un joueur héberge et donne le code affiché, l'autre le tape. Aucun relais n'est nécessaire et aucune adresse IP ne s'affiche, mais les deux ordinateurs connaissent celle de l'autre, et un curieux peut la retrouver.

N'importe qui peut ouvrir un relais : cliquez sur Open a relay dans `online.exe`, et donnez aux joueurs le code affiché.

Le jeu demande lui-même à la box d'ouvrir le port UDP 7777 (UPnP). Si elle refuse, ouvrez-le à la main ; avec une adresse IP partagée entre abonnés, on peut seulement rejoindre un joueur ou passer par un relais.

Une fois reliés, les deux jeux repartent du titre : le premier arrivé est le joueur 1, et chacun joue avec les touches du joueur 1. Le relais et le salon sont retenus dans `"online"`, dans la sauvegarde.

Sous Linux, lancez le jeu avec `--local`, `--relay <adresse> <salon>`, `--host` ou `--join <code>` ; `online --relay-server` ouvre un relais.

## Comment jouer

Envoyez le disque dans le but adverse, ou faites-le retomber dans le camp d'en face. Le premier à 15 points gagne la manche, et il faut deux manches pour gagner le match.

| | A | B | C |
|---|---|---|---|
| **Sans le disque** | Plongeon ; sans direction, parade | Saut | Coup spécial |
| **Avec le disque** | Lancer, dirigé avec les directions | Lob | Lancer spécial |

- Le disque se rattrape en le touchant. **Relancez-le aussitôt** : plus vous attendez, plus le lancer est faible.
- **Lancer courbe** : haut-arrière ou bas-arrière, puis avant + A.
- **Les coups spéciaux** consomment la jauge, qui se remplit avec les rattrapages, les parades et les lancers rapides. Quand elle est pleine, essayez arrière, avant + C ou bas, haut + C : chaque combattant a les siens.
- Terminez l'ARCADE pour débloquer le boss.

## Bugs corrigés

Dans l'original, le code du joueur de droite est une copie de celui de gauche, avec des oublis. Le portage corrige 21 erreurs, dont :

- des coups spéciaux qui gelaient le mauvais joueur ;
- des reculs et des lancers qui partaient dans le mauvais sens ;
- des traînées et des effets affichés sur l'adversaire, ou pas du tout ;
- des cris qui ne sonnaient jamais ;
- un ordinateur qui ne visait jamais le coin du bas.

L'équilibrage n'a pas changé. La liste complète est dans [docs/moteur.md](docs/moteur.md).

## Sauvegarde

La sauvegarde est `Documents\My Games\Crazy Power Disc Perfect\save.json` sous Windows, et dans `~/.local/share` sous Linux. Avec un fichier `portable.txt` à côté du programme, elle va dans un dossier `saves` à côté de lui.

Pour garder l'image du CD ailleurs, choisissez-la avec le bouton Browse, proposé quand elle est introuvable (sous Linux, écrivez son chemin dans `"assets"` → `"path"`).

## Compiler

Avec [Rust](https://rustup.rs) (stable), lancez `build.bat` sous Windows, ou `./build.sh` sous Linux (il faut aussi `pkg-config` et `libasound2-dev`). `build_linux.bat` fait la version Linux depuis Windows, avec WSL. L'archive est écrite dans `target/`.

[docs/](docs/) contient l'étude du jeu original, et [Tools/](Tools/README.md) les outils qui ont servi à la faire.

## Crédits et licence

Le jeu, ses personnages et ses ressources appartiennent à DONGURI et à leurs propriétaires respectifs ; ce portage n'a aucun lien avec eux. La musique est utilisée dans le jeu avec l'accord de ses compositeurs (crédités dans le readme du jeu).

Portage : Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE). [Claude](https://claude.com), l'IA d'Anthropic, a contribué au code.
