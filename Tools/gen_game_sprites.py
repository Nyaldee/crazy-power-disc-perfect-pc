"""Transcrit en Rust les fonctions de dessin d'un sprite du match.

Le décor, le tableau de score et le premier plan de chaque stage, l'arbitre
(dont la feuille dépend de la pose) et les effets typés sont dessinés par des
fonctions de la forme ``FUN_0083d3f0(x, …)`` : quelques calculs (le quad à
l'écran, le rectangle source divisé par la taille de la feuille, souvent
choisi par un ``if`` ou un ``switch`` sur un compteur), les états de rendu du
mélange, la pose des quatre sommets, parfois une rotation autour de l'origine
du quad avant sa translation, puis la couleur et la feuille ; quelques-unes
tirent au hasard (``game_rand``), sur le générateur que le dessin reçoit. Ce script lit le
pseudo-C de Ghidra (avec ses commentaires « donnée ») et écrit la fonction
Rust équivalente, instruction par instruction ; elle rend un
``GameSprite``. Elle ne garde que les paramètres que la fonction lit, sous
leur numéro d'origine (``param_3``…).

Usage : python -I Tools/gen_game_sprites.py <fichier.c> src/game_sprites.rs @Tools/game_sprites.txt
puis ``rustfmt`` : le module entier, son en-tête puis une fonction Rust
``sprite_<adresse>`` par adresse. Les adresses se donnent une à une, ou par
un manifeste ``@fichier`` (une ou plusieurs par ligne, ``#`` pour un
commentaire) : ``Tools/game_sprites.txt`` tient celles du module.
"""

import re
import struct
import sys


def read_function(lines, addr):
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


def integers(lines):
    """Les valeurs entières des données, d'après les mêmes commentaires."""
    table = {}
    for l in lines:
        m = re.match(r"^//\s+donn\S* ([0-9a-f]{8}) : (-?\d+) \(0x[0-9a-f]{8}\)", l)
        if m:
            table[m.group(1)] = int(m.group(2))
    return table


def statements(body):
    """Recolle les instructions coupées par Ghidra."""
    out, cur = [], ""
    for raw in body:
        s = raw.strip()
        if not s or s.startswith("/*") or s.startswith("//"):
            continue
        cur = f"{cur} {s}".strip()
        # Ghidra met parfois le point-virgule seul à la ligne.
        cur = cur.replace(") ;", ");")
        if cur.endswith((";", "{", "}")) or re.match(r"^(case .*|default):$", cur):
            out.append(cur)
            cur = ""
    return out


def literal(v):
    """Le plus court littéral décimal qui redonne ce flottant 32 bits."""
    bits = struct.pack("<f", v)
    for digits in range(1, 10):
        r = f"{v:.{digits}g}"
        if struct.pack("<f", float(r)) == bits:
            break
    return repr(float(r))


def bits_literal(h):
    return literal(struct.unpack("<f", struct.pack("<I", int(h, 16)))[0])


HEADER = r'''//! Les sprites dessinés par une fonction du jeu chacun : dans le match, le
//! décor, le tableau de score et le premier plan des stages
//! ([`crate::stage_view`]), l'arbitre, les effets ([`crate::effects_view`]), la
//! file d'affichage et les objets ; hors match, la sélection des combattants,
//! l'intro et l'écran VS ([`crate::screens`]). Chaque fonction est
//! transcrite instruction par instruction par `Tools/gen_game_sprites.py`
//! (à relancer plutôt qu'à retoucher à la main) ; elle demande la taille de
//! sa feuille, reçoit les arguments du jeu qu'elle lit, et rend le sprite à
//! poser.
//!
//! Régénérer : `python -I Tools/gen_game_sprites.py <fichier.c> src/game_sprites.rs @Tools/game_sprites.txt`,
//! puis `rustfmt`. Le pseudo-C vient de `Tools\ghidra.bat … DecompileAt.java`
//! sur les adresses du manifeste `Tools/game_sprites.txt` ; une fonction de
//! plus s'y ajoute en fin de liste.

use crate::render::Blend;

/// Un sprite : les quatre coins à l'écran (haut-gauche,
/// haut-droit, bas-gauche, bas-droit, comme les sommets du jeu), leurs
/// coordonnées de texture (rapportées à la taille de la feuille), la
/// couleur et le mélange, et l'emplacement de la feuille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameSprite {
    pub slot: u8,
    pub corners: [[f32; 2]; 4],
    pub uv: [[f32; 2]; 4],
    pub color: [f32; 4],
    pub blend: Blend,
}

/// Le fichier de chaque emplacement de feuille utilisé par ces sprites. Ceux
/// qui dépendent de la partie n'y sont pas : la bannière d'un coup spécial
/// (`0x0f`, `0x23`) est la feuille de la sorte du joueur
/// ([`crate::body::Body::sheet`]), et la feuille du stage (`0x46`) dépend du
/// stage ([`crate::stage_view`]).
pub fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0x29 => "DISK_01.ghp",
        0x32 => "JUDGE_GIRL_00.ghp",
        0x33 => "JUDGE_GIRL_01.ghp",
        0x34 => "JUDGE_GIRL_02.ghp",
        0x3c => "SYSTEM_00.ghp",
        0x3d => "SYSTEM_01.ghp",
        0x3e => "kyaraselect.ghp",
        0x3f => "SYSTEM_02.ghp",
        0x40 => "kyaraselect1.ghp",
        0x50 => "Kankyaku_00.ghp",
        0x5a => "EFFECT_00.ghp",
        0x5b => "EFFECT_01.ghp",
        0x5c => "EFFECT_02.ghp",
        0x5d => "EFFECT_03.ghp",
        0x5e => "EFFECT_04.ghp",
        0x5f => "EFFECT_05.ghp",
        _ => return None,
    })
}

/// Le mélange que donnent les états de rendu `SRCBLEND` et `DESTBLEND` du
/// jeu, quand une fonction les pose sous condition.
fn blend_of(src: i32, dst: i32) -> Option<Blend> {
    Some(match (src, dst) {
        (5, 6) => Blend::Normal,
        (1, 4) => Blend::Darken,
        (5, 2) => Blend::Add,
        (3, 2) => Blend::Glow,
        (6, 4) => Blend::Inverse,
        (3, 5) => Blend::Veil,
        (2, 5) => Blend::Haze,
        (5, 1) => Blend::Replace,
        _ => return None,
    })
}

/// Tourne les coins d'un quad de `angle` (radians) autour de l'origine,
/// puis les décale de `to`. Le jeu range le sommet dans la ligne de
/// translation d'une matrice identité et la multiplie par une rotation
/// (`D3DXMatrixRotationZ`) : le sommet devient `(x·cos − y·sin,
/// x·sin + y·cos)`.
fn rotate(corners: [[f32; 2]; 4], angle: f32, to: [f32; 2]) -> [[f32; 2]; 4] {
    let (sin, cos) = angle.sin_cos();
    corners.map(|[x, y]| [x * cos - y * sin + to[0], x * sin + y * cos + to[1]])
}'''


# Les marques, dans le corps transcrit, de l'endroit où le jeu pose ses
# sommets, ses coordonnées de texture, et une couleur posée sous condition.
VERTICES = "<sommets>"
COLOR = "<couleur>"
UV = "<uv>"


def split_args(s):
    """Les arguments d'un appel, séparés aux virgules de premier niveau."""
    out, depth, cur = [], 0, ""
    for c in s:
        if c == "," and depth == 0:
            out.append(re.sub(r"\s+", " ", cur).strip())
            cur = ""
            continue
        depth += (c == "(") - (c == ")")
        cur += c
    out.append(re.sub(r"\s+", " ", cur).strip())
    return out


BLENDS = {(5, 6): "Blend::Normal", (1, 4): "Blend::Darken", (5, 2): "Blend::Add", (3, 2): "Blend::Glow", (6, 4): "Blend::Inverse", (3, 5): "Blend::Veil", (2, 5): "Blend::Haze", (5, 1): "Blend::Replace"}


def transcribe(lines, addr):
    fn = read_function(lines, addr)
    data = constants(fn)
    data_ints = integers(fn)
    code = [l for l in fn if not l.startswith("//")]
    text = re.sub(r"\)\s+;", ");", "\n".join(code))
    sig = re.search(r"FUN_" + addr + r"\(void \*this,?(.*?)\)\s*\{", text, re.S)
    params = [p.strip() for p in sig.group(1).replace("\n", " ").split(",") if p.strip()]
    stmts = statements(code[code.index(next(l for l in code if l.strip() == "{")) + 1 :])

    decl = {}
    body = []
    for s in stmts:
        m = re.match(r"^(float|int|uint|undefined4|undefined1|undefined2|ushort|short|void|float10|undefined4 \*|allocator<char>)\s+\*?(\w+)( \[\w+\])?;$", s)
        if m:
            decl[m.group(2)] = m.group(1)
            continue
        body.append(s)
    # L'accolade qui ferme la fonction.
    if body and body[-1] == "}":
        body.pop()

    # Les dimensions de la feuille, la feuille, le mélange, la couleur.
    dims = re.findall(r"\(float\)\*\(uint \*\)\(\(int\)this \+ (0x[0-9a-f]+)\)", text)
    dims = sorted(set(dims), key=lambda h: int(h, 16))
    # Les tailles des feuilles sont rangées à `0x194 + emplacement·0x1c` ; la
    # feuille posée est fixe (`this + 4 + emplacement·4`) ou choisie par une
    # variable (`this + var·4 + 4`), sa taille restant alors celle de la
    # première.
    dims_slot = (int(dims[0], 16) - 0x194) // 0x1c
    flat = re.sub(r"\s+", "", text)
    tex = re.search(r"\+0x104\)\)\(\*\(undefined4\*\)this,0,\*\(undefined4\*\)\(\(int\)this\+(0x[0-9a-f]+|\w+\*4\+4)\)\)", flat).group(1)
    if tex.startswith("0x"):
        slot = f"{(int(tex, 16) - 4) // 4:#x}"
    else:
        slot = f"{tex.split('*')[0]} as u8"
    # Un mélange et une couleur uniques sont rendus tels quels ; posés sous
    # condition, ils deviennent des variables affectées dans l'ordre du code.
    blend_src = re.findall(r"this,0x13,(\w+)\)", text)
    blend_dst = re.findall(r"this,0x14,(\w+)\)", text)
    colors = [split_args(c) for c in re.findall(r"FUN_004043a0\(\w+,([^;]*)\);", text)]
    dynamic = len(blend_src) != 1 or len(blend_dst) != 1 or len(colors) != 1
    if not dynamic:
        blend = BLENDS[(int(blend_src[0], 0), int(blend_dst[0], 0))]
    color = [a for c in colors for a in c]
    verts = re.findall(r"FUN_00404370\(\w+,([^,]+),([^,]+),0\)", text)
    uvs = re.findall(r"FUN_00404340\(\w+,(\w+),(\w+)\)", text)
    rot = re.search(r"thunk_FUN_00897755\(\w+,([^;]*)\);", text)
    # La translation après la rotation, en x puis en y : le sommet tourné
    # (une variable locale, relue de la ligne de translation de la matrice)
    # plus une expression ; elle s'obtient en remettant ce sommet à 0, puisqu'il
    # n'y est qu'ajouté.
    shift = []
    for row in ("", " \\+ 1"):
        vertex = re.search(r"(local_\w+) = (?:\(float\))?local_\w+\[\w+ \* 7" + row + r"\];", text)
        m = re.search(r"\[\w+ \* 7" + row + r"\] = ([^;]+);", text)
        if vertex and m:
            rhs = re.sub(r"\s+", " ", m.group(1).strip())
            moved = re.sub(rf"\b{vertex.group(1)}\b", "0.0", rhs)
            shift.append(re.sub(r"(^|\()0\.0 \+ ", r"\1", moved))

    written = sorted(set(re.findall(r"^_?DAT_([0-9a-f]{8}) =", "\n".join(body), re.M)))
    floats = {v for v, t in decl.items() if t in ("float", "undefined4")}
    ints = {v for v, t in decl.items() if t in ("int", "uint", "ushort")}
    ptypes = {}
    for p in params:
        t, name = p.rsplit(" ", 1)
        ptypes[name] = "f32" if t == "float" else "i32"
    # Un paramètre « undefined4 » qui sert de couleur, ou que le code compare
    # à un flottant, est un flottant.
    for c in color:
        c = c.strip()
        if c in ptypes:
            ptypes[c] = "f32"
    for p in params:
        t, name = p.rsplit(" ", 1)
        if t == "undefined4" and re.search(rf"\b{name} [=!<>]=? (_?DAT_|-?\d+\.\d)", text):
            ptypes[name] = "f32"

    def float_casts(s):
        # `(float)(…)`, parenthèses imbriquées comprises.
        while True:
            i = s.find("(float)(")
            if i < 0:
                return s
            j, depth = i + len("(float)"), 0
            for k in range(j, len(s)):
                depth += (s[k] == "(") - (s[k] == ")")
                if depth == 0:
                    break
            s = s[:i] + f"(({s[j + 1:k]}) as f32)" + s[k + 1:]

    def commas(s):
        # L'opérateur virgule du C dans une condition : `(a = x, b = y, test)`
        # devient un bloc qui fait les affectations puis rend le test.
        return re.sub(r"\((\w+ = [^,()]+), (\w+ = [^,()]+), ([^()]+)\)", r"{ \1; \2; \3 }", s)

    def expr(s):
        s = commas(s)
        # « a > b » tel que Ghidra l'écrit sur des flottants.
        s = re.sub(r"(\w+) < (\w+) == \(\1 == \2\)", r"\2 < \1", s)
        s = re.sub(r"\(float\)\s*-\s*(\w+)", r"(-(\1 as f32))", s)
        s = re.sub(r"\(float\)\(int\)\(CONCAT44\(\(int\)\w+ >> 0xf,\s*CONCAT22\(\w+,\s*(\w+)\)\s*\) % (\w+)\s*\)", r"((\1 % \2) as f32)", s)
        s = re.sub(r"\(int\)\(CONCAT44\(\(int\)\w+ >> 0xf,\s*CONCAT22\(\w+,\s*(\w+)\)\s*\) % (\w+)\s*\)", r"(\1 % \2)", s)
        s = re.sub(r"_?DAT_([0-9a-f]{8})", lambda m: f"dat_{m.group(1)}" if m.group(1) in written else m.group(0), s)
        s = re.sub(r"\(float\)\*\(uint \*\)\(\(int\)this \+ (0x[0-9a-f]+)\)", lambda m: ("sheet_w", "sheet_h")[dims.index(m.group(1))], s)
        s = re.sub(r"_?DAT_([0-9a-f]{8})", lambda m: literal(data[m.group(1)]), s)
        # La division signée par une puissance de 2, telle que le compilateur l'écrit.
        s = re.sub(r"\(int\)\((\w+) \+ \(\1 >> 0x1f & (\d+)U\)\) >> (\d+)", lambda m: f"{m.group(1)} / {1 << int(m.group(3))}", s)
        s = re.sub(r"ftol\(SUB108\(\(float10\)(\w+) \* \(float10\)([\d.]+),0\)\)", r"(\1 as f64 * \2) as i32", s)
        s = re.sub(r"ftol\(SUB108\(\(float10\)(\w+),0\)\)", r"\1 as i32", s)
        s = re.sub(r"\(int\)(\w+)", r"\1", s)
        s = re.sub(r"\b([uif])Var(\d+)\b", r"\1var\2", s)
        s = s.replace("'\\0'", "0")
        s = s.replace("game_rand()", "i32::from(rng.next_u15())")
        # `(float)(int)(…)` : le calcul est déjà entier.
        s = s.replace("(float)(int)(", "(float)(")
        s = float_casts(s)
        s = re.sub(r"\(float\)(\w+)", r"(\1 as f32)", s)
        s = re.sub(r"(?<![\w.])(-?\d+\.\d+)(?![\w.])", lambda m: m.group(1), s)
        return s

    # Le corps utile : les calculs, en sautant les états de rendu, l'écriture
    # des sommets dans le tampon et la boucle de rotation (rendue à part), et
    # la marque de l'endroit où le jeu pose ses sommets.
    skip = re.compile(r"^\((\*\*)?\(code|^std::|^thunk_|^FUN_0046a|^return;|^paVar|^puVar|^\*local|^local_\w+\[|^this_00|^pvVar|^uVar\d+ = (puVar|FUN_004043e0)|^iVar\d+ = (?!.*extraout_var)|^local_\w+ = \(float\)local_\w+\[|^local_\w+ = local_\w+\[")
    # Le reste signé d'une division par 2, 4 ou 8, tel que le compilateur l'écrit
    # (sur un tirage, `CONCAT22` recolle au tirage la moitié haute, nulle, du
    # registre).
    i = 0
    while i + 3 < len(body):
        m = re.match(r"^(\w+) = (?:CONCAT22\(\w+,)?(\w+)\)? & 0x8000000([137]);$", body[i])
        if m and body[i + 1] == f"if ((int){m.group(1)} < 0) {{" and body[i + 2] == f"{m.group(1)} = ({m.group(1)} - 1 | {0xffffffff - int(m.group(3)):#x}) + 1;" and body[i + 3] == "}":
            body[i : i + 4] = [f"{m.group(1)} = {m.group(2)} % {int(m.group(3)) + 1};"]
        i += 1
    kept = []
    loop = 0
    for s in body:
        if dynamic:
            m = re.search(r"this,0x1([34]),(\w+)\);$", s)
            if m:
                kept.append(f"blend_{'src' if m.group(1) == '3' else 'dst'} = {int(m.group(2), 0)};")
                continue
            m = re.match(r"^\w+ = FUN_004043a0\(\w+,(.*)\);$", s)
            if m:
                kept.append(COLOR + "|".join(split_args(m.group(1))))
                continue
        if loop:
            loop += s.count("{") - s.count("}")
            continue
        if s.startswith("for ("):
            loop = s.count("{") - s.count("}")
            continue
        if "FUN_00404370" in s:
            if VERTICES not in kept:
                kept.append(VERTICES)
            continue
        m = re.search(r"FUN_00404340\(\w+,(\w+),(\w+)\)", s)
        if m:
            kept.append(f"{UV}{m.group(1)}|{m.group(2)}")
            continue
        if not skip.match(s):
            kept.append(s)
    used = "\n".join([s for s in kept if s != VERTICES] + color + shift + [rot.group(1) if rot else ""] + [a for v in verts + uvs for a in v])

    def color_expr(args):
        return ", ".join(bits_literal(c) if re.match(r"0x[0-9a-f]{8}$", c) else "0.0" if c == "0" else expr(c) for c in args)

    # Seuls les paramètres lus sont gardés, sous leur numéro d'origine.
    reassigned = {n for n in ptypes if re.search(rf"^{n} = ", "\n".join(kept), re.M)}
    sig_params = ", ".join(f"{'mut ' if n in reassigned else ''}{n}: {ptypes[n]}" for n in ptypes if re.search(rf"\b{n}\b", used))
    # Le générateur des tirages, s'il en faut.
    if "game_rand()" in used:
        sig_params = ", ".join(p for p in ("rng: &Rng", sig_params) if p)

    out = []
    out.append(f"/// Transcrit de `FUN_{addr}` par `Tools/gen_game_sprites.py`.")
    out.append("#[allow(clippy::excessive_precision, clippy::collapsible_else_if, clippy::assign_op_pattern, clippy::needless_late_init, clippy::manual_range_contains, clippy::too_many_arguments, clippy::if_same_then_else, clippy::blocks_in_conditions, unused_assignments, unused_mut, unused_parens, unused_variables)]")
    out.append(f"pub fn sprite_{addr}(size: impl Fn(u8) -> [f32; 2]{', ' if sig_params else ''}{sig_params}) -> Option<GameSprite> {{")
    out.append(f"    let [sheet_w, sheet_h] = size({dims_slot:#x});")
    used_locals = sorted({w for s in kept if s != VERTICES for w in re.findall(r"\b(?:local|uVar|iVar|fVar)\w+\b", s)} | {w for v in verts + uvs for w in v if w.startswith("local_")})
    for v in used_locals:
        if v in ints:
            out.append(f"    let mut {re.sub(r'([ui])Var', r'\1var', v)}: i32 = 0;")
        elif v in floats:
            out.append(f"    let mut {re.sub(r'fVar', 'fvar', v)}: f32 = 0.0;")
    for g in written:
        compared = rf"_?DAT_{g} [<>=!]=? -?(0x[0-9a-f]+|\d+)(?![.\w])|(0x[0-9a-f]+|\d+) [<>=!]=? _?DAT_{g}\b|_?DAT_{g} \* 0x[0-9a-f]+\b"
        if re.search(compared, text):
            out.append(f"    let mut dat_{g}: i32 = {data_ints[g]};")
        else:
            out.append(f"    let mut dat_{g}: f32 = {literal(data[g])};")
    out.append("    let mut uv = [[0.0_f32; 2]; 4];")
    if dynamic:
        out.append("    let mut blend_src = 0;")
        out.append("    let mut blend_dst = 0;")
        out.append("    let mut color = [0.0_f32; 4];")
    depth = 0
    pending_uv = []
    for s in kept:
        if s.startswith(UV):
            # Les quatre coordonnées de texture, posées ensemble.
            pending_uv.append(s[len(UV):].split("|"))
            if len(pending_uv) == 4:
                out.append(("        " if depth else "    ") + f"uv = [{', '.join(f'[{a}, {b}]' for a, b in pending_uv)}];")
                pending_uv = []
            continue
        if s.startswith(COLOR):
            out.append(("        " if depth else "    ") + f"color = [{color_expr(s[len(COLOR):].split('|'))}];")
            continue
        if s == VERTICES:
            corners = ", ".join(f"[{a}, {b}]" for a, b in verts)
            out.append(f"    let corners = [{expr(corners)}];")
            continue
        m = re.match(r"^(\w+) = (0x[0-9a-f]{6,8});$", s)
        if m and m.group(1) in floats:
            out.append(f"    {m.group(1)} = {bits_literal(m.group(2))};")
            continue
        m = re.match(r"^(\w+) = 0;$", s)
        if m and m.group(1) in floats:
            out.append(f"    {m.group(1)} = 0.0;")
            continue
        e = expr(s)
        e = re.sub(r"^(\}\s*)?(else\s+)?if\s*\((.*)\)\s*\{$", lambda m: f"{m.group(1) or ''}{m.group(2) or ''}if {m.group(3)} {{", e)
        m = re.match(r"^switch\((\w+)\) \{$", e)
        if m:
            out.append(f"    match {m.group(1)} {{")
            depth = 1
            has_default = False
            continue
        # Des étiquettes qui se suivent (le cas du dessus tombe dans celui du
        # dessous) forment un seul bras.
        m = re.match(r"^case (\w+):$", e)
        if m:
            label = str(int(m.group(1), 0))
            if out[-1].endswith(" => {") and out[-1].strip() != "_ => {":
                out[-1] = out[-1][: -len(" => {")] + f" | {label} => {{"
            else:
                out.append(f"        {label} => {{")
            continue
        if depth and e == "default:":
            if out[-1].endswith(" => {"):
                out[-1] = "        _ => {"
            else:
                out.append("        _ => {")
            has_default = True
            continue
        if e == "break;":
            out.append("        }")
            continue
        if depth == 1 and e == "}":
            # Fin du switch : le dernier cas n'a pas de break.
            out.append("        }")
            if not has_default:
                out.append("        _ => return None,")
            out.append("    }")
            depth = 0
            continue
        if depth:
            # Les blocs ouverts dans un cas.
            depth += e.count("{") - e.count("}")
        out.append(("        " if depth else "    ") + e)
    # Deux fonctions décalent le quad sans le tourner.
    if rot or shift:
        assert len(shift) == 2, (addr, shift)
        angle = expr(rot.group(1)) if rot else "0.0"
        # Un angle littéral entier est un flottant pour le jeu.
        if re.fullmatch(r"-?\d+", angle):
            angle += ".0"
        out.append(f"    let corners = rotate(corners, {angle}, [{expr(shift[0])}, {expr(shift[1])}]);")
    if dynamic:
        out.append(f"    Some(GameSprite {{ slot: {slot}, corners, uv, color, blend: blend_of(blend_src, blend_dst)? }})")
    else:
        out.append(f"    Some(GameSprite {{ slot: {slot}, corners, uv, color: [{color_expr(color)}], blend: {blend} }})")
    out.append("}")
    # Les variables de Ghidra (`uVar6`…), au nom Rust partout où elles paraissent.
    rust = re.sub(r"\b([uif])Var(\d+)\b", r"\1var\2", "\n".join(out))
    # Une instruction laissée de côté se voit : ce qu'elle calculait est lu sans
    # avoir été écrit.
    for name in re.findall(r"let mut (\w+)", rust):
        assert re.search(rf"(?<!mut )\b{name} = ", rust) or len(re.findall(rf"\b{name}\b", rust)) == 1, (addr, name)
    return rust


def addresses(args):
    """Les adresses données, ``@fichier`` remplacé par celles qu'il liste."""
    out = []
    for a in args:
        if a.startswith("@"):
            for line in open(a[1:], encoding="utf-8"):
                out.extend(line.split("#")[0].split())
        else:
            out.append(a)
    return out


def main():
    path = sys.argv[1]
    lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
    # Tout est transcrit avant d'écrire : un échec laisse le fichier intact.
    functions = [transcribe(lines, a) for a in addresses(sys.argv[3:])]
    header = HEADER
    if any("rng: &Rng" in f for f in functions):
        header = header.replace("use crate::render::Blend;", "use crate::render::Blend;\nuse crate::rng::Rng;")
    module = header + "\n\n" + "\n\n".join(functions) + "\n"
    with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as out:
        out.write(module)


if __name__ == "__main__":
    main()
