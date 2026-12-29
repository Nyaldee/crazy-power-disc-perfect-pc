"""Inspecte un fichier du jeu déjà décodé (sortie de extract.py, dans
Tools/work/disc/) : taille, premiers octets en hexadécimal, et les signatures
connues qu'il contient (JPEG, Ogg Vorbis, DDS/DXT, RIFF/WAV, PNG, bitmap) avec
leur position. Sert à reconnaître un format, ou un second flux caché dans
un fichier. Lecture seule.

Usage : python -I Tools/suk_peek.py <fichier> [--scan]
  --scan : cherche toutes les signatures dans tout le fichier (plus long)
"""

import sys

SIGS = [
    (b"\xFF\xD8\xFF", "JPEG"),
    (b"OggS", "Ogg"),
    (b"DDS ", "DDS (texture DXT)"),
    (b"RIFF", "RIFF/WAV"),
    (b"\x89PNG\r\n\x1a\n", "PNG"),
    (b"BM", "BMP"),
]


def hexdump(data, base=0, length=256):
    for o in range(0, min(length, len(data)), 16):
        row = data[o:o + 16]
        hexs = " ".join(f"{b:02X}" for b in row)
        text = "".join(chr(b) if 0x20 <= b < 0x7F else "." for b in row)
        print(f"  {base + o:08X}  {hexs:<47}  {text}")


def main(path, scan):
    with open(path, "rb") as f:
        data = f.read()
    print(f"Fichier : {path}")
    print(f"Taille  : {len(data)} octets (0x{len(data):X})")
    print("\nDébut :")
    hexdump(data, 0, 256)

    print("\nSignatures :")
    found = False
    for sig, name in SIGS:
        start = 0
        hits = []
        while True:
            i = data.find(sig, start)
            if i < 0:
                break
            hits.append(i)
            if not scan and len(hits) >= 1:
                break
            start = i + 1
        if hits:
            found = True
            where = ", ".join(f"0x{h:X}" for h in hits[:8])
            more = " ..." if len(hits) > 8 else ""
            count = f" ({len(hits)})" if scan else ""
            print(f"  {name}{count} : {where}{more}")
    if not found:
        print("  aucune signature connue (format propre à reverser)")


if __name__ == "__main__":
    if not sys.argv[1:]:
        sys.exit(__doc__)
    main(sys.argv[1], "--scan" in sys.argv[2:])
