"""Transcrit un cas du dessin d'un stage en appels Rust.

Le fond (`FUN_00861bf0`) et le premier plan (`FUN_00868cc0`) sont un `switch`
sur le stage ; chaque cas est une suite d'appels aux fonctions de dessin d'un
élément (`FUN_xxxxxxxx(*(void **)((int)this + 0x24), …)`), dont les arguments
sont lus par de petits accesseurs du match (le compteur du stage, le
tremblement des objets du court, les points…). Ce script écrit, pour un cas,
les appels `put(s::sprite_<adresse>(size, …))` que reçoit `src/stage_view.rs`,
avec les seuls paramètres que garde la fonction transcrite dans
`src/game_sprites.rs` (par `gen_game_sprites.py`). Ce qu'il ne reconnaît pas
sort en commentaire `// ??` ou `// MANQUE`, à relire.

Usage : python -I Tools/gen_stage_calls.py <stages.c> src/game_sprites.rs <fonction> <cas> [--list]
  <fonction>  00861bf0 (fond) ou 00868cc0 (premier plan)
  --list      seulement les adresses des fonctions de dessin appelées, à
              transcrire d'abord par gen_game_sprites.py
"""
import re
import struct
import sys

# Les accesseurs du match et ce qu'ils lisent, côté Rust.
GETTERS = {
    "00869680": "t",
    "008695e0": "shake[0]",
    "00869600": "shake[1]",
    "00869620": "shake[2]",
    "00869640": "shake[3]",
    "00869660": "shake[4]",
    "00869580": "m.center_x",
    "008696a0": "p0",
    "008696c0": "p1",
    "00869510": "g0",
    "00869530": "g1",
    "008694f0": "m.clock",
    "00421240": "m.disc.x",
    "00421260": "m.disc.y",
    "00869550": "m.obstacles[{}].variant",
}
# `FUN_008695a0` rend la boîte du filet : gauche, haut, droite, bas.
NET_BOX = "008695a0"
BOX = ["box_left", "box_top", "box_right", "box_bottom"]
DATA = re.compile(r"^//\s+donn\S* ([0-9a-f]{8}) : -?\d+ \(0x([0-9a-f]{8})\)")


def literal(v):
    """Le plus court littéral décimal qui redonne le même `f32`."""
    bits = struct.pack("<f", v)
    for digits in range(1, 10):
        r = f"{v:.{digits}g}"
        if struct.pack("<f", float(r)) == bits:
            break
    return repr(float(r))


def case_body(lines, func, case):
    """Les instructions du cas, chacune recollée sur une ligne."""
    start = next(i for i, line in enumerate(lines) if line.startswith(f"// FUN_{func} @"))
    first = next(j for j in range(start, len(lines)) if lines[j].strip() == f"case {case}:")
    stmts, cur = [], ""
    for line in lines[first + 1 :]:
        s = line.strip()
        if re.match(r"^case \d+:$", s) or s == "return;":
            break
        if not s:
            continue
        cur = f"{cur} {s}".strip()
        if cur.endswith((";", "{", "}")):
            stmts.append(cur)
            cur = ""
    return stmts


def split_args(s):
    args, depth, cur = [], 0, ""
    for c in s:
        depth += (c == "(") - (c == ")")
        if c == "," and depth == 0:
            args.append(cur.strip())
            cur = ""
        else:
            cur += c
    args.append(cur.strip())
    return args


def kept_params(rs, addr):
    """Les numéros des paramètres que garde `sprite_<addr>` dans game_sprites.rs."""
    m = re.search(rf"pub fn sprite_{addr}\((.*?)\) -> Option", rs, re.S)
    return None if not m else [int(n) for n in re.findall(r"param_(\d+)", m.group(1))]


def transcribe(lines, rs, func, case):
    table = {}
    for line in lines:
        m = DATA.match(line)
        if m:
            table[m.group(1)] = struct.unpack("<f", struct.pack("<I", int(m.group(2), 16)))[0]

    env = {}

    def expr(e):
        e = re.sub(r"\(float(10)?\)", "", e.strip())
        e = e.replace("*(float *)((int)this + 0xd8)", "sx")
        e = e.replace("*(float *)((int)this + 0xe0)", "sy")
        e = e.replace("*(undefined4 *)((int)this + 0xdc)", "sz")
        e = re.sub(r"_?DAT_([0-9a-f]{8})", lambda m: literal(table[m.group(1)]) if m.group(1) in table else f"MANQUE_{m.group(1)}", e)
        e = re.sub(r"'\\x0?1'", "true", e)
        e = re.sub(r"'\\0'", "false", e)
        e = re.sub(r"\b0x3f800000\b", "1.0", e)
        e = re.sub(r"\b0x([0-9a-f]+)\b", lambda m: str(int(m.group(1), 16)), e)
        for k, v in sorted(env.items(), key=lambda kv: -len(kv[0])):
            e = re.sub(rf"\b{re.escape(k)}\b", v, e)
        return e

    calls, out = [], []
    for s in case_body(lines, func, case):
        m = re.match(r"^(\w+) = (?:\(\w+\))?FUN_([0-9a-f]{8})\(\*\(void \*\*\)\(\(int\)this \+ 0x20\)(?:,(\w+))?\);$", s)
        if m:
            var, getter, arg = m.groups()
            env[var] = "BOX" if getter == NET_BOX else GETTERS[getter].format(arg or "")
            continue
        m = re.match(r"^(\w+) = (\w+)\[(\d)\];$", s) or re.match(r"^(\w+) = \*(\w+)();$", s)
        if m and env.get(m.group(2)) == "BOX":
            env[m.group(1)] = BOX[int(m.group(3) or 0)]
            continue
        m = re.match(r"^(\w+) = (.*);$", s)
        if m and "FUN_" not in s:
            var, val = m.group(1), expr(m.group(2))
            env[var] = f"({val})" if re.search(r"[-+*/%]", val) else val
            continue
        m = re.match(r"^FUN_([0-9a-f]{8})\(\*\(void \*\*\)\(\(int\)this \+ 0x24\),(.*)\);$", s)
        if m:
            addr, rest = m.groups()
            calls.append(addr)
            args = [expr(a) for a in split_args(rest)]
            kept = kept_params(rs, addr)
            if kept is None:
                out.append(f"// MANQUE sprite_{addr}({', '.join(args)})")
            else:
                out.append(f"put(s::sprite_{addr}(size, {', '.join(args[k - 1] for k in kept)}));")
            continue
        m = re.match(r"^if \((.*)\) \{$", s)
        if m:
            out.append(f"if {expr(m.group(1))} {{")
        elif s == "}":
            out.append("}")
        elif s != "break;":
            out.append(f"// ?? {s}")
    return calls, out


def main():
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    cpath, rspath, func, case = sys.argv[1:5]
    lines = open(cpath, encoding="utf-8").read().splitlines()
    rs = open(rspath, encoding="utf-8").read()
    calls, out = transcribe(lines, rs, func, case)
    print(" ".join(dict.fromkeys(calls)) if "--list" in sys.argv else "\n".join(out))


if __name__ == "__main__":
    main()
