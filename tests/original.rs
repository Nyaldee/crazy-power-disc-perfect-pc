//! Le portage face au jeu original, image par image.
//!
//! `Tools/oracle/oracle.exe` fait tourner la logique de match et le dessin du
//! vrai exe ; ce test joue les mêmes parties des deux côtés (mêmes sortes, même
//! stage, même graine, mêmes entrées), compare l'objet de match champ par champ,
//! puis la liste des sprites visibles : feuille, mélange, teinte, coins,
//! coordonnées de texture et ordre. Le portage y garde les erreurs du jeu
//! (`Flaws::ALL`), qu'il corrige partout ailleurs. Une partie s'arrête à sa première différence
//! de logique ; le rapport les regroupe.
//!
//! Sans l'oracle (`Tools/oracle/build.bat`), l'exe du jeu
//! (`Tools/work/CPDP.exe`) ou l'image CD à la racine, il ne fait rien. `CPDP_ORACLE_RUNS` règle le
//! nombre de parties par couple de sortes, `CPDP_ORACLE_FROM` le rang de la
//! première (d'autres graines), `CPDP_ORACLE_KINDS` les sortes du joueur 0
//! (par exemple `1,2`).

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crazy_power_disc_perfect_pc::data::{self, Assets};
use crazy_power_disc_perfect_pc::engine::flaws::Flaws;
use crazy_power_disc_perfect_pc::engine::player::Player;
use crazy_power_disc_perfect_pc::engine::{Match, fighter, flow, frame, stage};
use crazy_power_disc_perfect_pc::gfx::Gfx;
use crazy_power_disc_perfect_pc::input::Buttons;
use crazy_power_disc_perfect_pc::matchview::{self, View};
use crazy_power_disc_perfect_pc::render::{Blend, Quad, Renderer};
use crazy_power_disc_perfect_pc::rng::Rng;

const MATCH: usize = 0x21a90;
const DATA_FROM: usize = 0x008fe9e0;
const DATA_TO: usize = 0x008feb20;
/// La place courante dans l'anneau des commandes, par sorte et par joueur.
const CURSORS: [[usize; 2]; 9] = [
    [0x008fea14, 0x008fea1c],
    [0x008fe9f8, 0x008fea00],
    [0x008fea30, 0x008fea38],
    [0x008fea4c, 0x008fea54],
    [0x008fea68, 0x008fea70],
    [0x008fea84, 0x008fea8c],
    [0x008feaa0, 0x008feaa8],
    [0x008feabc, 0x008feac4],
    [0x008feadc, 0x008feae8],
];
/// L'horloge de l'ordinateur, une par sorte.
const AI_CLOCKS: [usize; 9] = [0x008fea28, 0x008fea0c, 0x008fea44, 0x008fea60, 0x008fea7c, 0x008fea98, 0x008feab4, 0x008fead0, 0x008feaf8];
const OBSTACLE: usize = 0x34;
const OBSTACLES: usize = 64;
const ANSWER: usize = MATCH + (DATA_TO - DATA_FROM) + 8 + OBSTACLES * OBSTACLE;
const PLAYER: usize = 0x15e8;
/// La première réserve d'effets à places larges.
const WIDE_POOLS: u32 = 0x65bc;
/// Les images d'une partie.
const FRAMES: usize = 1500;

/// L'exe original, piloté par ses tuyaux.
struct Oracle {
    child: Child,
    to: ChildStdin,
    from: ChildStdout,
    memory: Vec<u8>,
    /// Le jeu a planté : ses tuyaux sont fermés.
    crashed: bool,
}

impl Oracle {
    fn start() -> Option<Oracle> {
        let work = Path::new(env!("CARGO_MANIFEST_DIR")).join("Tools/work");
        let (oracle, exe) = (work.join("oracle.exe"), work.join("CPDP.exe"));
        if !oracle.exists() || !exe.exists() {
            return None;
        }
        let mut child = Command::new(oracle).arg(exe).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
        let (to, from) = (child.stdin.take()?, child.stdout.take()?);
        Some(Oracle { child, to, from, memory: vec![0; ANSWER], crashed: false })
    }

    fn send(&mut self, command: u8, words: &[i32], bytes: &[u8]) {
        let mut message = vec![command];
        message.extend(words.iter().flat_map(|w| w.to_le_bytes()));
        message.extend(bytes);
        let sent = self.to.write_all(&message);
        self.check(sent);
    }

    /// Écrit un mot dans l'objet de match du jeu.
    fn poke(&mut self, at: usize, value: i32) {
        self.send(b'P', &[at as i32, value], &[]);
    }

    fn receive(&mut self) {
        let received = self.to.flush().and_then(|()| self.from.read_exact(&mut self.memory));
        self.check(received);
    }

    /// Un échange manqué arrête la partie.
    fn check(&mut self, exchange: std::io::Result<()>) {
        self.crashed |= exchange.is_err();
        exchange.expect("l'oracle s'est arrêté");
    }

    /// Lit `count` mots de la réponse à une commande de dessin.
    fn words(&mut self, count: usize) -> Vec<i32> {
        let mut bytes = vec![0; count * 4];
        let received = self.to.flush().and_then(|()| self.from.read_exact(&mut bytes));
        self.check(received);
        bytes.as_chunks().0.iter().map(|w| i32::from_le_bytes(*w)).collect()
    }

    /// Fait charger au jeu les feuilles du match ; le fichier de chaque
    /// emplacement.
    fn load_sheets(&mut self, art: &mut Art) -> HashMap<i32, String> {
        self.send(b'L', &[], &[]);
        let count = self.words(1)[0] as usize;
        let mut sheets = HashMap::new();
        for _ in 0..count {
            let slot = self.words(1)[0];
            let bytes: Vec<u8> = self.words(8).iter().flat_map(|w| w.to_le_bytes()).take_while(|&b| b != 0).collect();
            let path = String::from_utf8(bytes).unwrap();
            let name = path.rsplit(['/', '\\']).next().unwrap().to_string();
            let sprite = art.gfx.sprite(&mut art.record, &mut art.assets, &name).unwrap_or_else(|e| panic!("{name} : {e}"));
            self.send(b'Z', &[slot, sprite.w as i32, sprite.h as i32], &[]);
            sheets.insert(slot, name);
        }
        sheets
    }

    /// Fait dessiner l'image au jeu ; ses sprites, et la graine qui suit.
    fn draw(&mut self) -> (Vec<Drawn>, i32) {
        self.send(b'D', &[], &[]);
        let count = self.words(1)[0] as usize;
        let mut words = self.words(count * 22 + 1);
        let seed = words.pop().unwrap();
        let quads = words.as_chunks::<22>().0.iter().map(|q| Drawn {
            from: [q[0], q[1]],
            slot: q[2],
            blend: (q[3], q[4]),
            color: q[5] as u32,
            at: std::array::from_fn(|i| std::array::from_fn(|k| f32::from_bits(q[6 + i * 4 + k] as u32))),
        });
        (quads.collect(), seed)
    }

    fn i32(&self, at: usize) -> i32 {
        i32::from_le_bytes(self.memory[at..at + 4].try_into().unwrap())
    }

    fn f32(&self, at: usize) -> f32 {
        f32::from_bits(self.i32(at) as u32)
    }

    /// Une donnée statique du jeu.
    fn data(&self, address: usize) -> i32 {
        self.i32(MATCH + address - DATA_FROM)
    }

    fn seed(&self) -> i32 {
        self.i32(MATCH + DATA_TO - DATA_FROM)
    }

    fn obstacles(&self) -> usize {
        self.i32(MATCH + DATA_TO - DATA_FROM + 4) as usize
    }

    /// Le mot `field` de l'obstacle `i`, à lire par [`Oracle::i32`].
    fn obstacle(i: usize, field: usize) -> usize {
        MATCH + DATA_TO - DATA_FROM + 8 + i * OBSTACLE + field
    }
}

/// Un sprite posé par le jeu : l'emplacement de sa feuille, ses états
/// `SRCBLEND` et `DESTBLEND`, sa teinte (ARGB), ses sommets (x, y, u, v).
struct Drawn {
    /// L'adresse d'où il est posé, et celle d'où sa fonction est appelée.
    from: [i32; 2],
    slot: i32,
    blend: (i32, i32),
    color: u32,
    at: [[f32; 4]; 4],
}

/// Ce qu'il faut au portage pour dessiner sans écran.
struct Art {
    assets: Assets,
    gfx: Gfx,
    record: Renderer,
}

impl Art {
    fn open() -> Option<Art> {
        let disc = data::find_disc(Path::new(env!("CARGO_MANIFEST_DIR")))?;
        Some(Art { assets: Assets::open(&disc).ok()?, gfx: Gfx::new(), record: Renderer::record() })
    }

    /// Dessine le match ; les sprites posés.
    fn draw(&mut self, m: &Match, view: &mut View) -> Vec<Quad> {
        matchview::draw(&mut self.record, &mut self.gfx, &mut self.assets, m, view);
        match &mut self.record {
            Renderer::Record { quads, .. } => std::mem::take(quads),
            Renderer::Screen(_) => unreachable!(),
        }
    }
}

/// Les états `SRCBLEND` et `DESTBLEND` d'un mélange.
fn factors(blend: Blend) -> (i32, i32) {
    match blend {
        Blend::Normal => (5, 6),
        Blend::Darken => (1, 4),
        Blend::Add => (5, 2),
        Blend::Glow => (3, 2),
        Blend::Inverse => (6, 4),
        Blend::Veil => (3, 5),
        Blend::Haze => (2, 5),
        Blend::Replace => (5, 1),
    }
}

/// Un sprite se voit-il ? Ni hors de l'écran, à l'arrondi près, ni
/// transparent.
fn visible(at: [(f32, f32); 4], blend: (i32, i32), alpha: i32) -> bool {
    const ROUNDING: f32 = 0.001;
    let out = |axis: fn((f32, f32)) -> f32, size: f32| at.iter().all(|&p| axis(p) <= ROUNDING) || at.iter().all(|&p| size - ROUNDING <= axis(p));
    let clear = alpha == 0 && matches!(blend, (5, 2 | 6));
    !(clear || out(|p| p.0, 640.0) || out(|p| p.1, 480.0))
}

/// Le premier sprite visible que le portage ne pose pas comme le jeu.
fn compare_drawing(ours: &[Quad], game: &[Drawn], gfx: &Gfx, sheets: &HashMap<i32, String>) -> Option<(String, String)> {
    let bytes = |color: [f32; 4]| color.map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as i32);
    let argb = |c: u32| [c >> 16, c >> 8, c, c >> 24].map(|c| (c & 255) as i32);
    let file = |q: &Quad| gfx.name(q.texture.unwrap()).unwrap().to_string();
    let same = |a: f32, b: f32, gap: f32| (a - b).abs() <= gap || a.is_nan() && b.is_nan();
    let matches = |a: &Quad, b: &Drawn| {
        sheets.get(&b.slot).is_some_and(|name| *name == file(a))
            && factors(a.blend) == b.blend
            && bytes(a.color).iter().zip(argb(b.color)).all(|(a, b)| (a - b).abs() <= 1)
            && (0..4).all(|i| {
                let [x, y, u, v] = b.at[i];
                let gap = 0.05_f32.max(x.abs().max(y.abs()) * 1e-3);
                same(a.corners[i].0, x, gap) && same(a.corners[i].1, y, gap) && same(a.uv[i].0, u, 2e-4) && same(a.uv[i].1, v, 2e-4)
            })
    };
    let ours: Vec<_> = ours.iter().filter(|q| visible(q.corners, factors(q.blend), bytes(q.color)[3])).collect();
    let game: Vec<_> = game.iter().filter(|q| visible(q.at.map(|p| (p[0], p[1])), q.blend, argb(q.color)[3])).collect();
    let first = ours.iter().zip(&game).position(|(a, b)| !matches(a, b)).unwrap_or(ours.len().min(game.len()));
    if first == ours.len() && first == game.len() {
        return None;
    }
    let us = ours.get(first).map_or("rien".into(), |q| {
        format!("{} {:?} {:?} {:?} {:?}", file(q), factors(q.blend), bytes(q.color), q.corners, q.uv)
    });
    let them = game.get(first).map_or("rien".into(), |q| {
        let name = sheets.get(&q.slot).map_or("?", |name| name);
        format!("{name} {:?} {:?} {:?} {:?}", q.blend, argb(q.color), q.at.map(|p| (p[0], p[1])), q.at.map(|p| (p[2], p[3])))
    });
    let from = game.get(first).map_or("en trop".into(), |q| format!("{:08x}, appelé en {:08x}", q.from[0], q.from[1]));
    let detail = format!("sprite {first} ({} au portage, {} au jeu)\n      portage {us}\n      jeu     {them}", ours.len(), game.len());
    Some((format!("dessin en {from}"), detail))
}

impl Drop for Oracle {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Les différences d'une image.
struct Diff<'a> {
    o: &'a Oracle,
    found: Vec<String>,
}

impl Diff<'_> {
    fn note(&mut self, name: &str, ours: impl std::fmt::Debug, game: impl std::fmt::Debug) {
        self.found.push(format!("{name} : portage {ours:?}, jeu {game:?}"));
    }

    fn int(&mut self, name: &str, ours: i32, at: usize) {
        let game = self.o.i32(at);
        if ours != game {
            self.note(name, ours, game);
        }
    }

    fn flag(&mut self, name: &str, ours: bool, at: usize) {
        let game = self.o.memory[at] != 0;
        if ours != game {
            self.note(name, ours, game);
        }
    }

    /// Un flottant, à l'écart du coprocesseur près ; l'original remplace alors
    /// le nôtre, pour que les écarts d'arrondi ne s'ajoutent pas.
    fn float(&mut self, name: &str, ours: &mut f32, at: usize) {
        let game = self.o.f32(at);
        if (*ours - game).abs() <= 1e-3 * game.abs().max(1.0) {
            *ours = game;
        } else if ours.to_bits() != game.to_bits() {
            self.note(name, *ours, game);
        }
    }

    /// Des flottants rangés à la suite.
    fn floats(&mut self, name: &str, ours: &mut [f32], at: usize) {
        for (i, value) in ours.iter_mut().enumerate() {
            self.float(&format!("{name}[{i}]"), value, at + i * 4);
        }
    }
}

/// Compare le match au jeu.
fn compare(m: &mut Match, o: &Oracle) -> Vec<String> {
    let mut d = Diff { o, found: Vec::new() };
    for j in 0..2 {
        let p = &mut m.players[j];
        let at = 8 + j * PLAYER;
        let n = |field: &str| format!("j{j}.{field}");
        d.int(&n("state"), p.state, at + 0x54);
        d.int(&n("substate"), p.substate, at + 0x98);
        for (field, value, offset) in [
            ("x", &mut p.x, 4),
            ("y", &mut p.y, 8),
            ("z", &mut p.z, 0xc),
            ("vx", &mut p.vx, 0x10),
            ("vy", &mut p.vy, 0x14),
            ("speed", &mut p.speed, 0x18),
            ("anim_phase", &mut p.anim_phase, 0x4c),
            ("gauge", &mut p.gauge, 0x50),
            ("knock_x", &mut p.knock_x, 0x58),
            ("knock_y", &mut p.knock_y, 0x5c),
            ("knock_z", &mut p.knock_z, 0x60),
            ("facing_scale", &mut p.facing_scale, 0x9c),
        ] {
            d.float(&n(field), value, at + offset);
        }
        for (field, edges, offset) in [("body_box", p.body_box, 0x1c), ("catch_box", p.catch_box, 0x2c), ("reach_box", p.reach_box, 0x3c)] {
            for (i, edge) in edges.into_iter().enumerate() {
                d.int(&n(&format!("{field}[{i}]")), edge, at + offset + i * 4);
            }
        }
        for (field, value, offset) in [
            ("zone_in_camp", p.zone_in_camp, 0x6a),
            ("field_6b", p.field_6b, 0x6b),
            ("overdrive", p.overdrive, 0x6c),
            ("powered", p.powered, 0x6d),
            ("held_a", p.held[0], 0xa0),
            ("held_b", p.held[1], 0xa1),
            ("held_c", p.held[2], 0xa2),
        ] {
            d.flag(&n(field), value, at + offset);
        }
        d.int(&n("overdrive_timer"), p.overdrive_timer, at + 0x90);
        d.int(&n("power_timer"), p.power_timer, at + 0x94);
        d.int(&n("super_code"), p.super_code, at + 0x15e4);
        for (i, (way, button)) in p.ring_dir.into_iter().zip(p.ring_btn).enumerate() {
            d.int(&n(&format!("ring_dir[{i}]")), way, at + 0x1404 + i * 8);
            d.int(&n(&format!("ring_btn[{i}]")), button, at + 0x1408 + i * 8);
        }
    }

    let k = &mut m.disc;
    for (field, value, offset) in [
        ("x", &mut k.x, 0),
        ("y", &mut k.y, 4),
        ("z", &mut k.z, 8),
        ("field_10", &mut k.field_10, 0x10),
        ("gravity", &mut k.gravity, 0x14),
        ("vx", &mut k.vx, 0x18),
        ("vy", &mut k.vy, 0x1c),
        ("vz", &mut k.vz, 0x20),
        ("spin_angle", &mut k.spin_angle, 0x4c),
        ("spin_rate", &mut k.spin_rate, 0x50),
        ("spin_speed", &mut k.spin_speed, 0x54),
        ("field_58", &mut k.field_58, 0x58),
    ] {
        d.float(&format!("disque.{field}"), value, 0x2c10 + offset);
    }
    d.floats("disque.momentum", &mut k.momentum, 0x2c48);
    d.int("disque.state", k.state, 0x2c44);
    d.int("disque.settle_timer", k.settle_timer, 0x2c54);
    d.int("disque.landing_marker", k.landing_marker, 0x2c58);
    for (i, edge) in k.hitbox.into_iter().enumerate() {
        d.int(&format!("disque.hitbox[{i}]"), edge, 0x2c34 + i * 4);
    }
    for (field, value, offset) in [
        ("disque.field_5c", k.field_5c, 0x2c6c),
        ("disque.no_shadow", k.no_shadow, 0x2c6d),
        ("disque.uncatchable", k.uncatchable, 0x2c6e),
        ("disque.field_5f", k.field_5f, 0x2c6f),
        ("caméra immobile", m.camera_stays, 0x2c70),
        ("field_2c71", m.field_2c71, 0x2c71),
        ("field_2c75", m.field_2c75, 0x2c75),
        ("trail_on[0]", m.trail_on[0], 0x543c),
        ("trail_on[1]", m.trail_on[1], 0x543d),
        ("shake_on", m.shake_on, 0x15f90),
    ] {
        d.flag(field, value, offset);
    }
    for (field, value, offset) in [
        ("ai_move", m.ai_move, 0x2bd8),
        ("flow_phase", m.flow_phase, 0x2bfc),
        ("clock", m.clock, 0x2c00),
        ("flow_timer", m.flow_timer, 0x2c04),
        ("games[0]", m.games[0], 0x2c08),
        ("games[1]", m.games[1], 0x2c0c),
        ("round_phase", m.round_phase, 0x2d90),
        ("round_timer", m.round_timer, 0x2d94),
        ("trail_length[0]", m.trail_length[0], 0x542c),
        ("trail_length[1]", m.trail_length[1], 0x5430),
        ("trail_step[0]", m.trail_step[0], 0x5434),
        ("trail_step[1]", m.trail_step[1], 0x5438),
        ("disc_trail_length", m.disc_trail_length, 0x5e68),
        ("disc_trail_step", m.disc_trail_step, 0x5e6c),
        ("bump_net", m.bump_net, 0x15f64),
        ("bump_top", m.bump_top, 0x15f6c),
        ("bump_bottom", m.bump_bottom, 0x15f74),
        ("goal_right", m.goal_right, 0x15f7c),
        ("goal_left", m.goal_left, 0x15f84),
        ("shake_a", m.shake_a, 0x15f94),
        ("shake_b", m.shake_b, 0x15f98),
        ("stage_frames", m.stage_frames, 0x15f8c),
        ("freeze", m.freeze, 0x21a58),
        ("hitstop[0]", m.hitstop[0], 0x21a5c),
        ("hitstop[1]", m.hitstop[1], 0x21a60),
        ("timer", m.timer, 0x21a64),
        ("score[0]", m.score[0], 0x21a80),
        ("score[1]", m.score[1], 0x21a84),
    ] {
        d.int(field, value, offset);
    }
    for (field, value, offset) in [
        ("ai_angle", &mut m.ai_angle, 0x2bf0),
        ("ai_distance", &mut m.ai_distance, 0x2bf4),
        ("fall_frames", &mut m.fall_frames, 0x2be8),
        ("tilt", &mut m.tilt, 0x21a74),
    ] {
        d.float(field, value, offset);
    }
    d.floats("ai_target", &mut m.ai_target, 0x2bdc);
    d.floats("camera", &mut m.camera, 0x21a68);
    for (i, f) in m.flying.iter_mut().enumerate() {
        let at = 0x2cc8 + i * 0x30;
        d.flag(&format!("volant{i}.active"), f.active, at);
        if !f.active {
            continue;
        }
        d.int(&format!("volant{i}.state"), f.state, at + 0x24);
        d.int(&format!("volant{i}.timer"), f.timer, at + 0x28);
        for (field, value, offset) in [("x", &mut f.x, 4), ("y", &mut f.y, 8), ("z", &mut f.z, 0xc), ("vx", &mut f.vx, 0x10), ("vy", &mut f.vy, 0x14), ("vz", &mut f.vz, 0x18)] {
            d.float(&format!("volant{i}.{field}"), value, at + offset);
        }
    }
    for (i, t) in m.items.iter_mut().enumerate() {
        let at = 0x2d98 + i * 0x34;
        d.flag(&format!("objet{i}.active"), t.active, at);
        if !t.active {
            continue;
        }
        for (field, value, offset) in [("x", &mut t.x, 4), ("y", &mut t.y, 8), ("z", &mut t.z, 0xc), ("vx", &mut t.vx, 0x10), ("vy", &mut t.vy, 0x14), ("vz", &mut t.vz, 0x18)] {
            d.float(&format!("objet.{field}"), value, at + offset);
        }
    }
    for (i, slot) in m.missiles.iter_mut().enumerate() {
        let at = 0x41e8 + i * 0x34;
        d.flag(&format!("missile{i}"), slot.is_some(), at);
        let Some(t) = slot else { continue };
        for (field, value, offset) in [("x", &mut t.x, 4), ("y", &mut t.y, 8), ("z", &mut t.z, 0xc), ("vx", &mut t.vx, 0x10), ("vy", &mut t.vy, 0x14)] {
            d.float(&format!("missile.{field}"), value, at + offset);
        }
    }
    let count = o.obstacles();
    if m.obstacles.len() != count {
        d.note("obstacles", m.obstacles.len(), count);
    } else {
        for (i, b) in m.obstacles.iter_mut().enumerate() {
            d.int("obstacle.variant", b.variant, Oracle::obstacle(i, 4));
            d.int("obstacle.timer", b.timer, Oracle::obstacle(i, 8));
            for (field, value, offset) in [("x", &mut b.x, 0xc), ("y", &mut b.y, 0x10), ("z", &mut b.z, 0x14), ("vx", &mut b.vx, 0x18), ("vy", &mut b.vy, 0x1c), ("vz", &mut b.vz, 0x20)] {
                d.float(&format!("obstacle.{field}"), value, Oracle::obstacle(i, offset));
            }
        }
    }
    for (kind, (ours, addresses)) in (1..).zip(m.cmd_cursor.iter().zip(CURSORS)) {
        for (j, address) in addresses.into_iter().enumerate() {
            let cursor = o.data(address);
            if ours[j] as i32 != cursor {
                d.note(&format!("cmd_cursor de la sorte {kind}, joueur {j}"), ours[j], cursor);
            }
        }
    }
    let clock = o.data(AI_CLOCKS[m.players[1].kind as usize - 1]);
    if m.p1_cpu && m.ai_clock != clock {
        d.note("ai_clock", m.ai_clock, clock);
    }
    let sounds: Vec<i32> = (0..32).filter(|i| o.memory[0x5e70 + i * 8] != 0).map(|i| o.i32(0x5e74 + i * 8)).collect();
    let ours: Vec<i32> = m.sounds.flush().into_iter().map(|id| id as i32).collect();
    if sounds != ours {
        d.note("sons", ours, sounds);
    }
    for (offset, slots) in m.fx.pools() {
        // Les types 0 à 3 ont des places plus étroites, sans angle ni teinte.
        let narrow = offset < WIDE_POOLS;
        let (stride, place, timer) = if narrow { (0x14, 4, 0x10) } else { (0x24, 8, 0x14) };
        for (i, slot) in slots.iter().enumerate() {
            let at = offset as usize + i * stride;
            let used = o.memory[at] != 0;
            let name = format!("réserve {offset:#x}, place {i}");
            let Some(e) = slot.filter(|_| used) else {
                d.flag(&name, slot.is_some(), at);
                continue;
            };
            d.int(&format!("{name}, compteur"), e.timer, at + timer);
            let ours = [e.x, e.y, e.z];
            let game = [0, 4, 8].map(|k| o.f32(at + place + k));
            if ours.iter().zip(game).any(|(a, b)| 0.1 < (a - b).abs()) {
                d.note(&format!("{name}, position"), ours, game);
            }
            if !narrow {
                let ours = [e.angle, e.color[0], e.color[1], e.color[2]];
                let game = [4, 0x18, 0x1c, 0x20].map(|k| o.f32(at + k));
                if ours.iter().zip(game).any(|(a, b)| 0.05 < (a - b).abs()) {
                    d.note(&format!("{name}, angle et teinte"), ours, game);
                }
            }
        }
    }
    drawn_only(&mut d, m);
    particles(&mut d, m);
    overlays(&mut d, m);
    trails(&mut d, m);
    let game = Rng::new(o.seed() as u32);
    if m.rng != game {
        // De combien de tirages l'un devance l'autre.
        let ahead = |from: &Rng, to: &Rng| {
            let rng = from.clone();
            (1..2000).find(|_| {
                rng.next_u15();
                rng == *to
            })
        };
        d.note("rand (tirages d'avance)", ahead(&game, &m.rng), ahead(&m.rng, &game));
    }
    d.found
}

/// Ce que seul le dessin lit : les éclats, les rayons des buts, les bannières et
/// leurs éclairs.
fn drawn_only(d: &mut Diff, m: &Match) {
    let mut slot = |name: String, ours: Option<(i32, Vec<f32>)>, at: usize, timer: usize, fields: &[usize]| {
        let game = (d.o.memory[at] != 0).then(|| (d.o.i32(at + timer), fields.iter().map(|k| d.o.f32(at + k)).collect::<Vec<_>>()));
        let same = match (&ours, &game) {
            (None, None) => true,
            (Some(a), Some(b)) => a.0 == b.0 && a.1.iter().zip(&b.1).all(|(a, b)| (a - b).abs() <= 0.1 || a.is_nan() && b.is_nan()),
            _ => false,
        };
        if !same {
            d.note(&name, ours, game);
        }
    };
    for (i, s) in m.fx.shard_slots().iter().enumerate() {
        let ours = s.map(|s| (s.timer, [&[s.angle, s.x, s.y, s.z, s.vx, s.vy, s.vz, s.spin][..], &s.color].concat()));
        slot(format!("éclat {i}"), ours, 0x1fbdc + i * 0x34, 4, &[8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30]);
    }
    for (i, s) in m.goal_rays.iter().enumerate() {
        let ours = s.map(|s| (s.timer, [&[s.angle, s.x, s.y, s.z][..], &s.color].concat()));
        slot(format!("rayon de but {i}"), ours, 0x15094 + i * 0x24, 0x14, &[4, 8, 0xc, 0x10, 0x18, 0x1c, 0x20]);
    }
    for (name, slots, base) in [("bannière", &m.banners, 0x15ea4), ("éclair de bannière", &m.banner_flashes, 0x15eec)] {
        for (j, s) in slots.iter().enumerate() {
            let ours = s.map(|s| (s.timer, vec![s.angle, s.x, s.y]));
            slot(format!("{name} {j}"), ours, base + j * 0x24, 0x14, &[4, 8, 0xc]);
        }
    }
}

/// Les deux bancs de particules (500 places de `0x28`).
fn particles(d: &mut Diff, m: &Match) {
    let first: Vec<_> = m.particles_a.slots().iter().map(|p| p.map(|p| ([p.x, p.y, p.z], [p.angle, p.speed, p.vz], p.color))).collect();
    let second: Vec<_> = m.particles_b.slots().iter().map(|p| p.map(|p| ([p.x, p.y, p.z], [p.angle, p.speed, p.timer as f32], p.color))).collect();
    for (bank, slots, base, place, pace) in [("a", first, 0x15f9c, 4, [0x10, 0x14, 0x18]), ("b", second, 0x1adbc, 0xc, [8, 0x18, 4])] {
        for (i, ours) in slots.into_iter().enumerate() {
            let at = base + i * 0x28;
            let used = d.o.memory[at] != 0;
            let game = used.then(|| {
                let mut pace = pace.map(|k| d.o.f32(at + k));
                if bank == "b" {
                    pace[2] = d.o.i32(at + 4) as f32;
                }
                ([0, 4, 8].map(|k| d.o.f32(at + place + k)), pace, [0x1c, 0x20, 0x24].map(|k| d.o.f32(at + k)))
            });
            let same = match (&ours, &game) {
                (None, None) => true,
                (Some(a), Some(b)) => near(a.0, b.0, 0.5) && near(a.1, b.1, 0.05) && near(a.2, b.2, 0.01),
                _ => false,
            };
            if !same {
                d.note(&format!("particule {bank}{i}"), ours, game);
            }
        }
    }
}

/// La file d'affichage, dont les réserves se suivent depuis `+0x15634`.
fn overlays(d: &mut Diff, m: &Match) {
    let mut at = 0x15634;
    for kind in (0x65..=0x7a).filter(|&kind| kind != 0x79) {
        for (i, slot) in m.queue.slots(kind).iter().enumerate() {
            let ours = slot.map(|s| (s.timer, [s.x, s.y, s.z], s.angle, s.params));
            let game = (d.o.memory[at] != 0).then(|| {
                let three = |k: usize| [0, 4, 8].map(|n| d.o.f32(at + k + n));
                (d.o.i32(at + 0x14), three(8), d.o.f32(at + 4), three(0x18))
            });
            let same = match (&ours, &game) {
                (None, None) => true,
                (Some(a), Some(b)) => a.0 == b.0 && near(a.1, b.1, 0.1) && (a.2 - b.2).abs() < 0.05 && near(a.3, b.3, 0.01),
                _ => false,
            };
            if !same {
                d.note(&format!("affichage {kind:#x}, place {i}"), ours, game);
            }
            at += 0x24;
        }
    }
}

/// Les traînées des joueurs et du disque.
fn trails(d: &mut Diff, m: &Match) {
    for (name, points, base) in [("j0", &m.player_trail[0][..], 0x4c34), ("j1", &m.player_trail[1][..], 0x5030), ("disque", &m.disc_trail[..], 0x5440)] {
        for (i, p) in points.iter().enumerate() {
            let at = base + i * 0x14;
            let game = (d.o.i32(at), [4, 8, 0xc].map(|k| d.o.f32(at + k)), d.o.i32(at + 0x10));
            if p.state != game.0 || !near([p.x, p.y, p.z], game.1, 0.1) || p.settle_timer != game.2 {
                d.note(&format!("traînée {name}, point {i}"), p, game);
            }
        }
    }
}

/// Deux triplets égaux à `gap` près (un disque sans élan peut mener à NaN, des
/// deux côtés).
fn near(a: [f32; 3], b: [f32; 3], gap: f32) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= gap || a.is_nan() && b.is_nan())
}

/// Le doigté d'un joueur : des directions et des boutons tenus au hasard, et
/// les commandes de sa sorte.
struct Hands {
    held: i32,
    left: i32,
    script: Vec<i32>,
}

impl Hands {
    fn next(&mut self, rng: &Rng, p: &Player) -> Buttons {
        if self.left == 0 {
            if let Some(mask) = self.script.pop() {
                (self.held, self.left) = (mask, 2);
            } else if matches!(p.state, 0x33 | 0x36) && rng.below(3) == 0 {
                // A sans direction : le super, s'il est en main et chargé.
                (self.held, self.left) = (0x20, 2);
            } else if rng.below(3) == 0 {
                let block = &p.commands[usize::from(rng.below(p.commands.len() as u16))];
                self.script = block.seq.iter().rev().copied().collect();
                (self.held, self.left) = (0, 1);
            } else {
                let way = [0, 2, 4, 8, 0x10, 0xa, 0x12, 0xc, 0x14][usize::from(rng.below(9))];
                let button = [0, 0, 0x20, 0x40, 0x60][usize::from(rng.below(5))];
                (self.held, self.left) = (way | button, 1 + i32::from(rng.below(16)));
            }
        }
        self.left -= 1;
        let (way, button) = (self.held & 0x1f, self.held & 0x60);
        Buttons {
            up: way & 2 != 0,
            down: way & 4 != 0,
            left: way & 8 != 0,
            right: way & 0x10 != 0,
            a: button == 0x20,
            b: button == 0x40,
            c: button == 0x60,
            start: false,
        }
    }
}

/// Les coups spéciaux de chaque sorte, par situation : à l'état prêt, le disque
/// en main au sol, le disque en main en l'air, en saut sans le disque ; avec
/// leur repli sans jauge (`0x62` au sol, 99 en l'air).
const SPECIALS: [[&[i32]; 4]; 9] = [
    [&[100, 0x8c], &[0x82], &[], &[0x6e, 0x96]],
    [&[100, 0x62], &[0x8c], &[0x78, 0x96], &[0x6e, 99]],
    [&[0x6e, 0x62], &[0x8c], &[0x65, 0x96], &[0x78, 99]],
    [&[0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x62], &[100, 0x8c], &[0x6e], &[0x96, 99]],
    [&[0x62], &[100, 0x65, 0x6e, 0x8c], &[0x78, 0x96], &[99]],
    [&[100, 0x8c, 0x62], &[0x6e, 0xa2], &[0x78, 0x96], &[99]],
    [&[0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x62], &[100, 0x8c], &[0x78, 0x96], &[99]],
    [&[0x6e, 0x62], &[100, 0x8c], &[0x78, 0x96], &[99]],
    [&[0x8c, 0x62], &[0x6e, 0x96, 0xac], &[0x78], &[0x82, 0xa0, 99]],
];

/// Les codes de super que le super au sol, puis en l'air, lance sans remettre
/// le disque au repos.
const THROWN: [&[i32]; 2] = [
    &[
        0x6a, 0x6b, 0x75, 0x76, 0x77, 0x78, 0x7d, 0x7e, 0x81, 0x82, 0x83, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x94, 0x95,
        0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b,
    ],
    &[0x75, 0x76, 0x77, 0x7e, 0x83, 0x87, 0x88, 0x8a, 0x8d, 0x91, 0x95, 0x98, 0x99, 0x9a, 0x9b],
];

/// Lance d'office un coup rare du joueur `j`, à l'identique des deux côtés :
/// un coup spécial de sa sorte, un super, ou un saut.
fn strike(m: &mut Match, o: &mut Oracle, rng: &Rng, j: usize) {
    let pick = |list: &[i32]| list[usize::from(rng.below(list.len() as u16))];
    let at = 8 + j * PLAYER;
    let holds = matches!(m.disc.state, 6 | 0x32);
    let p = &mut m.players[j];
    let situation = match p.state {
        0..9 if !holds => 0,
        0x33 if holds => 1,
        0x36 if holds => 2,
        0xb..=0x13 if !holds => 3,
        _ => return,
    };
    if rng.below([100, 5, 5, 40][situation]) != 0 {
        return;
    }
    let specials = SPECIALS[p.kind as usize - 1][situation];
    let common = specials.is_empty() || rng.below(3) == 0;
    p.state = match situation {
        0 if common => {
            p.speed = p.profile.resolve.jump_lift[1];
            o.poke(at + 0x18, p.speed.to_bits() as i32);
            0xb + i32::from(rng.below(9))
        }
        1 | 2 if common => {
            p.super_code = pick(THROWN[situation - 1]);
            o.poke(at + 0x15e4, p.super_code);
            if situation == 1 { pick(&[0x46, 0x27, 0x28, 0x29, 0x2a, 0x2b]) } else { pick(&[0x47, 0x2d]) }
        }
        3 if common => return,
        _ => pick(specials),
    };
    p.substate = 0;
    o.poke(at + 0x54, p.state);
    o.poke(at + 0x98, 0);
}

/// Provoque ce que le hasard amène rarement, à l'identique des deux côtés : la
/// jauge pleine ou vide, le disque en vol posé sur un joueur, un super en
/// main, une manche près de finir.
fn stir(m: &mut Match, o: &mut Oracle, rng: &Rng) {
    for j in 0..2 {
        let at = 8 + j * PLAYER;
        if rng.below(60) == 0 {
            let gauge = if rng.below(5) == 0 { 0.0 } else { 100.0 };
            m.players[j].anim_phase = gauge;
            o.poke(at + 0x4c, gauge.to_bits() as i32);
        }
        if matches!(m.players[j].state, 0x31 | 0x33 | 0x34 | 0x36) && rng.below(10) == 0 {
            let code = 0x65 + i32::from(rng.below(0x3a));
            (m.players[j].super_code, m.players[j].facing_scale) = (code, 2.0);
            o.poke(at + 0x15e4, code);
            o.poke(at + 0x9c, 2.0_f32.to_bits() as i32);
        }
    }
    if !matches!(m.disc.state, 0 | 4 | 5 | 6 | 0x16..=0x19 | 0x32 | 0x5a) {
        // Un joueur qui saute ou plonge le trouve plus souvent sur sa route.
        let j = usize::from(rng.below(2));
        let p = &m.players[j];
        let odds = match p.state {
            _ if m.disc.state == 0x65 => 5,
            0x15..=0x1c => 4,
            0xb..=0x13 => 12,
            _ => 60,
        };
        if rng.below(odds) == 0 {
            let above = if rng.below(4) == 0 { 90.0 } else { 10.0 };
            (m.disc.x, m.disc.y, m.disc.z) = (p.x, p.y, p.z - above);
            for (k, value) in [m.disc.x, m.disc.y, m.disc.z].into_iter().enumerate() {
                o.poke(0x2c10 + k * 4, value.to_bits() as i32);
            }
        }
    }
    if rng.below(1000) == 0 {
        let j = usize::from(rng.below(2));
        (m.score[j], m.games[j]) = (12, 1);
        o.poke(0x21a80 + j * 4, 12);
        o.poke(0x2c08 + j * 4, 1);
    }
}

/// Une partie ; ses différences, et où elles sont : chaque sprite que le portage
/// ne pose pas comme le jeu, et ce qui l'arrête (la logique ou les tirages).
fn play(o: &mut Oracle, art: &mut Art, kinds: [i32; 2], n: usize, seed: u32, cpu: bool) -> Vec<(String, String)> {
    const LEVELS: [i32; 6] = [6, 8, 10, 12, 15, 18];
    let level = LEVELS[seed as usize % LEVELS.len()];
    o.send(b'N', &[kinds[0], kinds[1], n as i32, seed as i32, level], &[]);
    o.receive();
    let players = [0, 1].map(|j| Player::new(fighter::profile(kinds[j]).unwrap(), j));
    let mut m = Match::new(players, Rng::new(seed));
    m.flaws = Flaws::ALL;
    m.cpu_level = level;
    m.p1_cpu = cpu;
    stage::setup(&mut m, n);
    let place = format!("sortes {} et {}, stage {n}, graine {seed}, {}", kinds[0], kinds[1], if cpu { "ordinateur" } else { "deux joueurs" });
    let mut first = compare(&mut m, o);
    for (j, p) in m.players.iter().enumerate() {
        for (i, block) in p.commands.iter().enumerate() {
            let word = |k: usize| o.i32(8 + j * PLAYER + 0xa4 + i * 0xf8 + k * 4);
            let game: Vec<i32> = (0..word(0) as usize).map(|k| word(2 + k)).collect();
            if block.seq != game || (block.window != word(1) && !game.is_empty()) {
                first.push(format!("j{j}, commande {i} : portage {} {:?}, jeu {} {game:?}", block.window, block.seq, word(1)));
            }
        }
    }
    if !first.is_empty() {
        return vec![(format!("mise en place | {}", first.join(" ; ")), place)];
    }
    let sheets = o.load_sheets(art);
    let mut found: Vec<(String, String)> = Vec::new();
    let mut view = View::new();
    let rng = Rng::new(seed.wrapping_mul(7919));
    let mut hands = [0, 1].map(|_| Hands { held: 0, left: 0, script: Vec::new() });
    for image in 0..FRAMES {
        stir(&mut m, o, &rng);
        for j in 0..2 {
            strike(&mut m, o, &rng, j);
        }
        let input = [0, 1].map(|j| hands[j].next(&rng, &m.players[j]));
        m.input = input;
        let bytes = input.map(|b| [b.up, b.down, b.left, b.right, b.a, b.b, b.c, b.start].map(u8::from));
        o.send(b'S', &[i32::from(cpu)], bytes.as_flattened());
        o.receive();
        let before = (m.players[0].state, m.players[1].state, m.disc.state);
        stage::camera(&mut m);
        stage::score(&mut m);
        frame::match_update(&mut m, cpu);
        flow::match_flow(&mut m);
        let differences = compare(&mut m, o);
        if !differences.is_empty() {
            let (p0, p1, disc) = before;
            let more = differences.len().saturating_sub(8);
            let list = differences.into_iter().take(8).collect::<Vec<_>>().join("\n      ");
            let [now0, now1] = [0, 1].map(|j| format!("{:#x}/{}", m.players[j].state, m.players[j].substate));
            let at = format!("j0 {p0:#x} → {now0}, j1 {p1:#x} → {now1}, disque {disc:#x} → {:#x}", m.disc.state);
            let d = &m.disc;
            let at = format!(
                "{at}, disque ({}, {}, {}) allant à ({}, {}, {}), minuteur {} ; niveau {level}, horloge {}, cible {:?}",
                d.x, d.y, d.z, d.vx, d.vy, d.vz, d.settle_timer, m.ai_clock, m.ai_target
            );
            found.push((format!("{at}\n      {list}{}", if more > 0 { format!("\n      … et {more} autres") } else { String::new() }), format!("{place}, image {image}")));
            break;
        }
        let (game, after) = o.draw();
        frame::drawn(&mut m);
        let ours = art.draw(&m, &mut view);
        let states = || format!("j0 {:#x}/{}, j1 {:#x}/{}, disque {:#x}", m.players[0].state, m.players[0].substate, m.players[1].state, m.players[1].substate, m.disc.state);
        if let Some(what) = compare_drawing(&ours, &game, &art.gfx, &sheets) {
            let (from, detail) = what;
            if !found.iter().any(|(what, _)| *what == from) {
                found.push((from, format!("{place}, image {image}, {}\n      {detail}", states())));
            }
        }
        if m.rng != Rng::new(after as u32) {
            found.push(("tirages du dessin".into(), format!("{place}, image {image}, {}", states())));
            break;
        }
        // Le disque posé pile sur sa cible n'a plus de direction : le jeu lui-même
        // perd sa position ou son élan.
        if m.flow_phase == 100 || m.disc.x.is_nan() || m.disc.momentum[0].is_nan() {
            break;
        }
    }
    found
}

#[test]
fn le_portage_suit_le_jeu_original() {
    if Oracle::start().is_none() || Art::open().is_none() {
        eprintln!("oracle ou disque absent : rien à comparer");
        return;
    }
    let number = |name: &str, default: u32| std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(default);
    let from = number("CPDP_ORACLE_FROM", 0);
    let runs = from..from + number("CPDP_ORACLE_RUNS", 1);
    let kinds: Vec<i32> = match std::env::var("CPDP_ORACLE_KINDS") {
        Ok(list) => list.split(',').map(|k| k.trim().parse().unwrap()).collect(),
        Err(_) => (1..=9).collect(),
    };
    let results: Vec<Vec<(String, String)>> = std::thread::scope(|threads| {
        let hands: Vec<_> = kinds
            .iter()
            .map(|&p0| {
                let runs = runs.clone();
                threads.spawn(move || {
                    let mut o = Oracle::start().unwrap();
                    let mut art = Art::open().unwrap();
                    let mut out = Vec::new();
                    for run in runs {
                        for p1 in 1..=9 {
                            let seed = run * 81 + (p0 * 9 + p1) as u32;
                            let (stage, cpu) = ((seed % 6) as usize, (seed / 2).is_multiple_of(2));
                            let result = catch_unwind(AssertUnwindSafe(|| play(&mut o, &mut art, [p0, p1], stage, seed, cpu))).unwrap_or_else(|_| {
                                let place = format!("sortes {p0} et {p1}, stage {stage}, graine {seed}");
                                let game_crashed = o.crashed;
                                o = Oracle::start().unwrap();
                                if game_crashed {
                                    println!("le jeu lui-même plante : {place}");
                                    Vec::new()
                                } else {
                                    vec![("le portage plante".into(), place)]
                                }
                            });
                            out.push(result);
                        }
                    }
                    out
                })
            })
            .collect();
        hands.into_iter().flat_map(|h| h.join().expect("une partie a planté")).collect()
    });
    let total = results.len();
    let failed = results.iter().filter(|differences| !differences.is_empty()).count();
    let mut groups: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for (what, place) in results.into_iter().flatten() {
        groups.entry(what).or_insert((0, place)).0 += 1;
    }
    for (what, (count, place)) in &groups {
        println!("[{count}] {what}\n   {place}");
    }
    println!("{failed} parties sur {total} s'écartent du jeu");
    assert_eq!(failed, 0);
}
