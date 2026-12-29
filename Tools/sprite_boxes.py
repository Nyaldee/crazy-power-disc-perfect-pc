# Isole les sprites d'un atlas .png (déjà décodé) par segmentation en bandes de
# lignes puis segments de colonnes de l'alpha, et sort leurs boîtes englobantes
# serrées (x0, y0, x1, y1). Sert à relever un rectangle précis pour le CHERCHER
# ENSUITE dans le binaire (localiser la table de rects codée en dur) — pas à
# deviner/imiter. Lecture seule.
# Usage : python -I Tools/sprite_boxes.py <atlas.png>
import sys
import numpy as np
from PIL import Image


def runs(mask):
    """Intervalles [a, b) où mask est vrai (runs consécutifs)."""
    out = []
    a = None
    for i, v in enumerate(mask):
        if v and a is None:
            a = i
        elif not v and a is not None:
            out.append((a, i))
            a = None
    if a is not None:
        out.append((a, len(mask)))
    return out


img = Image.open(sys.argv[1]).convert("RGBA")
alpha = np.array(img)[:, :, 3] > 16
boxes = []
for (by0, by1) in runs(alpha.any(axis=1)):
    band = alpha[by0:by1]
    for (x0, x1) in runs(band.any(axis=0)):
        sub = band[:, x0:x1]
        rows = np.where(sub.any(axis=1))[0]
        y0 = by0 + int(rows.min())
        y1 = by0 + int(rows.max()) + 1
        if (x1 - x0) * (y1 - y0) < 300:  # ignore le bruit
            continue
        boxes.append((x0, y0, x1, y1))

print(f"{len(boxes)} sprites  (x0, y0, x1, y1   w x h)")
for (x0, y0, x1, y1) in boxes:
    print(f"  [{x0:4d},{y0:4d},{x1:4d},{y1:4d}]   {x1-x0:3d}x{y1-y0:3d}")
