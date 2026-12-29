"""Les chaînes lisibles d'un exécutable (ASCII et Shift-JIS), avec leur
position dans le fichier et, quand on peut, leur adresse virtuelle. Sert à
trouver les chemins d'assets (« cpdp_data/... »), les textes des menus, les
noms de shaders, etc. Un motif (expression régulière, insensible à la casse)
filtre la sortie. Lecture seule ; rien n'est exécuté.

Usage : python -I pe_strings.py <fichier.exe> [motif] [--min N] [--sjis]
  --min N : longueur minimale (défaut 5)
  --sjis  : aussi les chaînes japonaises Shift-JIS (sinon ASCII seul)
"""

import re
import struct
import sys


def sections(data):
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    coff = pe + 4
    opt = coff + 20
    magic = struct.unpack_from("<H", data, opt)[0]
    # ImageBase : offset 24 en PE32+ (8 o), 28 en PE32.
    base = struct.unpack_from("<Q" if magic == 0x20B else "<I", data, opt + (24 if magic == 0x20B else 28))[0]
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    sec = opt + struct.unpack_from("<H", data, coff + 16)[0]
    out = []
    for i in range(nsec):
        o = sec + i * 40
        vsz = struct.unpack_from("<I", data, o + 8)[0]
        rva = struct.unpack_from("<I", data, o + 12)[0]
        rsz = struct.unpack_from("<I", data, o + 16)[0]
        raw = struct.unpack_from("<I", data, o + 20)[0]
        out.append((raw, rsz, base + rva))
    return out


def off_to_va(secs, off):
    for raw, rsz, va in secs:
        if raw <= off < raw + rsz:
            return va + (off - raw)
    return None


def ascii_runs(data, minlen):
    for m in re.finditer(rb"[\x20-\x7E]{%d,}" % minlen, data):
        yield m.start(), m.group().decode("latin1")


def sjis_runs(data, minlen):
    # Shift-JIS : octets de tête 0x81-0x9F / 0xE0-0xFC suivis d'un octet de
    # queue valide, ou ASCII. On retient les suites contenant au moins un
    # caractère japonais (deux octets).
    i, n = 0, len(data)
    while i < n:
        j, has2 = i, False
        while j < n:
            b = data[j]
            if 0x20 <= b <= 0x7E:
                j += 1
            elif (0x81 <= b <= 0x9F or 0xE0 <= b <= 0xFC) and j + 1 < n and (0x40 <= data[j + 1] <= 0x7E or 0x80 <= data[j + 1] <= 0xFC):
                j += 2
                has2 = True
            else:
                break
        if has2 and j - i >= minlen:
            try:
                yield i, data[i:j].decode("cp932")
            except UnicodeDecodeError:
                pass
        i = j + 1 if j == i else j


def main(argv):
    path = argv[0]
    pattern = None
    minlen = 5
    sjis = False
    rest = argv[1:]
    while rest:
        a = rest.pop(0)
        if a == "--min":
            minlen = int(rest.pop(0))
        elif a == "--sjis":
            sjis = True
        else:
            pattern = a
    rx = re.compile(pattern, re.I) if pattern else None

    with open(path, "rb") as f:
        data = f.read()
    secs = sections(data)

    runs = list(ascii_runs(data, minlen))
    if sjis:
        runs += list(sjis_runs(data, minlen))
    runs.sort()
    for off, s in runs:
        if rx and not rx.search(s):
            continue
        va = off_to_va(secs, off)
        where = f"0x{va:08X}" if va is not None else "        ?"
        print(f"{where}  file+0x{off:06X}  {s}")


if __name__ == "__main__":
    if not sys.argv[1:]:
        sys.exit(__doc__)
    main(sys.argv[1:])
