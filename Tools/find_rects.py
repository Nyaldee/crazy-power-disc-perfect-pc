# Cherche dans l'exe les rectangles de sprites relevés sur l'atlas (sortie de
# sprite_boxes.py), pour localiser la TABLE DE RECTS codée en dur. Pour chaque
# boîte, essaie plusieurs formats (int16, 4 valeurs consécutives) et signale les
# offsets. Vectorisé numpy. Décode, n'invente pas. Lecture seule.
# Usage : python -I Tools/find_rects.py <exe> [tol]
import sys
import numpy as np

exe = sys.argv[1]
tol = int(sys.argv[2]) if len(sys.argv) > 2 else 0
data = np.frombuffer(open(exe, "rb").read(), dtype=np.uint8).astype(np.int32)
# int16 signé à CHAQUE offset d'octet (LE).
u16 = data[:-1] | (data[1:] << 8)
v16 = u16.astype(np.int16).astype(np.int32)  # v16[i] = int16 à l'octet i

boxes = [
    (1,0,96,87),(98,0,193,87),(194,1,289,87),(291,1,387,87),(827,4,905,88),
    (0,101,119,185),(138,96,246,177),(282,101,370,182),(422,101,512,181),
    (533,110,659,180),(661,112,780,185),(813,103,906,185),
    (10,201,98,303),(114,197,197,315),(213,197,289,321),(317,192,392,321),
    (398,202,486,303),(495,200,578,315),(600,194,676,320),(694,192,769,321),
    (24,367,104,471),(140,355,228,460),(249,359,345,451),(362,380,469,443),
    (482,367,562,471),(594,355,682,460),(711,359,807,451),(828,380,935,442),
    (0,526,101,601),(107,497,198,592),(230,489,289,600),(336,480,393,606),
    (408,500,509,598),(531,493,587,597),(647,485,725,570),(734,480,817,576),
    (822,488,912,568),(2,614,176,685),(185,614,347,683),(389,608,481,692),
    (575,610,645,703),(4,704,79,863),(94,706,172,866),(186,752,264,836),
    (281,741,371,834),(378,707,466,847),(473,704,562,840),(564,727,642,811),
    (665,735,755,828),(2,872,126,996),(130,870,259,995),(263,870,353,1016),
    (354,872,444,1019),(450,920,528,1005),(532,890,602,998),(614,870,672,1006),
    (693,872,752,1006),
]


def seqs(box):
    x0, y0, x1, y1 = box
    # Variante Y inversé (atlas bas-haut, origine en bas, H = 1024).
    fy0, fy1 = 1024 - y1, 1024 - y0
    return {"LTRB": (x0, y0, x1, y1), "XYWH": (x0, y0, x1 - x0, y1 - y0),
            "LRTB": (x0, x1, y0, y1),
            "LTRB_yf": (x0, fy0, x1, fy1), "XYWH_yf": (x0, fy0, x1 - x0, y1 - y0)}


def near(arr, val):
    return np.abs(arr - val) <= tol


N = len(v16)
found = 0
for bi, box in enumerate(boxes):
    for name, (a, b, c, d) in seqs(box).items():
        # 4 int16 consécutifs = octets i, i+2, i+4, i+6
        m = near(v16[0:N-6], a) & near(v16[2:N-4], b) & near(v16[4:N-2], c) & near(v16[6:N], d)
        for off in np.where(m)[0]:
            print(f"box#{bi} {box} fmt={name} @ file 0x{int(off):x}")
            found += 1
print(f"total hits: {found}")
