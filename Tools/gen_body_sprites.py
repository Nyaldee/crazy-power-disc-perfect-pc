"""Transcrit en Rust une fonction de dessin du corps d'un combattant.

Le jeu dessine le corps de chaque sorte, pour chaque joueur, par une fonction
de la forme ``FUN_0051f1c0(x, y, z, sous-état, état, …)`` : un ``switch`` sur
l'état, des seuils sur le sous-état, et pour chaque image le quad à l'écran
(décalé du point ``(x, y + z)``), son rectangle source (en pixels d'atlas,
divisés par la taille de la première feuille), la feuille et un fondu rouge.
Ce script lit le pseudo-C de Ghidra (avec ses commentaires « donnée ») et
écrit la fonction Rust équivalente, instruction par instruction ; les doubles
sont lus dans la copie de l'exe de ``Tools/work``.

Usage : python -I Tools/gen_body_sprites.py <fichier.c> <adresse> <nom_rust> > sortie.rs
"""

import re
import struct
import sys
from pathlib import Path

# La copie de l'exe que ``decompile.bat`` analyse, pour les doubles que les
# commentaires de l'export ne donnent qu'à moitié.
EXE = Path(__file__).parent / "work" / "CPDP.exe"


def read_function(path, addr):
    lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
    start = next(i for i, l in enumerate(lines) if l.startswith(f"// FUN_{addr} @"))
    end = next((i for i in range(start + 1, len(lines)) if re.match(r"^// FUN_[0-9a-f]{8} @", lines[i])), len(lines))
    return lines[start:end]


def constants(lines):
    """Les valeurs des données, d'après les commentaires « donnée … flottant »."""
    table = {}
    for l in lines:
        m = re.match(r"^//\s+donn\S* ([0-9a-f]{8}) : -?\d+ \(0x([0-9a-f]{8})\)", l)
        if m:
            table[m.group(1)] = struct.unpack("<f", struct.pack("<I", int(m.group(2), 16)))[0]
    return table


def read_double(exe, va):
    """Le double à une adresse de l'exe (ImageBase 0x00400000)."""
    data = open(exe, "rb").read()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    count, opt = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    rva = va - 0x400000
    for i in range(count):
        o = pe + 24 + opt + 40 * i
        size, start, _, raw = struct.unpack_from("<4I", data, o + 8)
        if start <= rva < start + size:
            return struct.unpack_from("<d", data, raw + rva - start)[0]
    raise ValueError(f"{va:#x} hors des sections")


def statements(body):
    """Recolle les instructions coupées par Ghidra."""
    out, cur = [], ""
    for raw in body:
        s = raw.strip()
        if not s or s.startswith("/*"):
            continue
        cur = f"{cur} {s}".strip()
        if cur.endswith((";", "{", "}")) or re.match(r"^(case .*|default):$", cur):
            out.append(cur)
            cur = ""
    return out


def signed_remainders(stmts):
    """Le reste signé par une puissance de deux, que MSVC écrit
    ``r = n & 0x80000007; if ((int)r < 0) { r = (r - 1 | 0xfffffff8) + 1; }``,
    redevient ``r = n % 8;``."""
    out, i = [], 0
    while i < len(stmts):
        m = re.match(r"^(local_\w+) = (param_4) & 0x80000(00[0-9a-f]);$", stmts[i])
        if m and i + 3 < len(stmts):
            var, n = m.group(1), int(m.group(3), 16) + 1
            fix = [f"if ((int){var} < 0) {{", f"{var} = ({var} - 1 | {0x100000000 - n:#x}) + 1;", "}"]
            if stmts[i + 1 : i + 4] == fix:
                out.append(f"{var} = {m.group(2)} % {n};")
                i += 4
                continue
        out.append(stmts[i])
        i += 1
    return out


def name_draws(stmts):
    """La variable où Ghidra range les tirages (``uVar2``, ``uVar3``… selon la
    fonction) prend le nom ``drawn``."""
    found = {m.group(1) for s in stmts if (m := re.match(r"^(uVar\d+) = game_rand\(\);$", s))}
    for var in found:
        stmts = [re.sub(rf"\b{var}\b", "drawn", s) for s in stmts]
    return stmts


def random_picks(stmts):
    """Le reste signé d'un tirage du jeu par une puissance de deux (une image
    choisie au hasard), que MSVC écrit ``v = CONCAT22(…,drawn) & 0x80000001;``
    suivi de la même correction de signe, devient ``pick = tirage % 2;`` ;
    la variable est renommée ``pick`` partout."""
    out, renames, i = [], {}, 0
    while i < len(stmts):
        m = re.match(r"^(\w+) = CONCAT22\(extraout_var\w*,drawn\) & 0x80000(00[0-9a-f]);$", stmts[i])
        if m and i + 3 < len(stmts):
            var, n = m.group(1), int(m.group(2), 16) + 1
            fix = [f"if ((int){var} < 0) {{", f"{var} = ({var} - 1 | {0x100000000 - n:#x}) + 1;", "}"]
            if stmts[i + 1 : i + 4] == fix:
                renames[var] = "pick"
                out.append(f"pick = i32::from(rng.next_u15()) % {n};")
                i += 4
                continue
        out.append(stmts[i])
        i += 1
    for var, name in renames.items():
        out = [re.sub(rf"\b{var}\b", name, s) for s in out]
    return out


def literal(v):
    """Le plus court littéral décimal qui redonne ce flottant 32 bits."""
    bits = struct.pack("<f", v)
    for digits in range(1, 10):
        r = f"{v:.{digits}g}"
        if struct.pack("<f", float(r)) == bits:
            break
    return r if ("." in r or "e" in r) else r + ".0"


def integer_offsets(s, ints):
    """Un calcul entier ajouté à une coordonnée (un sprite qui oscille avec son
    cycle), ``(float)(10 - (int)(cycle - 0x1e) / 3)`` : il se fait en entiers,
    puis se convertit."""
    start = 0
    while (i := s.find("(float)(", start)) >= 0:
        depth, j = 0, i + len("(float)")
        for j in range(j, len(s)):
            depth += (s[j] == "(") - (s[j] == ")")
            if depth == 0:
                break
        inner = s[i + len("(float)") : j + 1].replace("(int)", "")
        if " / " in inner and all(w in ints or w[0].isdigit() for w in re.findall(r"\w+", inner)):
            s = f"{s[:i]}({inner} as f32){s[j + 1:]}"
        start = i + 1
    return s


def main():
    path, addr, name = sys.argv[1:4]
    lines = read_function(path, addr)
    data = constants(lines)
    code = [l for l in lines if not l.startswith("//")]
    stmts = random_picks(name_draws(signed_remainders(statements(code))))

    # Les variables, d'après la pose du quad en fin de fonction.
    text = "\n".join(stmts)
    verts = re.findall(r"FUN_00404370\(local_\w+,(local_\w+),(local_\w+),0\)", text)
    uvs = re.findall(r"FUN_00404340\(local_\w+,(local_\w+),(local_\w+)\)", text)
    names = {
        verts[0][0]: "left", verts[0][1]: "top", verts[3][0]: "right", verts[3][1]: "bottom",
        uvs[0][0]: "u0", uvs[0][1]: "v0", uvs[3][0]: "u1", uvs[3][1]: "v1",
    }
    names[re.search(r"\+ (local_\w+) \* 4 \+ 4\)", text).group(1)] = "sheet"
    fade = re.search(r"FUN_004043a0\(local_\w+,0x3f800000,_DAT_008dc250 - (local_\w+)", text)
    if fade:
        names[fade.group(1)] = "fade"
    # La teinte du sprite. Une traînée reçoit son fondu en dernier paramètre.
    tint = re.search(r"FUN_004043a0\(local_\w+,([^()]*)\);", text).group(1)
    trail = "param_6" in tint
    # La taille de la première feuille du joueur (ses dimensions rangées par
    # le chargeur), qui divise toutes les coordonnées sources.
    dims = re.findall(r"(local_\w+) = \(float\)\*\(uint \*\)\(\(int\)this \+ 0x[0-9a-f]+\);", text)
    names[dims[0]] = "sheet_w"
    names[dims[1]] = "sheet_h"
    jitters = re.findall(r"(local_\w+) = \(float\)\(int\)\(CONCAT44\(\(int\)extraout_var\w* >> 0xf,CONCAT22\(extraout_var\w*,drawn\)\) % 10\s*\)", text)
    for var, jn in zip(jitters, ("jitter_x", "jitter_y")):
        names[var] = jn
    params = {"param_1": "x", "param_2": "y", "param_3": "z", "param_4": "substate"}
    if trail:
        params["param_6"] = "fade"
    # La croissance du sprite avec la hauteur (les sauts), et le cycle d'une
    # animation qui boucle sur le sous-état.
    for var, size in re.findall(r"(local_\w+) = \(_DAT_008dc250 - param_3 \* _DAT_\w+\) \* (_DAT_\w+) - ", text):
        names.setdefault(var, None)
    growth = re.findall(r"(local_\w+) = \(_DAT_008dc250 - param_3 \* _DAT_\w+\) \* _DAT_\w+ - _DAT_\w+;", text)
    for i, var in enumerate(dict.fromkeys(growth)):
        names[var] = ("grow_w", "grow_h")[i]
    for var in re.findall(r"(local_\w+|iVar\d+) = (?:\(int\))?param_4 % ", text):
        names[var] = "cycle"

    # Le bord d'un sprite qui tremble, que Ghidra calcule à part.
    for var in re.findall(r"\b(fVar\d+) = \(?param_1", text):
        names[var] = "edge"

    # Le corps du switch.
    s0 = next(i for i, s in enumerate(stmts) if s.startswith("switch(param_5)"))
    depth, s1 = 0, None
    for i in range(s0, len(stmts)):
        depth += stmts[i].count("{") - stmts[i].count("}")
        if depth == 0:
            s1 = i
            break
    body = stmts[s0 + 1 : s1]

    counters = {"param_4"} | {k for k, v in names.items() if v == "cycle"}

    def expr(s):
        s = integer_offsets(s, counters)
        # Un tirage ajouté aussitôt à une coordonnée (un coin qui tremble).
        s = re.sub(
            r"\(float\)\((?:uint|int)\)\(CONCAT44\(\(int\)extraout_var\w* >> 0xf,CONCAT22\(extraout_var\w*,drawn\)\) % (\w+)\)(?= \+ )",
            r"f32::from(rng.next_u15() % \1)",
            s,
        )
        # Un tirage du jeu dans une branche (une image choisie au hasard).
        s = re.sub(
            r"\((?:uint|int)\)\(CONCAT44\(\(int\)extraout_var\w* >> 0xf,CONCAT22\(extraout_var\w*,drawn\)\) % (\w+)\)",
            r"i32::from(rng.next_u15()) % \1",
            s,
        )
        # Un tirage ajouté à une coordonnée (un sprite qui tremble).
        s = re.sub(r"\(float\)\(int\)pick\b", "(pick as f32)", s)
        # Le sous-état ajouté à une coordonnée (un sprite qui glisse).
        s = re.sub(r"\(float\)(?:\(int\))?param_4\b", "(param_4 as f32)", s)
        # Le sous-état et les cycles sont des entiers signés en Rust : leurs
        # conversions en int (Ghidra type parfois le sous-état non signé)
        # n'y changent rien.
        s = re.sub(r"\(int\)(?=param_4\b|local_\w+\b|\(-?\w+ - param_4\))", "", s)
        # Un entier multiplié par un double de l'exe (`(float)_DAT_…`, lu en
        # qword par le coprocesseur) : le produit se fait en double.
        s = re.sub(
            r"\(float\)\((-?\w+ - param_4)\) \* \(float\)_?DAT_([0-9a-f]{8})",
            lambda m: f"(({m.group(1)}) as f64 * {read_double(EXE, int(m.group(2), 16))!r}) as f32",
            s,
        )
        if re.search(r"\(float\)_?DAT_", s):
            sys.exit(f"double non traité : {s}")
        s = re.sub(r"_?DAT_([0-9a-f]{8})", lambda m: literal(data[m.group(1)]), s)
        s = re.sub(r"\(float\)\((-?\w+ - param_4)\)", r"(\1) as f32", s)
        s = re.sub(r"\(float\)\((param_4 \* \w+)\)", r"(\1) as f32", s)
        s = s.replace("(float)", "")
        for k, v in params.items():
            s = re.sub(rf"\b{k}\b", v, s)
        s = re.sub(r"\b(?:local_\w+|fVar\d+|iVar\d+)\b", lambda m: names.get(m.group(0), m.group(0)), s)
        s = re.sub(r"\b(\d+) - substate\b", r"\1 - substate", s)
        return s

    arms, cur_labels, cur_body = [], [], []
    for s in body:
        m = re.match(r"^case (\w+):$", s)
        if m:
            if cur_body:
                arms.append((cur_labels, cur_body))
                cur_labels, cur_body = [], []
            cur_labels.append(m.group(1))
            continue
        if s == "drawn = game_rand();":
            continue
        if s == "game_rand();":
            # Un tirage dont le jeu jette le résultat.
            s = "rng.next_u15();"
        if s == "break;":
            arms.append((cur_labels, cur_body))
            cur_labels, cur_body = [], []
            continue
        cur_body.append(s)
    if cur_labels:
        arms.append((cur_labels, cur_body))

    ints = {"cycle", "pick"}

    out = []
    out.append(f"/// Transcrit de `FUN_{addr}` par `Tools/gen_body_sprites.py`.")
    out.append("#[allow(clippy::excessive_precision, clippy::collapsible_else_if, clippy::assign_op_pattern, clippy::ifs_same_cond, clippy::if_same_then_else, clippy::manual_range_contains, " + ("clippy::too_many_arguments, " if trail else "") + "unused_assignments)]")
    out.append(f"pub fn {name}(x: f32, y: f32, z: f32, substate: i32, state: i32, {'mut fade: f32, ' if trail else ''}rng: &Rng, sheet_size: [f32; 2]) -> Option<BodyFrame> {{")
    # Les deux tirages du tremblement, que le jeu fait à chaque dessin.
    out.append("    let jitter_x = f32::from(rng.next_u15() % 10);")
    out.append("    let jitter_y = f32::from(rng.next_u15() % 10);")
    out.append("    let [sheet_w, sheet_h] = sheet_size;")
    declared = {"jitter_x", "jitter_y", "sheet_w", "sheet_h", "x", "y", "z", "substate"} | ({"fade"} if trail else set())
    assigned = {w for _, b in arms for s in b for w in re.findall(r"\b(\w+) = ", expr(s))}
    fixed = {"left", "top", "right", "bottom", "u0", "v0", "u1", "v1", "sheet"} | ({"fade"} if fade else set())
    for v in sorted(assigned | fixed):
        if v in declared:
            continue
        if v == "sheet":
            out.append("    let mut sheet: u8 = 0;")
        elif v in ints:
            out.append(f"    let mut {v}: i32 = 0;")
        else:
            out.append(f"    let mut {v}: f32 = 0.0;")
    out.append("    match state {")
    for labels, b in arms:
        pat = " | ".join(str(int(l, 0)) for l in labels)
        out.append(f"        {pat} => {{")
        for s in b:
            e = expr(s)
            e = re.sub(r"^(\}\s*)?(else\s+)?if\s*\((.*)\)\s*\{$", lambda m: f"{m.group(1) or ''}{m.group(2) or ''}if {m.group(3)} {{", e)
            e = re.sub(r"^sheet = (\w+);$", lambda m: f"sheet = {int(m.group(1), 0)};", e)
            out.append(f"            {e}")
        out.append("        }")
    out.append("        _ => return None,")
    out.append("    }")
    color = ", ".join(repr(round(struct.unpack("<f", bytes.fromhex(a[2:].zfill(8))[::-1])[0], 7)) if a.startswith("0x") else expr(a) for a in (a.strip() for a in tint.split(",")))
    out.append(f"    Some(BodyFrame {{ sheet, quad: [left, top, right, bottom], uv: [u0, v0, u1, v1], color: [{color}] }})")
    out.append("}")
    print("\n".join(out))


if __name__ == "__main__":
    main()
