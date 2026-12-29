#!/usr/bin/env python3
"""Analyse d3d9proxy.log → rects d'atlas par texture.

Usage : python parse_log.py d3d9proxy.log [--tex N] [--frames A-B]

Regroupe les dessins de sprite, déduplique les rects (en pixels d'atlas) et
compte leurs occurrences, par texture. Sert à relever les frames réellement
dessinées par le jeu (repos, marche, lancer…) pour les câbler fidèlement.
"""
import re
import sys
import argparse
from collections import defaultdict

CRE = re.compile(r"CREATETEX #(\d+) (\w+) (\d+)x(\d+)")
# F<frame> UP|IUP tex#<i>(<ptr> <w>x<h>) ... px=(x0,y0)-(x1,y1)
DRAW = re.compile(
    r"F(\d+) (UP|IUP|DP) tex#(-?\d+)\([0-9A-Fa-fx]+ (\d+)x(\d+)\).*?"
    r"stride=(\d+).*?screen=\(([-\d.]+),([-\d.]+)\)-\(([-\d.]+),([-\d.]+)\).*?"
    r"px=\(([-\d.]+),([-\d.]+)\)-\(([-\d.]+),([-\d.]+)\)"
)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("log")
    ap.add_argument("--tex", type=int, default=None, help="ne montrer qu'une texture")
    ap.add_argument("--frames", default=None, help="plage d'images A-B")
    args = ap.parse_args()

    fmin = fmax = None
    if args.frames:
        a, b = args.frames.split("-")
        fmin, fmax = int(a), int(b)

    textures = {}  # idx -> (w,h)
    # (tex, px-rect-arrondi) -> [count, premiere_frame, derniere_frame, stride]
    rects = defaultdict(lambda: [0, None, None, 0])

    with open(args.log, "r", errors="replace") as f:
        for line in f:
            m = CRE.search(line)
            if m:
                textures[int(m.group(1))] = (int(m.group(3)), int(m.group(4)))
                continue
            d = DRAW.search(line)
            if not d:
                continue
            frame = int(d.group(1))
            if fmin is not None and not (fmin <= frame <= fmax):
                continue
            tex = int(d.group(3))
            if args.tex is not None and tex != args.tex:
                continue
            stride = int(d.group(6))
            px = tuple(round(float(d.group(i))) for i in (11, 12, 13, 14))
            key = (tex, px)
            e = rects[key]
            e[0] += 1
            if e[1] is None:
                e[1] = frame
            e[2] = frame
            e[3] = stride

    print("=== Textures créées (ordre = ordre de chargement des atlas) ===")
    for idx in sorted(textures):
        w, h = textures[idx]
        print(f"  tex#{idx} : {w}x{h}")
    print()
    print("=== Rects d'atlas dessinés (px), par texture ===")
    print("  tex  rect (x0,y0)-(x1,y1)      LxH     n     images")
    for (tex, px), (n, f0, f1, stride) in sorted(
        rects.items(), key=lambda kv: (kv[0][0], -kv[1][0])
    ):
        w = px[2] - px[0]
        h = px[3] - px[1]
        print(f"  #{tex:<3} ({px[0]:>4},{px[1]:>4})-({px[2]:>4},{px[3]:>4})  "
              f"{w:>3}x{h:<3}  {n:>4}  F{f0}..F{f1}")


if __name__ == "__main__":
    main()
