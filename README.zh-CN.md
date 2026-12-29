# Crazy Power Disc Perfect — PC 移植版

<p align="center">
  <img src="crazy-power-disc-perfect-pc.png" alt="Crazy Power Disc Perfect" width="300">
</p>

[English](README.md) · [Français](README.fr.md) · [日本語](README.jp.md) · 简体中文

《Crazy Power Disc Perfect》（クレイジーパワーディスク パーフェクト）的非官方 Windows / Linux 移植版。原作是同人社团 **DONGURI** 制作的飞盘对战游戏（PC，2006 年）。本移植根据反编译的代码用 Rust 重写：游戏内容不变，不再依赖旧环境，并修正了原版的 bug。

ARCADE 和 VERSUS（双人对战）都可以从头玩到尾，九名角色和六个关卡全部可用。目前仍在测试中。

> [!IMPORTANT]
> **不包含任何游戏文件。** 你需要自备原版游戏。

## 开始游戏

1. 将游戏的 CD 镜像（`.bin` 文件，文件名任意）放在 `crazy_power_disc_perfect.exe`（Linux 上为 `crazy_power_disc_perfect`）旁边。
2. 运行程序。无需解压或安装。

## 操作

| | 1P | 2P | 手柄（Xbox） |
|---|---|---|---|
| 移动 | 方向键 | W A S D | 十字键或左摇杆 |
| A · B · C | Z · X · C | J · K · L | A · B · X |
| 暂停 | Space | I | Start |

在菜单中，A 确认，B 取消。Alt+Enter 或 F11 切换全屏，Escape（或 Start + Select）退出。

## 在线对战

两名玩家各自拥有游戏后，可以通过互联网进行 VERSUS 对战。启动游戏旁边的 `online.exe`，或在游戏中按 F2；双方的移植版版本必须相同。

- **同一网络**：双方都点击 Local，游戏会自动找到对方。
- **通过中继**：输入中继的地址和相同的房间名。双方都看不到对方的 IP 地址。
- **直接连接**：一名玩家做主机并告知显示的代码，另一名输入该代码。不需要中继，也不会显示 IP 地址，但两台电脑知道彼此的地址，有心人可以查到。

任何人都可以开设中继：在 `online.exe` 中点击 Open a relay，然后把显示的代码告诉玩家。

游戏会自动请求路由器开放 UDP 端口 7777（UPnP）。如果路由器拒绝，请手动开放；如果 IP 地址由多个用户共享，则只能加入他人或使用中继。

连接后，两边的游戏都从标题画面开始：先进入的是玩家 1，双方都使用玩家 1 的按键。中继和房间名保存在存档的 `"online"` 中。

在 Linux 上，请用 `--local`、`--relay <地址> <房间名>`、`--host` 或 `--join <代码>` 启动游戏；`online --relay-server` 可开设中继。

## 玩法

把飞盘打进对方球门，或让它落在对方半场即可得分。先得 15 分者赢下一局，先赢两局者获胜。

| | A | B | C |
|---|---|---|---|
| **未持盘** | 飞扑；不按方向时为格挡 | 跳跃 | 必杀技 |
| **持盘** | 投掷，用方向键瞄准 | 高吊 | 必杀投掷 |

- 碰到飞盘即可接住。**接住后立刻投回去**：等得越久，投掷越弱。
- **弧线投掷**：后上或后下，然后前 + A。
- **必杀技**会消耗能量槽。接盘、格挡和快速投掷都能积攒能量。能量满时，试试后、前 + C 或下、上 + C：每名角色的招式各不相同。
- 通关 ARCADE 即可解锁 Boss。

## 修正的 bug

原版中，右侧玩家的代码是从左侧复制来的，留下了一些疏漏。本移植修正了 21 处错误，例如：

- 必杀技定住了错误的玩家；
- 后坐或投掷的方向相反；
- 拖尾和特效出现在对手身上，或根本不出现；
- 本该响起的喊声从不播放；
- 电脑从不瞄准下方的角落。

游戏平衡没有改动。完整列表见 [docs/moteur.md](docs/moteur.md)（法语）。

## 存档

存档文件在 Windows 上为 `Documents\My Games\Crazy Power Disc Perfect\save.json`，在 Linux 上位于 `~/.local/share` 中。如果在程序旁边放一个 `portable.txt` 文件，存档会保存到旁边的 `saves` 文件夹。

如需把光盘镜像放在别处，找不到镜像时点击 Browse 按钮选择即可（在 Linux 上，请在 `"assets"` → `"path"` 中填写其路径）。

## 构建

安装 [Rust](https://rustup.rs)（stable）后，在 Windows 上运行 `build.bat`，在 Linux 上运行 `./build.sh`（还需要 `pkg-config` 和 `libasound2-dev`）。`build_linux.bat` 可在 Windows 上通过 WSL 构建 Linux 版。压缩包生成在 `target/` 中。

[docs/](docs/) 是对原版游戏的研究（法语），[Tools/](Tools/README.md) 是研究所用的工具。

## 致谢与许可证

游戏、角色及素材的权利归 DONGURI 及各自的权利人所有，本移植与其无任何关联。音乐经作曲者许可用于游戏中（作曲者见游戏自带的 readme）。

移植版：Copyright (C) 2026 Nyaldee，[GNU GPL v3.0](LICENSE)。Anthropic 的 AI [Claude](https://claude.com) 参与了代码编写。
