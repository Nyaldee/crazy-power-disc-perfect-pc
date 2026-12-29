//! Les coups de la sorte 5 dans le cerveau (états `100..0x96`, hors du
//! moteur commun), d'après `FUN_00651550` (joueur 0), `FUN_00667c80`
//! (joueur 1) et `FUN_0067d750` (ordinateur). L'ordinateur ne charge aucun
//! coup, lit ses directions dans [`Match::ai_move`], et ne peut pas être
//! touché pendant qu'il frappe.
//!
//! - ↓→C et ↑→C en tenue (100, `0x65`) : la spirale, qui part vers le bas ou
//!   le haut et s'enroule (le disque `0x81`), d'autant plus que C est tenu.
//! - C en tenue (`0x6e`) : le créneau, qui avance à angles droits (`0x82`) ;
//!   tenir C allonge ses côtés.
//! - C au rattrapage (`0x78`) : la frappe en saut, qui rebondit au sol
//!   (`0x83`).
//! - ←→C en tenue (`0x8c`) : le super, une spirale serrée qui traverse le
//!   terrain (`0x85`), insaisissable ; il ne se renvoie qu'à la parade
//!   (`0x86`).
//! - ←→C au rattrapage (`0x96`) : le marteau, un disque lourd (`0x84`) qui
//!   rebondit au hasard dans de grands fracas.
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::hit::{get_hit, get_hit_once};
use crate::engine::fighter::strikes::{BLUE, announce, begin, burst, charging, cry, fall_after, ground_streak, release_trail, stand_after, trail};
use crate::engine::fighter::throws::linger;
use crate::engine::fighter::{Tilt, fx, side, tilt, tilts_up};
use crate::engine::math::polar;
use crate::engine::Match;

/// Les états de coup de la sorte 5 dans le cerveau ; `None` pour un état
/// commun.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    match m.players[j].state {
        100 | 0x65 => spiral_throw(m, j),
        0x6e => square_throw(m, j),
        0x78 => spike(m, j),
        0x8c => super_throw(m, j),
        0x96 => hammer(m, j),
        _ => return None,
    }
    Some(false)
}

/// Les éclats d'un lâcher : le souffle (3) en `puff`, l'éclat `0x12` à la
/// hauteur `flash_z`, et l'anneau `0xf` à la hauteur `ring_z`.
fn release_flash(m: &mut Match, j: usize, puff: [f32; 3], flash_z: f32, ring_z: f32) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    let tag = if j == 0 { 1 } else { 0 };
    let [px, py, pz] = puff;
    fx(m, j, 3, tag, 0.0, px, py, pz, 0.0, 0.0, 0.0, 0.0);
    fx(m, j, 0x12, 0, 0.0, x, y, flash_z, 0.0, 1.0, 0.7, 0.4);
    fx(m, j, 0xf, 0, 0.0, x, y, ring_z, 0.0, 1.0, 0.8, 0.6);
}

/// Le souffle d'un coup au sol, devant elle.
fn ground_puff(m: &Match, j: usize) -> [f32; 3] {
    let p = &m.players[j];
    [p.x + 50.0 * side(j), p.y - 30.0, 0.0]
}

/// Le souffle d'un coup en l'air, qui recule avec la hauteur.
fn air_puff(m: &Match, j: usize) -> [f32; 3] {
    let p = &m.players[j];
    [p.x - p.z * side(j), p.y - 30.0, p.z]
}

/// L'éclair d'une frappe vers le bas, à la hauteur du disque, et sa gerbe.
fn air_burst(m: &mut Match, j: usize) {
    let (x, y, dz) = (m.players[j].x, m.players[j].y, m.disc.z);
    m.players[j].facing_scale = 1.4;
    burst(m, [x, y, dz], BLUE, 50, 8);
    let turn = if j == 0 { 35.0 } else { 145.0 };
    let [r, g, b] = BLUE;
    fx(m, j, 0xd, 0, turn, x, y, dz, 0.0, r, g, b);
}

/// La lueur `0x21` qui accompagne le créneau et le super.
fn escort(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let blue = m.rand_mod(8) as f32 * 0.4;
    m.fx_spawn(0x21, 0, 0.0, x, y, z, 0.0, 0.0, 1.0, blue);
}

/// États 100 et `0x65`, les spirales vers le bas et vers le haut (↓→C, ↑→C en
/// tenue) : elle compte deux par deux jusqu'à sa dixième image (ses
/// cris partent aux images 2 et 6, [`Flaw::LostCry`]) ; tenir C charge
/// la spirale, qui part à la quinzième.
fn spiral_throw(m: &mut Match, j: usize) {
    begin(m, j, 8);
    let up = m.players[j].state == 0x65;
    let [breath, voice] = if m.has(Flaw::LostCry) { [1, 5] } else { [2, 6] };
    if m.players[j].substate == breath {
        m.sounds.push(0xaa);
    }
    if m.players[j].substate == voice {
        cry(m, [0xb4, 0xb5], 3);
    }
    let charges = charging(m, j);
    let p = &mut m.players[j];
    if p.substate < 10 {
        p.substate += 1;
    }
    if charges && p.substate < 0xf {
        p.facing_scale += 0.7;
    }
    p.substate += 1;
    if p.substate == 0xf {
        spiral_release(m, j, up);
    }
    linger(m, j, if up { 0x18 } else { 0x19 }, 20.0);
    stand_after(m, j, 0x25);
    get_hit_once(m, j);
}

/// Le lâcher de la spirale (quinzième image de [`spiral_throw`]) : le disque
/// part à 20° (`0x81`), et tourne à chaque image de 7° plus la charge. Au
/// joueur 1, la charge ouvre aussi l'angle de départ.
fn spiral_release(m: &mut Match, j: usize, up: bool) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z, charge) = (p.x, p.y, p.z, p.facing_scale);
    let puff = ground_puff(m, j);
    release_flash(m, j, puff, if up { 0.0 } else { z }, z);
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    let angle = m.rand_mod(10) as f32 - 5.0;
    m.fx_spawn(0x1e, 0, angle, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
    trail(m, 0x1e, 2);
    // L'angle de départ et son pas, dans le sens où la spirale s'enroule.
    let turn = if up { 1.0 } else { -1.0 };
    let (angle, rate) = if j == 0 {
        (-20.0 * turn, (charge + 7.0) * turn)
    } else {
        (
            (charge * 10.0 + 20.0) * turn + 180.0,
            -(charge + 7.0) * turn,
        )
    };
    let reversed = j == 1 && !up && m.has(Flaw::CurveStart);
    let (vx, vy) = polar(angle, 19.0);
    let d = &mut m.disc;
    d.x = x + 60.0 * s;
    d.y = y;
    d.z = -10.0;
    // Le joueur 1 garde le compteur du disque.
    if j == 0 {
        d.settle_timer = 0;
    }
    d.state = 0x81;
    d.spin_angle = angle;
    d.spin_rate = rate;
    d.spin_speed = 19.0;
    d.field_58 = 4.0 * s;
    d.field_10 = 2.0 * s;
    d.vx = if reversed { -vx } else { vx };
    d.vy = vy;
    d.vz = 0.0;
    d.momentum = [8.0 * s, 0.0, 14.0];
    let wake = if d.vx < 0.0 { 180.0 } else { 0.0 };
    let (dx, dy) = (d.x, d.y);
    m.fx_spawn(5, 0, wake, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    ground_streak(m, j);
    m.players[j].facing_scale = 1.8;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0x6e`, le créneau (C en tenue) : tenir C allonge ses côtés, jusqu'à
/// la quinzième image pour le joueur 0 (même après le lâcher), la dixième
/// pour le joueur 1 ; il part à la onzième.
fn square_throw(m: &mut Match, j: usize) {
    begin(m, j, 8);
    if m.players[j].substate == 1 {
        m.sounds.push(0xaa);
    }
    if m.players[j].substate == 5 {
        cry(m, [0xb7, 0xb6], 2);
    }
    let last = if j == 0 { 0xf } else { 10 };
    if m.players[j].substate < last && charging(m, j) {
        m.disc.field_10 += 0.6;
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        square_release(m, j);
    }
    linger(m, j, 0x12, 20.0);
    stand_after(m, j, 0x17);
    get_hit_once(m, j);
}

/// Le lâcher du créneau (onzième image de [`square_throw`]) : le disque part
/// vers le haut ou le bas (`0x82`), et tournera à angle droit. Son
/// `spin_rate` dit le prochain virage : 0 vers le haut, 1 vers le bas, plus
/// 10 s'il avance vers la gauche.
fn square_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    for _ in 0..0x14 {
        for angle in [90.0, 270.0] {
            let speed = m.rand_mod(50) as f32;
            let tx = x - (m.rand_mod(20) as f32 + 20.0) * s;
            m.fx_emit_b(tx, y, z, [0.0, 0.6, 0.8], speed, angle);
        }
    }
    let puff = ground_puff(m, j);
    release_flash(m, j, puff, 0.0, z);
    escort(m);
    trail(m, 0x32, 2);
    let up = tilts_up(m, j);
    let (vx, vy) = polar(if up { 270.0 } else { 90.0 }, 14.0);
    let d = &mut m.disc;
    d.x = x + 60.0 * s;
    d.y = y;
    d.z = -10.0;
    d.settle_timer = 2;
    d.state = 0x82;
    d.spin_rate = if up { 1.0 } else { 0.0 } + if j == 0 { 0.0 } else { 10.0 };
    d.vx = vx * s;
    d.vy = vy;
    d.momentum = [12.0 * s, 0.0, 14.0];
    ground_streak(m, j);
    if m.players[j].facing_scale == 1.0 {
        m.players[j].facing_scale = -0.4;
        burst(m, [x, y, 0.0], BLUE, 50, 3);
    }
}

/// État `0x78`, la frappe en saut (C au rattrapage) : à sa onzième image, le
/// disque part vers le sol (`0x83`), droit ou à 20° ; elle retombe comme
/// d'un saut.
fn spike(m: &mut Match, j: usize) {
    begin(m, j, 8);
    if m.players[j].substate == 6 {
        m.sounds.push(0xaa);
    }
    if m.players[j].substate == 5 {
        cry(m, [0xb9, 0xb8], 2);
    }
    if m.players[j].substate == 0xb {
        spike_release(m, j);
    }
    linger(m, j, 0x12, 20.0);
    m.players[j].substate += 1;
    fall_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher de la frappe en saut (onzième image de [`spike`]).
fn spike_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    let puff = air_puff(m, j);
    // L'anneau du joueur 1 reste au sol.
    release_flash(m, j, puff, z, if j == 0 { z } else { 0.0 });
    release_trail(m);
    let back = m.recoil_side(j);
    let p = &mut m.players[j];
    p.speed = 6.0;
    p.vx = -2.0 * back;
    let angle = match tilt(m, j) {
        Tilt::Straight => 0.0,
        Tilt::Up => -20.0,
        Tilt::Down => 20.0,
    };
    let (vx, vy) = polar(angle, 9.0);
    let (mx, my) = polar(angle, 2.0);
    let d = &mut m.disc;
    d.x = x + 50.0 * s;
    d.y = y;
    d.z = z;
    d.settle_timer = 0;
    d.field_58 = 1.0;
    d.gravity = 1.4;
    d.state = 0x83;
    d.vx = vx * s;
    d.vy = vy;
    d.vz = -15.0;
    d.momentum = [mx * s, my, 10.0];
    air_burst(m, j);
}

/// État `0x8c`, le super (←→C en tenue) : la partie se fige 40 images ; à sa
/// onzième image, le disque part en spirale serrée (`0x85`).
fn super_throw(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    if m.players[j].substate == 1 {
        announce(m, j, 0xba);
    }
    if m.players[j].substate == 6 {
        m.sounds.push(0xaa);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        super_release(m, j);
    }
    linger(m, j, 0x12, 20.0);
    stand_after(m, j, 0x17);
    get_hit_once(m, j);
}

/// Le lâcher du super (onzième image de [`super_throw`]). Le signe de sa
/// vitesse de rotation dit qui l'a lancé.
fn super_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    m.sounds.push(0xb0);
    ground_streak(m, j);
    let puff = ground_puff(m, j);
    release_flash(m, j, puff, 0.0, z);
    escort(m);
    trail(m, 0x1e, 2);
    let (angle, speed) = if j == 0 { (40.0, 10.0) } else { (140.0, -10.0) };
    let (vx, vy) = polar(angle, speed);
    let d = &mut m.disc;
    d.x = x + 60.0 * s;
    d.y = y;
    d.z = -10.0;
    d.state = 0x85;
    d.spin_angle = angle;
    d.spin_rate = -16.0;
    d.spin_speed = speed;
    d.vx = vx * s;
    d.vy = vy;
    d.vz = 0.0;
    d.momentum = [14.0 * s, 0.0, 20.0];
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0x96`, le marteau (←→C au rattrapage) : la partie se fige 40 images,
/// elle reste suspendue, puis frappe à sa onzième image et retombe comme
/// d'un saut.
fn hammer(m: &mut Match, j: usize) {
    begin(m, j, 0xf);
    let substate = m.players[j].substate;
    if substate == 1 {
        announce(m, j, 0xbb);
    }
    if substate == 6 {
        m.sounds.push(0xaa);
    }
    if substate == 0xb {
        hammer_release(m, j);
    } else if substate < 0xb {
        let p = &mut m.players[j];
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
    }
    linger(m, j, 0x12, 20.0);
    m.players[j].substate += 1;
    fall_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher du marteau (onzième image de [`hammer`]) : le disque tombe
/// devant elle (`0x84`). Le signe de `spin_rate` dit vers quel camp il
/// rebondira.
fn hammer_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    let puff = air_puff(m, j);
    release_flash(m, j, puff, z, 0.0);
    trail(m, 0x14, 1);
    let p = &mut m.players[j];
    p.speed = 8.0;
    p.vx = -3.0 * s;
    let d = &mut m.disc;
    d.x = x + 60.0 * s;
    d.y = y;
    d.z = z;
    d.state = 0x84;
    d.spin_rate = if j == 0 { 0.0 } else { -1.0 };
    d.vx = 2.0 * s;
    d.vy = 0.0;
    d.vz = 0.0;
    d.gravity = 1.6;
    d.momentum = [15.0 * s, 0.0, 10.0];
    air_burst(m, j);
}
