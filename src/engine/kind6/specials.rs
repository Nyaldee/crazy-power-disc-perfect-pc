//! Les coups de la sorte 6 dans le cerveau (états `0x26`, `0x2e`, `0x2f` et
//! `100..0xa2`, hors du moteur commun), d'après `FUN_006acdf0` (joueur 0),
//! `FUN_006c9db0` (joueur 1) et `FUN_006e5ca0` (ordinateur), qui ne diffèrent
//! ici que par le choix des directions.
//!
//! - C à l'état prêt (100) : le rayon, qui renverse l'adversaire s'il est sur
//!   sa ligne et lui fait lâcher le disque.
//! - ↓↑C à l'état prêt (`0x8c`) : le surrégime, quinze secondes où elle
//!   ralentit l'adversaire mais garde la jauge vide ([`after`]).
//! - C en tenue (`0x6e`) : le foret, un disque qui avance en tournoyant
//!   (`0x88`), d'autant plus vite que C est tenu.
//! - →↑←↓→C en tenue (`0xa2`, `0xa0`, `0xa1`) : le super. Elle bondit au fond
//!   de son camp, y tire le disque et, tant qu'il file, des rayons et des
//!   missiles ([`super::missiles`]).
//! - C au rattrapage (`0x78`) : le tir au sol ; le disque tombe et repart en
//!   rasant (`0x87`).
//! - ←→C au rattrapage (`0x96`, `0x97`) : le pilonnage. Elle tire neuf obus
//!   sur une mire que dirige le joueur ([`super::shells`]), puis le disque
//!   tombe dans le camp adverse.
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::strikes::{announce, begin, charging, cry, fall_after, release_trail, stand_after, trail};
use super::missiles::{self, Beam, Missile};
use super::throws::{air_flame, air_plumes, dive_spray};
use super::{dive, shells};
use crate::engine::disc_brain::place_item;
use crate::engine::effects::{Effect, FLOOR_HALOS, HALOS, SCENE};
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::throws::{charged_throw, linger_by, release_spray, snap_lob, spend_charge, wake};
use crate::engine::fighter::{Tilt, fx, moves, side, tilt};
use crate::engine::{Match, collide_box};

/// L'orange des gerbes de tir.
pub(super) const FIRE: [f32; 3] = [1.0, 0.4, 0.0];
/// L'orange plus clair des anneaux et des fumées.
const EMBER: [f32; 3] = [1.0, 0.6, 0.0];
const RED: [f32; 3] = [1.0, 0.0, 0.0];
const WHITE: [f32; 3] = [1.0; 3];

/// Les états de coup de la sorte 6 dans le cerveau ; `None` pour un état
/// commun.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    match m.players[j].state {
        0x15..=0x1c => return Some(dive::diving(m, j)),
        0x26 => snap_lob(m, j),
        0x2e | 0x2f => charged_throw(m, j),
        100 => ray(m, j),
        0x6e => drill_throw(m, j),
        0x78 => ground_shot(m, j),
        0x8c => overdrive(m, j),
        0x96 => bombard(m, j),
        0x97 => last_shell(m, j),
        0xa0 => battery(m, j),
        0xa1 => stand_down(m, j),
        0xa2 => leap(m, j),
        200 | 0xca => return Some(moves::pose_with(m, j, celebrate)),
        _ => return None,
    }
    Some(false)
}

/// Une gerbe du premier banc de particules : `count` étincelles, dont
/// l'angle, la vitesse verticale et la vitesse au sol se tirent dans cet
/// ordre.
#[derive(Clone, Copy)]
pub(super) struct Fan {
    pub count: usize,
    /// L'ouverture, puis l'angle dont elle part.
    pub angle: (i32, f32),
    /// Le tirage de la vitesse verticale, puis sa base ; vers le haut, ou
    /// vers le sol (`sinks`).
    pub lift: (i32, f32),
    pub sinks: bool,
    pub speed: i32,
}

pub(super) fn spray(m: &mut Match, [x, y, z]: [f32; 3], color: [f32; 3], fan: Fan) {
    for _ in 0..fan.count {
        let angle = m.rand_mod(fan.angle.0) as f32 + fan.angle.1;
        let lift = m.rand_mod(fan.lift.0) as f32 + fan.lift.1;
        let speed = m.rand_mod(fan.speed) as f32;
        let vz = if fan.sinks { lift } else { -lift };
        m.fx_emit_a(x, y, z, color, speed, vz, angle);
    }
}

/// L'angle d'un tir droit devant : 0 pour le joueur 0, 180 pour le joueur 1.
fn heading(j: usize) -> f32 {
    if j == 0 { 0.0 } else { 180.0 }
}

/// La position du joueur décalée de `[dx, dy, dz]`, `dx` vers l'adversaire.
fn from(m: &Match, j: usize, [dx, dy, dz]: [f32; 3]) -> [f32; 3] {
    let p = &m.players[j];
    [p.x + dx * side(j), p.y + dy, p.z + dz]
}

/// Un effet du joueur `j` à la position `at`, compteur à zéro.
fn effect(m: &mut Match, j: usize, kind: u8, angle: f32, [x, y, z]: [f32; 3], [r, g, b]: [f32; 3]) {
    fx(m, j, kind, 0, angle, x, y, z, 0.0, r, g, b);
}

/// Une secousse de l'écran, de force `strength`, `frames` images.
fn shake(m: &mut Match, strength: i32, frames: i32) {
    m.shake_b = strength;
    m.shake_on = true;
    m.shake_a = frames;
}

/// L'anneau `0xf` et l'éclat `0x12` d'un tir, sur elle.
pub(super) fn muzzle_flash(m: &mut Match, j: usize) {
    let at = from(m, j, [0.0; 3]);
    let angle = m.rand_mod(20) as f32 + 20.0;
    effect(m, j, 0xf, angle, at, EMBER);
    effect(m, j, 0x12, heading(j), at, EMBER);
}

/// Un éclair, d'une sorte ou de l'autre au hasard (types `0x15` et `0x16`).
fn flash(m: &mut Match, j: usize, angle: f32, at: [f32; 3]) {
    let kind = if m.rand_mod(2) == 0 { 0x15 } else { 0x16 };
    effect(m, j, kind, angle, at, WHITE);
}

/// Un halo au sol, dans les places que nul type n'a
/// ([`FLOOR_HALOS`]).
fn floor_halo(m: &mut Match, x: f32, y: f32, angle: f32, color: [f32; 3]) {
    if let Some(slot) = m.fx.free_slot(HALOS, FLOOR_HALOS) {
        let halo = Effect { tag: 0, angle, x, y, z: 0.0, timer: 0, color };
        m.fx.place(HALOS, slot, halo);
    }
}

// ---------------------------------------------------------------------------
// Ce qui la suit quel que soit son état.
// ---------------------------------------------------------------------------

/// Les éclats de ses poses de victoire (états 200 et `0xca`).
fn celebrate(m: &mut Match, j: usize) {
    let (state, substate) = (m.players[j].state, m.players[j].substate);
    let above = from(m, j, [36.0, -90.0, 0.0]);
    if state == 200 && substate == 10 {
        effect(m, j, 0x15, 12.0, above, RED);
        let [x, y, z] = from(m, j, [-50.0, -100.0, 0.0]);
        let angle = if j == 0 { 10.0 } else { 170.0 };
        for i in 0..30 {
            m.fx_emit_b(x, y, z, [1.0, 0.4, 0.2], 15.0 - i as f32, angle);
        }
    }
    if state == 0xca && substate == 0x3d {
        m.sounds.push(0xce);
        shake(m, 0x14, 0xe);
        let at = from(m, j, [0.0; 3]);
        for i in 0..3 {
            let i = i as f32;
            effect(m, j, 0x15, 20.0 * i + 40.0, above, RED);
            effect(m, j, 0xf, 30.0 * i + 20.0, at, EMBER);
        }
    }
}

/// Le crochet [`crate::engine::fighter::Moves::after`] de la sorte 6 : une
/// étincelle à ses pieds, une image sur vingt au hasard, puis son surrégime.
/// Tant qu'il dure, l'adversaire saute une image chaque fois que son propre
/// sous-état à elle est pair, et sa jauge reste vide.
pub fn after(m: &mut Match, j: usize) {
    if m.rand_mod(0x14) == 0 {
        let (x, y) = (m.players[j].x, m.players[j].y);
        effect(m, j, 0x15, 11.0, [x, y, 0.0], [0.8, 1.0, 0.9]);
    }
    if !m.players[j].overdrive {
        return;
    }
    let opponent = 1 - j;
    m.light_trail(opponent, 10, 1);
    let p = &mut m.players[j];
    p.anim_phase = 0.0;
    p.overdrive_timer -= 1;
    let (substate, ends) = (p.substate, p.overdrive_timer == 1);
    if substate % 2 == 0 {
        m.hitstop[opponent] += 1;
    }
    if substate % 5 == 0 {
        for (x, y) in seals(m, j) {
            floor_halo(m, x, y, 27.0, WHITE);
        }
    }
    let speed = m.rand_mod(0x28) as f32;
    let green = m.rand_mod(10) as f32 * 0.1;
    let y = m.rand_mod(0x1e0) as f32;
    let x = if j == 0 { 0.0 } else { 640.0 };
    m.fx_emit_b(x, y, 0.0, [1.0, green, 0.0], speed, heading(j));
    if ends {
        end_overdrive(m, j);
    }
}

/// Où sont les sceaux de son camp.
fn seals(m: &mut Match, j: usize) -> Vec<(f32, f32)> {
    m.fx.each_mut(0x34, j).map(|e| (e.x, e.y)).collect()
}

/// La fin du surrégime : ses sceaux éclatent.
fn end_overdrive(m: &mut Match, j: usize) {
    m.players[j].overdrive = false;
    shake(m, 0x14, 10);
    for (x, y) in seals(m, j) {
        floor_halo(m, x, y, 61.0, WHITE);
        floor_halo(m, x, y, 40.0, RED);
    }
    let (x, y) = (m.players[j].x, m.players[j].y);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(0x28) as f32;
        let green = m.rand_mod(10) as f32 * 0.1;
        m.fx_emit_b(x, y, 0.0, [1.0, green, 0.0], speed, angle);
    }
    for kind in SEALS {
        m.fx.clear(kind, j);
    }
}

/// Les cinq effets superposés du sceau.
const SEALS: [u8; 5] = [0x34, 0x35, 0x36, 0x37, 0x38];

// ---------------------------------------------------------------------------
// Les coups de l'état prêt.
// ---------------------------------------------------------------------------

/// État `0x8c`, le surrégime (↓↑C à l'état prêt) : la partie se fige
/// 40 images ; à la seizième, un sceau couvre son camp et l'adversaire reste
/// cloué vingt images.
fn overdrive(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let substate = m.players[j].substate;
    if substate == 1 {
        announce(m, j, 0xdc);
    }
    if substate == 0x10 {
        start_overdrive(m, j);
    }
    if substate == 0x1a {
        // Pas en miroir pour le joueur 1.
        let (x, y) = (m.players[j].x, m.players[j].y - 100.0);
        for (angle, dx) in [(0.0, 20.0), (1.0, -20.0)] {
            effect(m, j, 0x33, angle, [x + dx, y, 0.0], [1.0, 1.0, 0.2]);
        }
    }
    m.players[j].substate += 1;
    stand_after(m, j, 0x57);
    get_hit(m, j);
}

/// Les images de surrégime.
const OVERDRIVE: i32 = 899;

fn start_overdrive(m: &mut Match, j: usize) {
    m.sounds.push(0xce);
    m.sounds.push(0xd0);
    m.hitstop[1 - j] += 0x14;
    m.timer += 0x28;
    shake(m, 0x1e, 10);
    let p = &mut m.players[j];
    p.overdrive = true;
    p.overdrive_timer = OVERDRIVE;
    let (x, y) = (p.x, p.y);
    for i in 0..4 {
        let i = i as f32;
        let pale = 1.0 - 0.2 * i;
        fx(m, m.effects_owner(j), 0xf, 0, 30.0 * i + 31.0, x, y, 0.0, 0.0, 1.0, pale, pale);
    }
    for i in 0..3 {
        effect(m, j, 0x15, 30.0 * i as f32 + 30.0, [x, y, 0.0], FIRE);
    }
    effect(m, j, 0x2e, 90.0, [x, y, 0.0], WHITE);
    let [x, y] = camp_middle(m, j);
    for kind in SEALS {
        effect(m, j, kind, 0.0, [x, y, 0.0], WHITE);
    }
}

/// Le milieu du camp du joueur `j`.
fn camp_middle(m: &Match, j: usize) -> [f32; 2] {
    let (left, right) = if j == 0 {
        (m.court_left, m.center_x)
    } else {
        (m.center_x, m.court_right)
    };
    [
        (right - left) * 0.5 + left,
        (m.court_bottom - m.court_top) * 0.5 + m.court_top,
    ]
}

/// État 100, le rayon (C à l'état prêt) : il part à la vingt et unième image
/// et dure dix images ; pendant quatre d'entre elles, il touche.
fn ray(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let substate = m.players[j].substate;
    if substate == 0x10 {
        m.sounds.push(0xcf);
        cry(m, [0xd9, 0xd8], 2);
    }
    if substate == 0x15 {
        ray_starts(m, j);
    }
    if (0x15..=0x1e).contains(&substate) {
        ray_glow(m, j, substate % 4 == 0);
    }
    if (0x17..=0x1a).contains(&substate) {
        // L'échelle 10 dit qu'il a déjà touché : l'image s'arrête.
        if m.players[j].facing_scale == 10.0 {
            m.freeze += 1;
        } else {
            shake(m, 4, 4);
            let y = m.players[j].y as i32;
            m.players[j].catch_box = [0, y - 0x14, 0x280, y - 0x12];
        }
    }
    let (p, o) = (&m.players[j], &m.players[1 - j]);
    if collide_box(p.catch_box, p.z, o.reach_box, o.z, 20.0) {
        ray_strikes(m, j);
    }
    m.players[j].substate += 1;
    stand_after(m, j, 0x54);
    get_hit(m, j);
}

fn ray_starts(m: &mut Match, j: usize) {
    let mouth = from(m, j, [30.0, -10.0, -60.0]);
    flash(m, j, 101.0, mouth);
    beams(m, j, mouth, from(m, j, [60.0, -10.0, -60.0]), 0x19);
    let fan = Fan {
        count: 50,
        angle: (90, if j == 0 { 135.0 } else { -45.0 }),
        lift: (5, 0.0),
        sinks: false,
        speed: 30,
    };
    spray(m, from(m, j, [50.0, -10.0, -60.0]), RED, fan);
}

/// Les deux faisceaux d'un rayon : le blanc bleuté (`0x31`), puis le rouge
/// (`0x32`), nés à l'âge `age`, en images.
fn beams(m: &mut Match, j: usize, white: [f32; 3], red: [f32; 3], age: u32) {
    let age = f32::from_bits(age);
    let turn = heading(j);
    let [x, y, z] = white;
    fx(m, j, 0x31, 0, turn, x, y, z, age, 0.6, 1.0, 1.0);
    let [x, y, z] = red;
    fx(m, j, 0x32, 0, turn, x, y, z, age, 0.8, 0.0, 0.0);
}

/// Les lueurs du rayon, chaque image, et ses fumées (`smokes`).
fn ray_glow(m: &mut Match, j: usize, smokes: bool) {
    if smokes {
        muzzle_flash(m, j);
        let base = if j == 0 { 10.0 } else { 170.0 };
        let angle = m.rand_mod(10) as f32 + base - 5.0;
        let at = from(m, j, [60.0, -190.0, 120.0]);
        effect(m, j, 0x14, angle, at, RED);
    }
    let at = from(m, j, [40.0, -70.0, 0.0]);
    effect(m, j, 7, 180.0 - heading(j), at, [0.0; 3]);
    let at = from(m, j, [50.0, -70.0, 0.0]);
    let angle = m.rand_mod(30) as f32 + (180.0 - heading(j)) - 15.0;
    effect(m, j, 0x24, angle, at, RED);
    if m.rand_mod(2) == 0 {
        let [x, y, z] = from(m, j, [60.0, -70.0, 0.0]);
        let ty = m.rand_mod(20) as f32 + y - 10.0;
        m.fx_emit_b(x, ty, z, [1.0, 0.4, 0.8], 60.0, heading(j));
        m.fx_emit_b(x, y, z, [1.0, 0.6, 0.6], 60.0, heading(j));
    }
}

/// Le rayon touche l'adversaire : il est projeté et lâche le disque.
fn ray_strikes(m: &mut Match, j: usize) {
    let (s, o) = (side(j), 1 - j);
    let p = &mut m.players[j];
    p.facing_scale = 10.0;
    p.anim_phase += 20.0;
    m.freeze += 10;
    m.sounds.push(0xe);
    shake(m, 0x14, 10);
    let knock_y = (m.rand_mod(4) - 2) as f32;
    let hurt = &mut m.players[o];
    hurt.state = 0x3c;
    hurt.substate = 0;
    (hurt.knock_x, hurt.knock_y, hurt.knock_z) = (15.0 * s, knock_y, 8.0);
    if matches!(m.disc.state, 6 | 0x32) {
        let vy = (m.rand_mod(4) - 2) as f32;
        missiles::drop_disc(m, m.players[o].x - 40.0 * s, [-s, vy, 9.0], -4.0 * s);
        m.disc.gravity = 0.7;
    }
    let (x, y) = (m.players[o].x, m.players[o].y - 30.0);
    let at = [x, y, 0.0];
    let fan = Fan {
        count: 40,
        angle: (360, 0.0),
        lift: (5, 8.0),
        sinks: false,
        speed: 20,
    };
    spray(m, at, [1.0, 1.0, 0.4], fan);
    for _ in 0..20 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(20) as f32 + 10.0;
        m.fx_emit_b(x, y, 0.0, [1.0, 0.6, 0.2], speed, angle);
    }
    for _ in 0..10 {
        let angle = m.rand_mod(360) as f32;
        effect(m, o, 9, angle, at, RED);
    }
    let bolts = if j == 0 { [45.0, -45.0] } else { [135.0, 225.0] };
    for angle in bolts {
        effect(m, o, 10, angle, at, [1.0, 0.6, 0.2]);
    }
    effect(m, o, 7, 0.0, at, [0.0; 3]);
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        effect(m, o, 0xe, angle, at, [1.0, 0.3, 0.2]);
    }
}

// ---------------------------------------------------------------------------
// Les coups de la tenue.
// ---------------------------------------------------------------------------

/// État `0x6e`, le foret (C en tenue) : tenir C le charge pendant ses dix
/// premières images ; il part à la onzième.
fn drill_throw(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    if m.players[j].substate == 6 {
        m.sounds.push(0xce);
        cry(m, [0xd7, 0xd6], 2);
    }
    if m.players[j].substate < 10 && charging(m, j) {
        m.players[j].facing_scale += 0.6;
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        drill_release(m, j);
    }
    linger_by(m, j, 0x11, 20.0, 0.15);
    stand_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher du foret (onzième image de [`drill_throw`]) : le disque part
/// devant elle (`0x88`), dans une vrille d'autant plus rapide qu'il est
/// chargé, dans un sens ou dans l'autre.
fn drill_release(m: &mut Match, j: usize) {
    let s = side(j);
    let charge = m.players[j].facing_scale;
    trail(m, 0x1e, 2);
    shake(m, 0x14, 0xc);
    muzzle_flash(m, j);
    let turn = heading(j);
    let fan = Fan {
        count: 30,
        angle: (90, turn - 45.0),
        lift: (3, 3.0),
        sinks: false,
        speed: 20,
    };
    let [x, y, _] = from(m, j, [80.0, -30.0, 0.0]);
    spray(m, [x, y, 0.0], FIRE, fan);
    let at = from(m, j, [90.0, -150.0, 120.0]);
    for _ in 0..2 {
        let angle = m.rand_mod(40) as f32 + turn - 20.0;
        effect(m, j, 0x14, angle, at, EMBER);
    }
    effect(m, j, 7, 180.0 - turn, from(m, j, [40.0, 0.0, 0.0]), [0.0; 3]);
    // Les deux lueurs qui suivront le disque.
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x21, 0, turn, dx, dy, dz, 0.0, 1.0, 0.0, 0.6);
    m.fx_spawn(0x29, 0, turn, dx, dy, dz, 0.0, 1.0, 0.0, 0.0);
    let (angle, rate) = if m.rand_mod(2) == 0 {
        (90.0, 12.0 + charge)
    } else {
        (270.0, -12.0 - charge)
    };
    let (x, y) = (m.players[j].x, m.players[j].y);
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 60.0 * s, y - 10.0, -10.0);
    d.state = 0x88;
    (d.spin_angle, d.spin_rate, d.spin_speed) = (angle, rate, 12.0);
    (d.vx, d.vy, d.vz) = ((charge * 0.2 + 1.5) * s, 0.0, 0.0);
    d.momentum = [4.0 * s, 0.0, 20.0];
    let (dx, dy, rightward) = (d.x, d.y, 0.0 <= d.vx);
    let p = &mut m.players[j];
    (p.vx, p.vy) = (-14.0 * s, 0.0);
    let trail_angle = if rightward { 0.0 } else { 180.0 };
    m.fx_spawn(5, 0, trail_angle, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    wake(m, j, turn, x - 20.0 * s, y + 10.0, 0.0);
    if charge == 1.0 {
        spend_charge(m, j);
        release_spray(m, j, 0.0, 3, true);
    }
}

/// État `0xa2`, le bond du super (→↑←↓→C en tenue), le disque en main ; la
/// physique y met fin.
fn leap(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let p = &mut m.players[j];
    p.substate += 1;
    (m.disc.x, m.disc.y, m.disc.z) = (p.x, p.y, p.z);
}

/// État `0xa0`, le super en batterie : la partie se fige 40 images, le
/// disque part, puis elle tire missiles et rayons tant qu'il file.
fn battery(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let substate = m.players[j].substate;
    if substate == 0x14 {
        announce(m, j, 0xde);
    }
    match substate {
        0x18..=0x22 => shake(m, 0x32, 1),
        0x23.. => shake(m, 2, 1),
        _ => {}
    }
    if substate == 0x18 {
        let s = side(j);
        let p = &m.players[j];
        let d = &mut m.disc;
        (d.x, d.y, d.z) = (p.x + 100.0 * s, p.y - 10.0, -10.0);
        d.state = 1;
        (d.vx, d.vy) = (s, 0.0);
        d.momentum = [8.0 * s, 0.0, 10.0 * p.facing_scale];
    }
    if 0x17 < substate && substate % 0x2d == 0 {
        battery_beam(m, j);
    }
    if 0x3a < substate && substate % 0x3c < 0x1f {
        battery_glow(m, j, substate % 4 == 0);
    }
    if 0x17 < substate && substate % 5 == 0 {
        battery_missile(m, j, substate % 2 == 0);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x18 < p.substate && m.disc.state != 1 {
        p.state = 0xa1;
        p.substate = 0;
    }
    get_hit(m, j);
}

/// Un rayon du super : deux faisceaux doubles, et la ligne qui touche
/// ([`Match::beam`]).
fn battery_beam(m: &mut Match, j: usize) {
    m.sounds.push(0xcf);
    for dy in [-30.0, -2.0] {
        let at = from(m, j, [120.0, dy, -20.0]);
        beams(m, j, at, at, 0);
    }
    let p = &m.players[j];
    m.beam = Some(Beam {
        x: p.x,
        y: p.y - 20.0,
        leftward: j == 1,
        timer: 0,
    });
}

/// Les lueurs des rayons du super, et leurs fumées (`smokes`).
fn battery_glow(m: &mut Match, j: usize, smokes: bool) {
    let fan = Fan {
        count: 20,
        angle: (90, if j == 0 { 135.0 } else { 45.0 }),
        lift: (5, 0.0),
        sinks: false,
        speed: 30,
    };
    spray(m, from(m, j, [200.0, -30.0, -20.0]), FIRE, fan);
    if smokes {
        muzzle_flash(m, j);
        // Le jeu écrit 17 pour 170.
        let base = match j {
            0 => 10.0,
            _ if m.has(Flaw::Flair) => 17.0,
            _ => 170.0,
        };
        let angle = m.rand_mod(10) as f32 + base - 5.0;
        let at = from(m, j, [180.0, -165.0, 120.0]);
        effect(m, j, 0x14, angle, at, RED);
    }
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    // Le jeu échange les deux écarts du joueur 1.
    let (angle, at) = match j {
        0 => (180.0, [x + 160.0, y - 40.0, z]),
        _ if m.has(Flaw::Flair) => (0.0, [x - 40.0, y - 160.0, z]),
        _ => (0.0, [x - 160.0, y - 40.0, z]),
    };
    effect(m, j, 7, angle, at, [0.0; 3]);
    let at = from(m, j, [180.0, -35.0, 0.0]);
    for first in [true, false] {
        // Le second, écrit directement dans la réserve, ne tire son angle
        // que s'il a sa place.
        if first || m.fx.has_room(0x24, j) {
            let angle = m.rand_mod(30) as f32 + (180.0 - heading(j)) - 15.0;
            effect(m, j, 0x24, angle, at, RED);
        }
    }
    if m.rand_mod(2) == 0 {
        let (front, ahead) = (x + 120.0 * m.flair_side(j), m.flair_angle(j, 0.0));
        let ty = m.rand_mod(20) as f32 + (y - 16.0) - 10.0;
        m.fx_emit_b(front, ty, z - 20.0, [1.0, 0.4, 0.8], 60.0, ahead);
        for dy in [-30.0, -2.0] {
            m.fx_emit_b(front, y + dy, z - 20.0, [1.0, 0.6, 0.6], 60.0, ahead);
        }
    }
}

/// Un missile du super et ses flammes ; son départ sonne une fois sur deux.
fn battery_missile(m: &mut Match, j: usize, sounds: bool) {
    if sounds {
        m.sounds.push(0xd2);
    }
    let [x, y, _] = from(m, j, [60.0, -30.0, 0.0]);
    // Le jeu range 180 dans la hauteur des flammes du joueur 1.
    let flame_z = if j == 0 || !m.has(Flaw::Flair) { 0.0 } else { 180.0 };
    for i in 0..2 {
        if m.fx.has_room(7, j) {
            let angle = m.rand_mod(180) as f32 + 180.0 * i as f32;
            effect(m, j, 7, angle, [x, y, flame_z], [0.0; 3]);
        }
    }
    if m.fx.has_room(0xb, j) {
        let angle = m.rand_mod(20) as f32 - 90.0 - 10.0;
        let at = from(m, j, [72.0, -84.0, 0.0]);
        effect(m, j, 0xb, angle, at, [0.8, 0.6, 0.4]);
    }
    let Some(slot) = m.missiles.iter().position(Option::is_none) else {
        return;
    };
    let [x, y, z] = from(m, j, [50.0, 10.0, -10.0]);
    let away = m.rand_mod(8) as f32;
    let vx = if j == 0 { -away - 1.0 } else { away - 1.0 };
    let vy = (m.rand_mod(16) - 8) as f32;
    let vz = -(m.rand_mod(12) as f32) - 4.0;
    m.missiles[slot] = Some(Missile {
        x,
        y,
        z,
        vx,
        vy,
        vz,
        leftward: j == 1,
        timer: 0,
        color: WHITE,
    });
}

/// État `0xa1`, la fin du super, qui garde la charge.
fn stand_down(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x29 < p.substate {
        p.state = 0;
        p.substate = 0;
    }
    get_hit(m, j);
}

// ---------------------------------------------------------------------------
// Les coups du rattrapage.
// ---------------------------------------------------------------------------

/// État `0x78`, le tir au sol (C au rattrapage) : à sa onzième image, le
/// disque part en l'air devant elle, de côté si elle vise, pour retomber
/// (`0x87`).
fn ground_shot(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let substate = m.players[j].substate;
    if substate == 6 {
        m.sounds.push(0xce);
        cry(m, [0xdb, 0xda], 2);
    }
    if substate == 0xb {
        ground_shot_release(m, j);
    }
    m.players[j].substate += 1;
    fall_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher du tir au sol (onzième image de [`ground_shot`]).
fn ground_shot_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    dive_spray(m, [x + 25.0 * m.flair_side(j), y, z], m.flair_angle(j, 0.0));
    release_trail(m);
    let dy = match tilt(m, j) {
        Tilt::Up => -120.0,
        Tilt::Down => 120.0,
        Tilt::Straight => 0.0,
    };
    m.disc.x = x + (80.0 - 1.2 * z / 0.7) * s;
    m.disc.y = y + dy;
    shake(m, 0x10, 10);
    let at = from(m, j, [30.0, 0.0, -20.0]);
    meteor_burst(m, j, |m| flash(m, j, 61.0, at));
    m.disc.settle_timer = 0;
    meteor_starts(m, j);
    if m.players[j].facing_scale == 1.0 {
        meteor_charge(m, j);
    }
}

/// Les éclats du disque qui part tomber : débris, anneaux et colonne sur
/// lui, puis l'éclair du tireur (`flash`), ses fumées et ses flammes.
fn meteor_burst(m: &mut Match, j: usize, flash: impl FnOnce(&mut Match)) {
    m.freeze += 3;
    m.disc.z = -1.0;
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..20 {
        place_item(m, |m| {
            let vx = (m.rand_mod(8) - 2) as f32;
            let vy = (m.rand_mod(6) - 2) as f32;
            let vz = -(m.rand_mod(6) as f32) - 6.0;
            ([dx, dy], [vx, vy, vz])
        });
    }
    for i in 0..2 {
        m.fx_spawn(0xf, 0, 30.0 * i as f32 + 30.0, dx, dy, dz, 0.0, 1.0, 0.6, 0.0);
    }
    effect(m, j, 0x26, 90.0, [dx, dy, 0.0], [1.0, 0.3, 0.1]);
    flash(m);
    air_plumes(m, j, 150.0);
    air_flame(m, j);
    let turn = if j == 0 { 195.0 } else { -15.0 };
    fx(m, j, 0x32, 0, turn, dx, dy, 0.0, f32::from_bits(10), 1.0, 0.0, 0.0);
}

/// Le disque part tomber (`0x87`), et elle recule.
fn meteor_starts(m: &mut Match, j: usize) {
    let s = side(j);
    let d = &mut m.disc;
    d.state = 0x87;
    (d.vx, d.vy, d.vz) = (0.0, 0.0, 20.0);
    d.gravity = 1.9;
    d.momentum = [6.0 * s, 0.0, 20.0];
    let p = &mut m.players[j];
    (p.vx, p.vy, p.speed) = (-6.0 * s, 0.0, 3.0);
}

/// La gerbe et le sillage d'un tir au sol à charge 1.
fn meteor_charge(m: &mut Match, j: usize) {
    spend_charge(m, j);
    meteor_spray(m, j);
}

fn meteor_spray(m: &mut Match, j: usize) {
    let dz = m.disc.z;
    release_spray(m, j, dz, 8, true);
    let (x, y) = (m.players[j].x, m.players[j].y);
    let (angle, wx) = if j == 0 {
        (35.0, (x - 20.0) - dz)
    } else {
        (145.0, x + 20.0 + dz)
    };
    wake(m, j, angle, wx, y - 40.0, dz);
}

/// Les salves du pilonnage.
const SALVOS: f32 = 9.0;

/// État `0x96`, le pilonnage (←→C au rattrapage) : la partie se fige
/// 40 images, puis elle tire un obus sur la mire à chaque onzième image,
/// deux fois plus vite si A est tenu. Le disque compte les salves
/// (`field_58`) ; à la neuvième, le dernier tir.
fn bombard(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    if m.players[j].substate == 0 {
        announce(m, j, 0xdd);
        m.disc.field_58 = 0.0;
        shells::sight(m, j);
    }
    shells::steer_sight(m, j);
    if m.players[j].substate != 0xb && shells::fires_faster(m, j) {
        m.players[j].substate += 1;
    }
    if m.players[j].substate == 0xb {
        bombard_fire(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x18 < p.substate {
        p.facing_scale = 1.0;
        p.substate = 1;
        m.disc.field_58 += 1.0;
        if SALVOS <= m.disc.field_58 {
            p.state = 0x97;
            p.substate = -10;
            p.speed = 8.0;
        }
    }
    get_hit(m, j);
}

/// Un tir du pilonnage : sa gerbe, ses fumées dans tous les sens, et l'obus.
fn bombard_fire(m: &mut Match, j: usize) {
    m.sounds.push(0xcb);
    dive_spray(m, from(m, j, [25.0, 0.0, 0.0]), heading(j));
    flash(m, j, 51.0, from(m, j, [0.0; 3]));
    let z = m.players[j].z;
    for _ in 0..4 {
        let angle = m.rand_mod(360) as f32;
        let at = from(m, j, [70.0 - z * 0.5, -130.0 - z * 0.005, 120.0]);
        effect(m, j, 0x14, angle, at, [1.0, 0.3, 0.6]);
        let angle = m.rand_mod(360) as f32;
        let at = from(m, j, [70.0 - z * 0.1, -130.0 - z * 0.1, 120.0]);
        effect(m, j, 0xc, angle, at, RED);
    }
    for _ in 0..4 {
        let angle = m.rand_mod(360) as f32;
        let at = from(m, j, [60.0 - z * 0.5, -20.0 - z * 0.005, 0.0]);
        effect(m, j, 7, angle, at, [0.0; 3]);
    }
    shells::fire(m, j);
    let p = &m.players[j];
    (m.disc.x, m.disc.y, m.disc.z) = (p.x, p.y, p.z);
    shake(m, 2, 1);
}

/// État `0x97`, le dernier tir du pilonnage : le disque tombe au milieu du
/// camp adverse, ou au quart qu'elle vise.
fn last_shell(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let substate = m.players[j].substate;
    if substate == 6 {
        m.sounds.push(0xce);
    }
    if substate == 0xb {
        last_shell_release(m, j);
    }
    m.players[j].substate += 1;
    fall_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher du dernier tir (onzième image de [`last_shell`]).
fn last_shell_release(m: &mut Match, j: usize) {
    dive_spray(m, from(m, j, [25.0, 0.0, 0.0]), heading(j));
    release_trail(m);
    let part = match tilt(m, j) {
        Tilt::Up => 0.25,
        Tilt::Down => 0.75,
        Tilt::Straight => 0.5,
    };
    m.disc.x = camp_middle(m, 1 - j)[0];
    m.disc.y = (m.court_bottom - m.court_top) * part + m.court_top;
    // Le joueur 1 secoue l'écran trois fois plus.
    shake(m, if j == 0 { 0x14 } else { 0x3c }, 10);
    let p = &m.players[j];
    let at = [p.x - 30.0, p.y, p.z - 20.0];
    meteor_burst(m, j, |m| {
        // Le joueur 0 tire aussi au hasard, mais pose toujours le même.
        if j == 0 {
            m.rand_mod(2);
            effect(m, j, 0x15, 61.0, at, WHITE);
        } else {
            flash(m, j, 61.0, at);
        }
    });
    meteor_starts(m, j);
    meteor_spray(m, j);
}

/// Les lueurs que la scène garde sur le foret (types `0x21` et `0x29`)
/// suivent le disque.
pub(super) fn follow_disc(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for kind in [0x21, 0x29] {
        if let Some(e) = m.fx.each_mut(kind, SCENE).next() {
            (e.x, e.y, e.z) = (x, y, z);
        }
    }
}
