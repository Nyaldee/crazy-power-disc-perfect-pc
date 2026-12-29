# Crazy Power Disc Perfect — PC port

<p align="center">
  <img src="crazy-power-disc-perfect-pc.png" alt="Crazy Power Disc Perfect" width="300">
</p>

English · [Français](README.fr.md) · [日本語](README.jp.md) · [简体中文](README.zh-CN.md)

Unofficial Windows and Linux port of *Crazy Power Disc Perfect* (クレイジーパワーディスク パーフェクト), a flying-disc battle game by the doujin circle **DONGURI** (PC, 2006). It is rewritten in Rust from the decompiled code: same game, no old dependencies, and the original's bugs fixed.

ARCADE and VERSUS (two players) can be played from start to finish, with all nine fighters and all six stages. The port is still being tested.

> [!IMPORTANT]
> **No game file is included.** You need your own copy of the original game.

## Getting started

1. Put the CD image of your game (the `.bin` file, whatever its name) next to `crazy_power_disc_perfect.exe` (`crazy_power_disc_perfect` on Linux).
2. Run the program. There is nothing to extract or install.

## Controls

| | Player 1 | Player 2 | Gamepad (Xbox) |
|---|---|---|---|
| Move | Arrow keys | W A S D | D-pad or left stick |
| A · B · C | Z · X · C | J · K · L | A · B · X |
| Pause | Space | I | Start |

In the menus, A confirms and B cancels. Alt+Enter or F11 toggles fullscreen; Escape (or Start + Select) quits.

## Online

Two players, each with their own copy, can play VERSUS over the internet. Start `online.exe`, next to the game, or press F2 in the game; you both need the same version of the port.

- **On the same network**: you both click Local, and the games find each other.
- **Through a relay**: type the address of a relay and the same room name. Neither player sees the other's IP address.
- **Directly**: one player hosts and gives the code shown, the other types it. No relay is needed and no IP address is shown, but the two computers know each other's, and a curious player can find it.

Anyone can open a relay: click Open a relay in `online.exe`, and give the players the code shown.

The game asks the router to open UDP port 7777 by itself (UPnP). If the router refuses, open the port on it by hand; behind an IP address shared between subscribers, only joining and relays work.

Once linked, both games restart from the title: the first to arrive is player 1, and each player uses the player 1 controls. The relay and room name are remembered in `"online"` in the save file.

On Linux, start the game with `--local`, `--relay <address> <room>`, `--host` or `--join <code>`; `online --relay-server` opens a relay.

## How to play

Send the disc into the opponent's goal, or make it land on their side. The first to 15 points takes the round, and two rounds win the match.

| | A | B | C |
|---|---|---|---|
| **Without the disc** | Dive; without a direction, parry | Jump | Special move |
| **With the disc** | Throw, aimed with the directions | Lob | Special throw |

- You catch the disc by touching it. **Throw it back at once**: the longer you wait, the weaker the throw.
- **Curved throw**: up-back or down-back, then forward + A.
- **Special moves** use up the gauge, which fills with catches, parries and quick throws. With a full gauge, try back, forward + C or down, up + C: each fighter has their own.
- Finish ARCADE to unlock the boss.

## Fixed bugs

The original's code for the right-hand player is a copy of the left-hand player's, with some slips. The port fixes 21 mistakes, including:

- special moves that froze the wrong player;
- recoils and throws that started in the wrong direction;
- trails and effects shown on the opponent, or not shown at all;
- shouts that never played;
- computer opponents that never aimed at the bottom corner.

The balance is unchanged. The full list is in [docs/moteur.md](docs/moteur.md) (in French).

## Saves

The save file is `Documents\My Games\Crazy Power Disc Perfect\save.json` on Windows, and in `~/.local/share` on Linux. With a `portable.txt` file next to the program, it goes to a `saves` folder next to it.

To keep the CD image elsewhere, choose it with the Browse button that appears when it is not found (on Linux, write its path in `"assets"` → `"path"`).

## Building

With [Rust](https://rustup.rs) (stable), run `build.bat` on Windows, or `./build.sh` on Linux (which also needs `pkg-config` and `libasound2-dev`). `build_linux.bat` makes the Linux version from Windows, through WSL. The archive is written to `target/`.

[docs/](docs/) holds the study of the original game (in French), and [Tools/](Tools/README.md) the tools used for it.

## Credits and license

The game, its characters and its assets belong to DONGURI and their respective owners; this port is not affiliated with them. The music was used in the game with its composers' permission (credited in the game's own readme).

Port: Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE). [Claude](https://claude.com), Anthropic's AI, contributed to the code.
