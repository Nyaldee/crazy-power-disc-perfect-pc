# Lit un float32 (petit-boutiste) à une ou plusieurs adresses virtuelles de
# l'exe (telles qu'affichées par Ghidra, ImageBase 0x00400000). Sert à relever
# les constantes du jeu (angles, vitesses, gravités...) sans les inventer :
# VA -> offset fichier via les en-têtes de section PE, puis lecture.
# Usage : python -I Tools/readfloat.py <exe> <va_hex> [<va_hex> ...]
#   ex. python -I Tools/readfloat.py CPDP.exe 0x8dc36c 0x8dc4f0
# Lecture seule.
import struct, sys


def sections(data):
    e_lfanew = struct.unpack_from('<I', data, 0x3C)[0]
    assert data[e_lfanew:e_lfanew + 4] == b'PE\x00\x00', "pas un PE"
    coff = e_lfanew + 4
    num_sec = struct.unpack_from('<H', data, coff + 2)[0]
    opt_size = struct.unpack_from('<H', data, coff + 16)[0]
    opt = coff + 20
    image_base = struct.unpack_from('<I', data, opt + 28)[0]
    sec_off = opt + opt_size
    secs = []
    for i in range(num_sec):
        o = sec_off + i * 40
        vsize = struct.unpack_from('<I', data, o + 8)[0]
        va = struct.unpack_from('<I', data, o + 12)[0]
        rsize = struct.unpack_from('<I', data, o + 16)[0]
        raw = struct.unpack_from('<I', data, o + 20)[0]
        secs.append((va, max(vsize, rsize), raw))
    return image_base, secs


def va_to_off(va, image_base, secs):
    rva = va - image_base
    for sva, size, raw in secs:
        if sva <= rva < sva + size:
            return raw + (rva - sva)
    return None


def main():
    if len(sys.argv) < 3:
        print(__doc__ if __doc__ else "usage: readfloat.py <exe> <va_hex>...")
        return
    with open(sys.argv[1], 'rb') as f:
        data = f.read()
    ib, secs = sections(data)
    for a in sys.argv[2:]:
        va = int(a, 16)
        off = va_to_off(va, ib, secs)
        if off is None or off + 4 > len(data):
            print(f"{a} = <hors section>")
            continue
        print(f"{a} = {struct.unpack_from('<f', data, off)[0]!r}")


if __name__ == '__main__':
    main()
