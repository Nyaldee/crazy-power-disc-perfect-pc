"""Lire et comparer, état par état, les machines à états décompilées.

Un cerveau de combattant, une physique ou le cerveau du disque est un grand
`switch` sur l'état ; ce script le découpe en cas, dans un export de
`DecompileAt.java` (qui écrit sous chaque donnée citée un commentaire
« donnée <adresse> : <entier> (<hexa>), flottant <valeur> »).

Usage (python -I Tools/cases.py <commande> ...) :

  Lire
  show <f.c> <état>...          le bloc brut des états, données remplacées
                                par leur valeur
  dat <f.c> <adresse>...        la valeur des données citées
  clamps <phys.c>...            pour chaque état d'une physique, ses maintiens
                                dans le camp (une colonne par fichier, `*`
                                quand elles diffèrent)
  inputs <resolve.c>            le squelette d'une lecture des entrées : modes,
                                blocs de commande lus, états et vitesses posés

  Comparer deux exemplaires
  compare [--shape] <a.c> <b.c> pour chaque état, sa taille dans chaque
                                fichier et leur ressemblance (1.00 = même code ;
                                --shape : nombres ignorés, la forme seule)
  diff <a.c>[:<état>] <b.c>[:<état>] [<état>]
                                diff d'un état entre deux exemplaires (joueur 0
                                et 1, deux sortes), ou de deux états d'un même
                                fichier (`f.c:0x6f f.c:0x72`) ; sans état, tous
                                ceux qui diffèrent
  whole <a.c> <b.c>             diff de deux fonctions entières
  calls <a.c> <b.c>             les fonctions appelées à la même place : la
                                correspondance des adresses d'un exemplaire à
                                l'autre
  mirror <j0.c> <j1.c>          les états où le joueur 1 n'est pas le miroir
                                exact du joueur 0 (camps échangés), avec l'écart
  sides <a0.c> <b0.c> <a1.c> <b1.c> [<état>]
                                l'écart de a à b (deux sortes) est-il le même
                                au joueur 0 et au joueur 1 ?

  Comparer les sortes (un fichier par sorte, le premier sert de référence)
  across <f.c>...               la ressemblance de forme de chaque état avec la
                                référence (`==` : même forme)
  vary [--state <état>] <f.c>...
                                dans les états de même forme, les constantes
                                qui varient d'une sorte à l'autre (leur valeur
                                pour chaque sorte, avec --state)

Option de diff et compare : --same <texte b>=<texte a> (répétable) remplace
dans b un texte attendu différent (une marge de camp : --same 25.0f=30.0f).

Option de toutes les commandes : --retype réécrit les accès d'un export resté
sans types (Ghidra ne finit pas les plus grosses fonctions avec leur `this`
typé : les cerveaux ordinateurs) comme dans un export typé, d'après les champs
de `DeclareStructs.java`, pour le comparer aux autres.

La normalisation efface ce qui change d'un exemplaire à l'autre sans changer
le sens : adresses de fonctions, variables locales et temporaires de Ghidra,
et les retours à la ligne que Ghidra place à sa façon. Les données sans
commentaire (non citées dans l'export) se lisent dans l'exe par
`Tools/readfloat.py`.
"""
import collections
import difflib
import re
import struct
import sys

CASE = r"case (?:\(\w+ \*\))?(0x[0-9a-f]+|\d+):"
RETYPE = False
DATA = re.compile(r"//\s+donnée ([0-9a-f]{8}) : (-?\d+) \(0x[0-9a-f]+\), flottant (\S+)")
CALL = re.compile(r"\b(FUN_[0-9a-f]{8}|[a-z_][a-z0-9_]*)\(")
NOT_CALLS = {"if", "while", "for", "switch", "return", "SUB108", "CONCAT44", "CONCAT22", "ftol", "game_rand"}
NUMBER = re.compile(r"_?DAT_[0-9a-f]{8}|-?\b0x[0-9a-f]+\b|-?\b\d+(?:\.\d+)?f?\b")


# --- Lecture -----------------------------------------------------------------


def read(path):
    return open(path, encoding="utf-8", errors="replace").read().splitlines()


def data_values(lines):
    """Les valeurs flottantes des données citées, par nom `DAT_xxxxxxxx`."""
    vals = {}
    for line in lines:
        m = DATA.match(line.strip())
        if m:
            vals["DAT_" + m.group(1)] = m.group(3) + "f"
    return vals


def with_data(line, data):
    return re.sub(r"_?(DAT_[0-9a-f]{8})", lambda m: data.get(m.group(1), m.group(0)), line)


def declared_fields():
    """Les champs que `DeclareStructs.java` déclare, par structure (`match`,
    `player`, `disc`, `flying`) : décalage → (nom, nombre d'éléments, taille
    d'un élément)."""
    path = __file__.replace("cases.py", "DeclareStructs.java")
    owners = {"player": "player", "mainDisc": "disc", "flyingDisc": "flying"}
    fields = {name: {} for name in ("match", "player", "disc", "flying")}
    current = None
    for line in open(path, encoding="utf-8"):
        m = re.match(r"\s+private Structure (\w+)\(", line)
        if m:
            current = owners.get(m.group(1))
        m = re.match(r'\s+field\((\w+), (0x[0-9a-f]+), (.+?), "(\w+)"', line)
        if not m:
            continue
        owner = "match" if m.group(1) == "match" else current
        if owner is None:
            continue
        array = re.match(r"new ArrayDataType\(\w+, (\d+), (\d+|0x[0-9a-f]+)\)", m.group(3))
        count, size = (int(array.group(1)), int(array.group(2), 0)) if array else (1, 0)
        fields[owner][int(m.group(2), 0)] = (m.group(4), count, size)
    return fields


PLAYER_BASE, PLAYER_SIZE, PLAYERS_END = 0x8, 0x15E8, 0x2BD8
DISC_BASE, DISC_END = 0x2C10, 0x2C70
FLYING_BASE, FLYING_SIZE, FLYING_END = 0x2CC8, 0x30, 0x2D88
RAW_PLAYER = re.compile(
    r"\*\((\w+(?: \w+)?) \*\)\(\(int\)this \+ "
    r"(?:param_(\d) \* 0x15e8 \+ (0x[0-9a-f]+|\d+)|(0x[0-9a-f]+|\d+) \+ param_(\d) \* 0x15e8)\)"
)
# Le saut du `switch` laisse dans les exports sans types des affectations
# sans effet sur le jeu.
SWITCH_TEMP = re.compile(r"^V = (?:this|\(void \*\).*);$")
RAW_INDEXED = re.compile(r"\*\((\w+(?: \w+)?) \*\)\(\(int\)this \+ (\w+ \* 0x[0-9a-f]+) \+ (0x[0-9a-f]+)\)")
# Un mot de quatre octets est écrit `float`, `int` ou `undefined4` selon ce
# que Ghidra a pu déduire dans chaque export.
WORD_CAST = re.compile(r"\*\((?:float|int|uint|undefined4) \*\)")
RAW_MATCH = re.compile(r"\*\((\w+(?: \w+)?) \*\)\(\(int\)this \+ (0x[0-9a-f]+)\)")
FLOAT_BITS = re.compile(r"\b0x([3-4b-c][0-9a-f]{7})\b")
_FIELDS = None


def typed(owner, prefix, offset, cast):
    """L'accès typé que Ghidra écrit pour `offset` dans `owner`."""
    global _FIELDS
    if _FIELDS is None:
        _FIELDS = declared_fields()
    for start, (name, count, size) in _FIELDS[owner].items():
        if start == offset:
            return f"{prefix}{name}" + ("[0]" if count > 1 else "")
        if count > 1 and start < offset < start + count * size and (offset - start) % size == 0:
            return f"{prefix}{name}[{(offset - start) // size}]"
    byte = cast in ("undefined1", "char", "byte", "bool")
    return f"{prefix}field_0x{offset:x}" if byte else f"*({cast} *)&{prefix}field_0x{offset:x}"


def retype(line):
    """Réécrit les accès bruts d'un export resté sans types (`*(float *)((int)
    this + param_1 * 0x15e8 + 0x18)`) comme Ghidra les écrit quand le `this`
    est typé (`this->players[param_1].vx`)."""

    def player(m):
        j = m.group(2) or m.group(5)
        offset = int(m.group(3) or m.group(4), 0) - PLAYER_BASE
        return typed("player", f"this->players[param_{j}].", offset, m.group(1))

    def match(m):
        offset = int(m.group(2), 0)
        if PLAYER_BASE <= offset < PLAYERS_END:
            j, rest = divmod(offset - PLAYER_BASE, PLAYER_SIZE)
            return typed("player", f"this->players[{j}].", rest, m.group(1))
        if DISC_BASE <= offset < DISC_END:
            return typed("disc", "(this->disc).", offset - DISC_BASE, m.group(1))
        if FLYING_BASE <= offset < FLYING_END:
            i, rest = divmod(offset - FLYING_BASE, FLYING_SIZE)
            return typed("flying", f"this->flying[{i}].", rest, m.group(1))
        return typed("match", "this->", offset, m.group(1))

    def indexed(m):
        cast, index, offset = m.groups()
        if cast in ("undefined1", "char", "byte", "bool"):
            return f"(&this->field_{offset})[{index}]"
        return f"*({cast} *)(&this->field_{offset} + {index})"

    line = RAW_PLAYER.sub(player, line)
    line = RAW_INDEXED.sub(indexed, line)
    line = RAW_MATCH.sub(match, line)
    return line


def float_literals(line):
    """Les flottants écrits par leurs bits (`0x3f800000`) écrits comme Ghidra
    les écrit ailleurs (`1.0`), quand la valeur est ronde."""

    def literal(m):
        value = struct.unpack("<f", struct.pack("<I", int(m.group(1), 16)))[0]
        text = repr(float(f"{value:.6g}"))
        return text if float(text) == value or abs(float(text) - value) < 1e-6 * abs(value) else m.group(0)

    return FLOAT_BITS.sub(literal, line)


def normalize(line):
    if RETYPE:
        line = WORD_CAST.sub("*(W *)", retype(line))
        line = re.sub(r"= 0\.0;$", "= 0;", line)
    line = float_literals(line)
    line = re.sub(r"FUN_[0-9a-f]{8}|\bresolve_move\b|\bjet_\w+", "F", line)
    line = line.replace("Match::", "")
    line = re.sub(r"local_[0-9a-f]+", "L", line)
    line = re.sub(
        r"(?:[iuf]Var\d+|extraout_var(?:_\d+)?|pv\w*Var\d+|puVar\d+|bVar\d+|cVar\d+|sVar\d+)(?:_x[0-9a-f]+)?", "V", line
    )
    return line.strip()


def joined(lines):
    """Les instructions recollées : Ghidra coupe les longues à sa façon, après
    une virgule (sans espace) ou après un opérateur (suivi d'un espace)."""
    out = []
    for text in lines:
        if out and not out[-1].endswith((";", "{", "}", ":")):
            glued = out[-1].endswith(("(", ",")) or text.startswith((")", ",", ";"))
            out[-1] += ("" if glued else " ") + text
        else:
            out.append(text)
    if RETYPE:
        out = [line.replace("V = this, ", "") for line in out if not SWITCH_TEMP.match(line)]
    return out


def cases(path, raw=False):
    """Les blocs du premier `switch` de la fonction (celui de l'état), par état.
    Des labels qui se suivent sans code partagent le même bloc (le même
    objet liste). `raw` garde les lignes telles quelles."""
    lines = read(path)
    data = data_values(lines)
    start = next(i for i, line in enumerate(lines) if re.match(r"^ {2,4}switch\(", line))
    indent = lines[start][: len(lines[start]) - len(lines[start].lstrip())]
    case = re.compile("^" + indent + CASE)
    out, block, keys = {}, [], []

    def close():
        shared = block if raw else joined(block)
        for k in keys:
            out[k] = shared

    for line in lines[start + 1 :]:
        m = case.match(line)
        if m:
            if block:
                close()
                keys, block = [], []
            keys.append(int(m.group(1), 0))
            continue
        if line.startswith((indent + "default:", indent + "}")):
            close()
            keys, block = [], []
            if line.startswith(indent + "}"):
                break
            continue
        if keys:
            text = line.rstrip() if raw else normalize(with_data(line, data))
            if text:
                block.append(text)
    close()
    return out


def distinct(table, keys):
    """Les états de `keys` dont le bloc n'a pas déjà été vu sous un autre label."""
    seen = set()
    for k in sorted(keys):
        if id(table[k]) not in seen:
            seen.add(id(table[k]))
            yield k


def shape(block):
    return [NUMBER.sub("N", line) for line in block]


def ascii(line):
    return line.encode("ascii", "replace").decode()


def changes(a, b):
    return [line for line in difflib.unified_diff(a, b, lineterm="", n=0) if line[:1] in "+-" and line[:3] not in ("+++", "---")]


def take_option(args, name, has_value=True):
    """Retire `name` (et sa valeur) des arguments ; rend les valeurs trouvées."""
    values, rest = [], []
    it = iter(args)
    for a in it:
        if a == name:
            values.append(next(it) if has_value else True)
        else:
            rest.append(a)
    return values, rest


def aligned(block, same):
    for pair in same:
        b_text, a_text = pair.split("=", 1)
        block = [line.replace(b_text, a_text) for line in block]
    return block


# --- Lire ----------------------------------------------------------------------


def show(path, *states):
    raw = cases(path, raw=True)
    data = data_values(read(path))
    for s in states:
        k = int(s, 0)
        print(f"=== 0x{k:02x}")
        for line in raw.get(k, ["(absent)"]):
            print(ascii(with_data(line, data)))


def dat(path, *addresses):
    data = data_values(read(path))
    for a in addresses:
        a = a.lower().removeprefix("_").removeprefix("dat_")
        print(a, data.get("DAT_" + a, "? (non citée : Tools/readfloat.py)"))


# Les bords du camp : celui du joueur 0 va du bord gauche du court au filet
# (`+0x15f48`), celui du joueur 1 du filet (`+0x15f4c`) au bord droit. La
# boîte de portée du joueur est à `+0x3c..+0x48` (gauche, haut, droite, bas).
LEFT = r"(?:this->court_left|\*\(float \*\)&this->field_0x15f4c)"
RIGHT = r"(?:\*\(float \*\)&this->field_0x15f48|this->court_right)"
REACH = r"\(float\)\*\(int \*\)&this->players\[param_1\]\.field_"
SIDE = {"0x3c": "L", "0x40": "T", "0x44": "R", "0x48": "B"}
BOX_RULES = [
    (rf"{REACH}(0x3c) < {LEFT}", "b<"),
    (rf"{RIGHT} < {REACH}(0x44)", "b<"),
    (rf"{REACH}(0x40) < this->court_top", "b<"),
    (rf"this->court_bottom < {REACH}(0x48)", "b<"),
    (rf"{RIGHT} <= {REACH}(0x44)", "b<="),
    (rf"this->court_bottom <= {REACH}(0x48)", "b<="),
    (rf"{REACH}(0x3c) <= ", "b<="),
    (rf"{REACH}(0x40) <= ", "b<="),
]
POSITION_RULES = [
    (rf"this->players\[param_1\]\.x - [\d.]+f? < {LEFT}", "Lp<"),
    (rf"{RIGHT} < this->players\[param_1\]\.x \+ [\d.]+f?", "Rp<"),
    (r"this->players\[param_1\]\.y - [\d.]+f? < this->court_top", "Tp<"),
    (r"this->court_bottom < this->players\[param_1\]\.y \+ [\d.]+f?", "Bp<"),
]
# Un bord inclus s'écrit parfois en deux temps : la boîte dans une variable,
# puis la comparaison `a < b != (a == b)`.
REACH_IN_VAR = re.compile(rf"V = {REACH}(0x3c|0x40|0x44|0x48);")


def clamp_summary(block):
    """La suite des maintiens d'un état : `L`/`R`/`T`/`B`, `b` par la boîte
    de portée ou `p` par la position, `<` bord exclu, `<=` inclus."""
    out, pending = [], None
    for line in block:
        m = REACH_IN_VAR.search(line)
        if m:
            pending = SIDE[m.group(1)]
            continue
        if pending and re.search(r"V < .* != \(V == ", line):
            out.append(pending + "b<=")
            pending = None
            continue
        for pattern, tag in BOX_RULES:
            m = re.search(pattern, line)
            if m:
                out.append(SIDE[m.group(1)] + tag)
                break
        else:
            out += [tag for pattern, tag in POSITION_RULES if re.search(pattern, line)][:1]
    return " ".join(out)


def clamps(*paths):
    files = [cases(p) for p in paths]
    seen = set()
    for k in sorted(set().union(*files)):
        first = next(f[k] for f in files if k in f)
        if id(first) in seen:
            continue
        seen.add(id(first))
        cols = [clamp_summary(f[k]) if k in f else "-" for f in files]
        mark = "*" if len(set(cols)) > 1 else " "
        print(f"0x{k:02x} {mark} " + "  |  ".join(f"{c:28}" for c in cols))


# Les blocs de commande du joueur (`+0xa4`… chez le joueur 0, `+0xac`… lus
# par leur compte ou leur séquence), par leur rôle.
COMMAND_BLOCKS = {
    "0xa4": "B", "0xac": "B", "0x19c": "A", "0x1a4": "A", "0x294": "CURVE_UP", "0x29c": "CURVE_UP",
    "0x38c": "CURVE_DOWN", "0x394": "CURVE_DOWN", "0x484": "C", "0x48c": "C", "0x57c": "SPECIAL_1",
    "0x584": "SPECIAL_1", "0x674": "SPECIAL_2", "0x67c": "SPECIAL_2", "0x76c": "FWD", "0x774": "FWD",
}
SKELETON = re.compile(
    r"param_1 *[<=!>]|\.state =|anim_phase|speed =|facing_scale =|\(float10\)\d|return|"
    r"[iu]Var\d+ = \*\(int \*\)&this->players\[param_2\]\.field_0x[0-9a-f]+;|body_box\[|knock_x =|vx = [0-9-]|"
    r"super_code|pV\w*\[\d\]|\*pc\w+ |input|disc_trail"
)


def inputs(path):
    lines = read(path)
    data = data_values(lines)
    for n, line in enumerate(lines, 1):
        s = with_data(line, data)
        indent = " " * (len(line) - len(line.lstrip()))
        m = re.search(r"= \*\(int \*\)&this->players\[param_2\]\.field_(0x[0-9a-f]+);", s)
        if m and m.group(1) in COMMAND_BLOCKS:
            print(f"{n:5} {indent}<{COMMAND_BLOCKS[m.group(1)]}>")
        elif SKELETON.search(s) and "field_0x1404" not in s:
            print(ascii(f"{n:5} {s.rstrip()}"))


# --- Comparer deux exemplaires ---------------------------------------------------


def compare(*args):
    same, args = take_option(args, "--same")
    by_shape, (a_path, b_path) = take_option(args, "--shape", has_value=False)
    a, b = cases(a_path), cases(b_path)
    view = shape if by_shape else (lambda block: block)
    identical = 0
    for k in sorted(set(a) | set(b)):
        la, lb = a.get(k), b.get(k)
        if la is None or lb is None:
            print(f"0x{k:02x}  {len(la or []):5} {len(lb or []):5}  seul dans {'a' if lb is None else 'b'}")
            continue
        r = difflib.SequenceMatcher(None, view(la), view(aligned(lb, same)), autojunk=False).ratio()
        identical += r == 1.0
        print(f"0x{k:02x}  {len(la):5} {len(lb):5}  {r:.2f}")
    print("identiques :", identical)


def split_target(target):
    m = re.search(r"^(.*):(0x[0-9a-f]+|\d+)$", target)
    return (m.group(1), int(m.group(2), 0)) if m else (target, None)


def diff(*args):
    same, rest = take_option(args, "--same")
    (a_path, a_state), (b_path, b_state) = split_target(rest[0]), split_target(rest[1])
    if len(rest) > 2:
        a_state = b_state = int(rest[2], 0)
    a, b = cases(a_path), cases(b_path)
    if a_state is not None:
        pairs = [(a_state, b_state if b_state is not None else a_state)]
    else:
        pairs = [(k, k) for k in distinct(a, set(a) & set(b))]
    for ka, kb in pairs:
        la, lb = a.get(ka, []), aligned(b.get(kb, []), same)
        if a_state is None and la == lb:
            continue
        print(f"=== 0x{ka:02x}" + (f" / 0x{kb:02x}" if kb != ka else ""))
        for line in difflib.unified_diff(la, lb, lineterm="", n=1):
            if not line.startswith(("+++", "---")):
                print(ascii(line))


def whole(a_path, b_path):
    def body(path):
        lines = read(path)
        data = data_values(lines)
        return joined([n for n in (normalize(with_data(l, data)) for l in lines if not l.lstrip().startswith("//")) if n])

    for line in difflib.unified_diff(body(a_path), body(b_path), lineterm="", n=1):
        print(ascii(line))


def calls(a_path, b_path):
    def called(block):
        return [c for line in block for c in CALL.findall(line) if c not in NOT_CALLS]

    a, b = cases(a_path, raw=True), cases(b_path, raw=True)
    pairs = collections.Counter()
    for k in set(a) & set(b):
        ca, cb = called(a[k]), called(b[k])
        if len(ca) == len(cb):
            pairs.update((x, y) for x, y in zip(ca, cb) if x != y)
    for (x, y), n in pairs.most_common():
        print(f"{x:24} -> {y:24} {n}")


# Le camp du joueur 1 est celui du joueur 0 décalé : son bord gauche est le
# filet droit, son bord droit le bord droit du court. Ses effets passent par
# son propre émetteur (normalisé en `F`).
MIRROR = {
    "this->court_left": "*(float *)&this->field_0x15f4c",
    "*(float *)&this->field_0x15f48": "this->court_right",
    "fx_emit(": "F(",
}
MIRROR_PATTERN = re.compile("|".join(re.escape(a) for a in MIRROR))


def mirror(j0_path, j1_path):
    a, b = cases(j0_path), cases(j1_path)
    for k in distinct(a, set(a) & set(b)):
        mirrored = [MIRROR_PATTERN.sub(lambda m: MIRROR[m.group(0)], line) for line in a[k]]
        if mirrored != b[k]:
            print(f"=== 0x{k:02x}")
            for line in changes(mirrored, b[k]):
                print(" ", ascii(line))


def sides(a0_path, b0_path, a1_path, b1_path, state=None):
    a0, b0, a1, b1 = (cases(p) for p in (a0_path, b0_path, a1_path, b1_path))
    only = int(state, 0) if state else None
    for k in distinct(a0, set(a0) & set(b0) & set(a1) & set(b1)):
        if only is not None and k != only:
            continue
        c0, c1 = changes(a0[k], b0[k]), changes(a1[k], b1[k])
        if c0 == c1:
            print(f"0x{k:02x}  =")
            continue
        s0, s1 = set(c0), set(c1)
        print(f"0x{k:02x}  joueur 0 seul : {len(s0 - s1)}, joueur 1 seul : {len(s1 - s0)}")
        if only is not None:
            for line in sorted(s0 - s1):
                print("  J0", ascii(line))
            for line in sorted(s1 - s0):
                print("  J1", ascii(line))


# --- Comparer les sortes ----------------------------------------------------------


def across(*paths):
    files = [cases(p) for p in paths]
    ref = files[0]
    print("état  " + " ".join(f"{i:>5}" for i in range(1, len(files) + 1)))
    for k in distinct(ref, ref):
        base = shape(ref[k])
        row = []
        for f in files:
            if k not in f:
                row.append("    -")
                continue
            other = shape(f[k])
            r = difflib.SequenceMatcher(None, base, other, autojunk=False).ratio()
            row.append("   ==" if other == base else f"{r:5.2f}")
        print(f"0x{k:02x}  " + " ".join(row))


def vary(*args):
    state, paths = take_option(args, "--state")
    only = int(state[0], 0) if state else None
    files = [cases(p) for p in paths]
    ref = files[0]
    total = 0
    for k in distinct(ref, ref):
        if only is not None and k != only:
            continue
        same = [i for i, f in enumerate(files) if k in f and shape(f[k]) == shape(ref[k])]
        tokens = {i: [t for line in files[i][k] for t in NUMBER.findall(line)] for i in same}
        varying = [n for n in range(len(tokens[0])) if len({tokens[i][n] for i in same}) > 1]
        total += len(varying)
        names = " ".join(str(i + 1) for i in same)
        print(f"0x{k:02x}  fichiers {names:18}  {len(varying)} constantes qui varient")
        if only is not None:
            for n in varying:
                print("   ", " | ".join(f"{i + 1}:{tokens[i][n]}" for i in same))
    print("total", total)


COMMANDS = {
    "show": show, "dat": dat, "clamps": clamps, "inputs": inputs,
    "compare": compare, "diff": diff, "whole": whole, "calls": calls, "mirror": mirror, "sides": sides,
    "across": across, "vary": vary,
}

if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in COMMANDS:
        sys.exit(__doc__)
    flags, args = take_option(sys.argv[2:], "--retype", has_value=False)
    RETYPE = bool(flags)
    COMMANDS[sys.argv[1]](*args)
