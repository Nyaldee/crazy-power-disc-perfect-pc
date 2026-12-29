"""En-têtes d'un exécutable Windows (PE) : machine, sous-système, base de
chargement, point d'entrée, sections (adresse virtuelle, tailles, droits) et
table des imports (DLL et fonctions appelées). Sert à situer le code du jeu et
ses dépendances (Direct3D 9, FMOD, DirectInput...). Lecture seule ; rien n'est
exécuté.

Usage : python -I pe_info.py <fichier.exe>
"""

import struct
import sys


def u16(b, o):
    return struct.unpack_from("<H", b, o)[0]


def u32(b, o):
    return struct.unpack_from("<I", b, o)[0]


MACHINES = {0x014C: "x86 (i386)", 0x8664: "x64 (AMD64)", 0x01C0: "ARM"}
SUBSYSTEMS = {1: "native", 2: "Windows GUI", 3: "Windows console"}


def main(path):
    with open(path, "rb") as f:
        data = f.read()
    if data[:2] != b"MZ":
        sys.exit("Pas un exécutable MZ/PE.")
    pe = u32(data, 0x3C)
    if data[pe:pe + 4] != b"PE\0\0":
        sys.exit("Signature PE introuvable.")
    coff = pe + 4
    machine = u16(data, coff)
    nsec = u16(data, coff + 2)
    opt = coff + 20
    magic = u16(data, opt)  # 0x10B = PE32, 0x20B = PE32+
    plus = magic == 0x20B
    entry = u32(data, opt + 16)
    # ImageBase : offset 24 en PE32+ (8 o, pas de BaseOfData), 28 en PE32.
    base = struct.unpack_from("<Q" if plus else "<I", data, opt + (24 if plus else 28))[0]
    subsys = u16(data, opt + 68)
    ndirs = u32(data, opt + (108 if plus else 92))
    dirs = opt + (112 if plus else 96)

    print(f"Fichier       : {path}")
    print(f"Machine       : 0x{machine:04X} {MACHINES.get(machine, '?')}")
    print(f"Format        : {'PE32+' if plus else 'PE32'}")
    print(f"Sous-système  : {subsys} {SUBSYSTEMS.get(subsys, '?')}")
    print(f"Base          : 0x{base:08X}")
    print(f"Point d'entrée: 0x{base + entry:08X} (RVA 0x{entry:08X})")

    # Sections.
    sec = opt + u16(data, coff + 16)  # SizeOfOptionalHeader
    sections = []
    print("\nSections :")
    print(f"  {'nom':8} {'RVA':>10} {'v.taille':>10} {'brut':>10} {'droits'}")
    for i in range(nsec):
        o = sec + i * 40
        name = data[o:o + 8].split(b"\0")[0].decode("latin1")
        vsz = u32(data, o + 8)
        rva = u32(data, o + 12)
        rsz = u32(data, o + 16)
        raw = u32(data, o + 20)
        ch = u32(data, o + 36)
        rights = ("r" if ch & 0x40000000 else "-") + ("w" if ch & 0x80000000 else "-") + ("x" if ch & 0x20000000 else "-")
        sections.append((rva, vsz, raw, rsz))
        print(f"  {name:8} 0x{rva:08X} {vsz:>10} {rsz:>10} {rights} (fichier +0x{raw:X})")

    def rva_to_off(rva):
        for srva, vsz, raw, rsz in sections:
            if srva <= rva < srva + max(vsz, rsz):
                return raw + (rva - srva)
        return None

    def cstr(rva):
        o = rva_to_off(rva)
        if o is None:
            return "?"
        end = data.index(b"\0", o)
        return data[o:end].decode("latin1", "replace")

    # Table des imports (répertoire 1).
    if ndirs > 1:
        irva = u32(data, dirs + 8)
        if irva:
            print("\nImports :")
            o = rva_to_off(irva)
            while o and u32(data, o + 12):  # Name RVA
                dll = cstr(u32(data, o + 12))
                thunk = u32(data, o) or u32(data, o + 16)  # OriginalFirstThunk, sinon FirstThunk
                names = []
                t = rva_to_off(thunk)
                while t:
                    ent = struct.unpack_from("<Q" if plus else "<I", data, t)[0]
                    if ent == 0:
                        break
                    high = 1 << (63 if plus else 31)
                    if ent & high:
                        names.append(f"#{ent & 0xFFFF}")  # import par ordinal
                    else:
                        names.append(cstr((ent & 0x7FFFFFFF) + 2))  # saute le Hint (2 o.)
                    t += 8 if plus else 4
                print(f"  {dll} ({len(names)}) : {', '.join(names[:12])}{' ...' if len(names) > 12 else ''}")
                o += 20


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
