//! Les coups de la sorte 8 dans le cerveau (états `100..0xca`, hors du moteur
//! commun), d'après `FUN_0077c8c0` (joueur 0), `FUN_00794800` (joueur 1) et
//! `FUN_007abc30` (ordinateur). L'ordinateur ne charge aucun coup.
//!
//! - C à l'état prêt (`0x6e`, `0x6f`, `0x70`) : le vent, qui repousse
//!   l'adversaire tant que C est tenu et que dure la jauge.
//! - C en tenue (100) : le tir lent (le disque `0x8b`), qui s'emballe passé le
//!   filet ; tenir C le ralentit et retarde son réveil.
//! - C au rattrapage (`0x78`) : le rebond (`0x8d`), qui repart du sol en
//!   courbe ; la direction tenue règle sa portée.
//! - ←→C en tenue (`0x8c`) : la tornade (`0x93`), lente, qui écarte les
//!   joueurs.
//! - ←→C au rattrapage (`0x96`, `0x97`) : le disque téléguidé (`0x9d`), une
//!   spirale qu'elle retourne d'une pression sur A ou C, suspendue en l'air.
//! - B en l'air (`0xbe..0xc6`) : le vol dirigé, tant que B est tenu ; elle y
//!   rattrape le disque.
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::strikes::{BLUE, announce, burst, charging, cry, release_trail, stand_after, trail};
use super::cpu::{REMOTE_MODE, REVERSE, WIND_MODE};
use super::disc::{any_angle, chip, chip_star, remote_flash};
use crate::engine::effects::SCENE;
use crate::engine::fighter::brain::{disc_in_catch_box, hold_in_air, place_ready_catch_box, take_disc};
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::moves::hold_pose;
use crate::engine::fighter::throws::{linger, wake};
use crate::engine::fighter::{Tilt, cpu_move, decide, decide_as, fx, profile_of, side, tilt};
use crate::engine::kind5::disc::around;
use crate::engine::math::{self, polar};
use crate::engine::{Match, collide_box};

/// Les états de coup de la sorte 8 dans le cerveau ; `None` pour un état
/// commun.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    match m.players[j].state {
        100 => slow_throw(m, j),
        0x6e => wind_up(m, j),
        0x6f => wind(m, j),
        0x70 => wind_down(m, j),
        0x78 => hop_throw(m, j),
        0x8c => tornado_throw(m, j),
        0x96 => remote_throw(m, j),
        0x97 => remote_control(m, j),
        0xbe..=0xc6 => hover(m, j),
        0xca => return Some(victory(m, j)),
        _ => return None,
    }
    Some(false)
}

/// L'angle d'un éclat tourné vers l'adversaire.
pub(crate) fn ahead(j: usize) -> f32 {
    if j == 0 { 0.0 } else { 180.0 }
}

/// L'angle `angle` du joueur 0, en miroir pour le joueur 1.
pub(crate) fn facing(j: usize, angle: f32) -> f32 {
    if j == 0 { angle } else { 180.0 - angle }
}

/// Le souffle (3) d'un lâcher, à `(dx, dy)` devant elle.
pub(crate) fn puff(m: &mut Match, j: usize, dx: f32, dy: f32, z: f32, color: [f32; 3]) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    let tag = if j == 0 { 1 } else { 0 };
    let [r, g, b] = color;
    fx(m, j, 3, tag, 0.0, x + dx * side(j), y + dy, z, 0.0, r, g, b);
}

/// L'étoile `0x12` d'un lâcher.
pub(crate) fn star(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    fx(m, j, 0x12, 0, ahead(j), x, y, z, 0.0, 1.0, 0.7, 0.4);
}

/// Un anneau `0xf` d'un lâcher.
pub(crate) fn ring(m: &mut Match, j: usize, size: f32, [r, g, b]: [f32; 3]) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    fx(m, j, 0xf, 0, size, x, y, z, 0.0, r, g, b);
}

/// La couleur des anneaux de lâcher.
pub(crate) const SAND: [f32; 3] = [1.0, 0.8, 0.6];

/// L'éclair d'un lâcher en l'air, derrière elle, à la hauteur du disque : à 35°
/// pour le joueur 0, à `p1_angle` pour le joueur 1.
pub(crate) fn air_wake(m: &mut Match, j: usize, p1_angle: f32) {
    let (x, y, dz, s) = (m.players[j].x, m.players[j].y, m.disc.z, side(j));
    wake(m, j, [35.0, p1_angle][j], (x - 20.0 * s) - dz * s, y - 40.0, dz);
}

/// La gerbe d'un lâcher en l'air, à la hauteur du disque.
pub(crate) fn air_burst(m: &mut Match, j: usize) {
    let at = [m.players[j].x, m.players[j].y, m.disc.z];
    burst(m, at, BLUE, 50, 8);
}

/// L'éventail `0x3f` du disque, une lame de chaque côté.
fn disc_blades(m: &mut Match, angle: f32) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..2 {
        m.fx_spawn(0x3f, 0, angle, x, y, z, 0.0, 0.5, 1.0, 1.0);
    }
}

/// État 100, le tir lent (C en tenue) : elle compte deux par deux jusqu'à sa
/// quatorzième image (ses cris partent à la douzième, [`Flaw::LostCry`]) ; tenir C le retient, et il part à la dix-huitième.
fn slow_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    if m.players[j].substate == if m.has(Flaw::LostCry) { 0xb } else { 0xc } {
        m.sounds.push(0x212);
        cry(m, [0x21d, 0x21c], 2);
    }
    if m.players[j].substate < 0xe {
        m.players[j].substate += 1;
        if charging(m, j) {
            m.disc.spin_angle += 0.1;
        }
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0x12 {
        slow_release(m, j);
    }
    linger(m, j, 0x19, 18.0);
    stand_after(m, j, 0x25);
    get_hit(m, j);
}

/// L'angle du tir lent, et le compteur dont part le disque : plus il est
/// raide, plus il tarde à être tenu pour posé.
fn slow_aim(m: &mut Match, j: usize) -> (f32, i32) {
    // L'ordinateur tire au hasard.
    if cpu_move(m, j).is_some() {
        return [(-25.0, -3), (25.0, -3), (-50.0, -14), (50.0, -14), (0.0, 0)][m.rand_mod(5) as usize];
    }
    let input = m.input[j];
    let forward = if j == 0 { input.right } else { input.left };
    match (input.up, input.down, forward) {
        (true, _, true) => (-25.0, -3),
        (_, true, true) => (25.0, -3),
        (true, ..) => (-50.0, -14),
        (_, true, _) => (50.0, -14),
        _ => (0.0, 0),
    }
}

/// Le lâcher du tir lent (dix-huitième image de [`slow_throw`]).
fn slow_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    release_trail(m);
    let (angle, settle) = slow_aim(m, j);
    let angle = facing(j, angle);
    let (mx, my) = polar(angle, 8.0);
    let d = &mut m.disc;
    (d.vx, d.vy) = polar(angle, (1.0 - d.spin_angle) * 12.0);
    d.vz = 0.0;
    (d.x, d.y, d.z) = (x + 40.0 * s, y, -10.0);
    d.momentum = [mx, my, 8.0];
    d.settle_timer = settle;
    d.state = 0x8b;
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, 0.0], BLUE, 50, 8);
    puff(m, j, 50.0, 0.0, 0.0, [0.0; 3]);
    star(m, j);
    ring(m, j, 0.0, SAND);
    wake(m, j, ahead(j), x + 60.0 * s, y, 0.0);
    for i in 0..8 {
        fx(m, j, 0x2b, 0, i as f32 * 45.0, x, y + 100.0, z - 100.0, 0.0, 0.5, 0.8, 1.0);
    }
}

/// État `0x6e`, le vent se lève : à la cinquième image, un éclat, et il
/// souffle.
fn wind_up(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.players[j].substate += 1;
    get_hit(m, j);
    if m.players[j].substate != 5 {
        return;
    }
    m.sounds.push(0x215);
    cry(m, [0x21f, 0x21e], 2);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    for i in 0..0x14 {
        let (vx, vy) = polar(i as f32 * 18.0, if i % 2 == 0 { 3.0 } else { 5.0 });
        chip(m, m.effects_owner(j), [x, y, z], 1.0, |_| [vx, vy, -6.0], any_angle);
    }
    fx(m, j, 0x15, 0, 10.0, x, y, z, 0.0, 0.1, 0.2, 1.0);
    let p = &mut m.players[j];
    p.substate = 0;
    p.state = 0x6f;
}

/// État `0x6f`, le vent : il balaie tout le court à sa hauteur, et fait
/// reculer l'adversaire vers le fond, d'autant plus qu'il est près. L'ordinateur
/// décide lui-même de la suite ; C relâché, le joueur s'arrête.
fn wind(m: &mut Match, j: usize) {
    decide_as(m, 99999, WIND_MODE, j);
    wind_gusts(m, j);
    let y = m.players[j].y as i32;
    m.players[j].catch_box = [0, y - 0x28, 640, y + 0x28];
    blow(m, j);
    m.players[j].substate += 1;
    get_hit(m, j);
    if cpu_move(m, j).is_some() {
        return;
    }
    let p = &mut m.players[j];
    if !p.held[2] {
        p.substate = 0;
        p.state = 0x70;
    }
    if p.anim_phase < 1.0 {
        p.state = 0x62;
        p.substate = 0;
    } else if p.held[2] {
        p.anim_phase -= 0.2;
    }
}

/// Les éclats et le bruit du vent.
fn wind_gusts(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let (x, y, z, substate) = (p.x, p.y, p.z, p.substate);
    if substate % 2 == 0 {
        let ty = around(m, y, 80);
        let dx = (m.rand_mod(23) * m.rand_mod(23)) as f32;
        let gust = if m.flair_side(j) < 0.0 { x + 100.0 - dx } else { dx + (x - 100.0) };
        fx(m, j, 0x3e, 0, ahead(j), gust, ty, z, 0.0, 0.1, 0.2, 1.0);
        let speed = m.rand_mod(40) as f32 + 10.0;
        let blue = 1.0 - m.rand_mod(6) as f32 * 0.1;
        let ty = around(m, y, 100);
        let tx = x - m.rand_mod(200) as f32 * side(j);
        m.fx_emit_b(tx, ty, -20.0, [0.2, 1.0, blue], speed, ahead(j));
    }
    if substate % 5 == 0 {
        ring(m, j, 0.0, [0.6, 0.6, 0.4]);
        let angle = any_angle(m);
        fx(m, j, 0x1d, 0, angle, x, y, z, f32::from_bits(3), 0.1, 0.2, 1.0);
    }
    if substate % 8 == 0 {
        let angle = any_angle(m);
        fx(m, j, 0x13, 0, angle, x, y, z, 0.0, 0.4, 0.4, 1.0);
    }
    if substate % 0x14 == 0 {
        m.sounds.push(0x214);
    }
}

/// La poussée du vent sur l'adversaire, à 450 ou moins.
fn blow(m: &mut Match, j: usize) {
    let distance = m.players[1].x - m.players[0].x;
    let (p, o) = (&m.players[j], &m.players[1 - j]);
    if !o.field_6b && distance <= 450.0 && collide_box(p.catch_box, p.z, o.body_box, o.z, 1.0) {
        m.players[1 - j].x += (13.0 - distance / 34.0) * side(j);
    }
}

/// État `0x70`, le vent retombe : la reprise après huit images.
fn wind_down(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.players[j].substate += 1;
    get_hit(m, j);
    let p = &mut m.players[j];
    if 7 < p.substate {
        p.facing_scale = 1.0;
        p.state = 10;
        p.substate = 0;
    }
}

/// État `0x78`, le rebond (C au rattrapage) : il part à la onzième image ;
/// puis elle plane. Tenir C ne grandit que l'échelle du joueur 1, qui n'en
/// fait rien.
fn hop_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    if m.players[j].substate == 6 {
        m.sounds.push(0x212);
        m.sounds.push(0x216);
        cry(m, [0x221, 0x220], 2);
    }
    if j == 1 && m.players[j].substate < 0xb && charging(m, j) {
        m.players[j].facing_scale += 0.1;
    }
    if m.players[j].substate == 0xb {
        hop_release(m, j);
    }
    m.players[j].substate += 1;
    let p = &mut m.players[j];
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 9;
        p.substate = 0;
    }
    get_hit(m, j);
}

/// La vitesse du rebond : vers l'adversaire, plus vite vers l'avant, moins
/// vers l'arrière ; et vers le haut ou le bas. L'ordinateur la tire, et garde
/// le second tirage pour variante.
fn hop_speed(m: &mut Match, j: usize) -> (f32, f32) {
    if cpu_move(m, j).is_some() {
        let vy = [0.0, 3.0, -3.0][m.rand_mod(3) as usize];
        m.ai_move = m.rand_mod(3);
        return ([-7.0, -4.0, -10.0][m.ai_move as usize], vy);
    }
    let vy = match tilt(m, j) {
        Tilt::Up => -3.0,
        Tilt::Down => 3.0,
        Tilt::Straight => 0.0,
    };
    let input = m.input[j];
    let vx = match (j, input.left, input.right) {
        (0, true, _) => 4.0,
        (0, _, true) => 10.0,
        (1, true, _) => -10.0,
        (1, _, true) => -4.0,
        _ => 7.0 * side(j),
    };
    (vx, vy)
}

/// Le lâcher du rebond (onzième image de [`hop_throw`]).
fn hop_release(m: &mut Match, j: usize) {
    let (s, back) = (side(j), m.recoil_side(j));
    let p = &mut m.players[j];
    p.speed = 5.0;
    p.vx -= 4.0 * back;
    let (x, y, z) = (p.x, p.y, p.z);
    puff(m, j, -z * 0.5, z, z, [0.0; 3]);
    star(m, j);
    ring(m, j, 0.0, SAND);
    // L'éclair d'un joueur 1 humain part avant la gerbe, d'où le disque est
    // tenu ; les autres, après, d'où il est lâché.
    let wakes_first = j == 1 && cpu_move(m, j).is_none();
    if wakes_first {
        air_wake(m, j, 145.0);
    }
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x21, 0, ahead(j), dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
    disc_blades(m, ahead(j));
    release_trail(m);
    let (vx, vy) = hop_speed(m, j);
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 40.0 * s, y, z);
    d.state = 0x8d;
    d.settle_timer = 0;
    (d.vx, d.vy, d.vz) = (vx, vy, 8.0);
    d.gravity = 1.2;
    d.momentum = [2.0 * s, 0.0, 12.0];
    d.field_58 = 2.0 * s;
    m.players[j].facing_scale = -0.4;
    air_burst(m, j);
    if !wakes_first {
        air_wake(m, j, 145.0);
    }
}

/// État `0x8c`, la tornade (←→C en tenue) : la partie se fige 40 images ; elle
/// part à la onzième.
fn tornado_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    if m.players[j].substate == 1 {
        announce(m, j, 0x222);
    }
    if m.players[j].substate == 6 {
        m.sounds.push(0x212);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        tornado_release(m, j);
    }
    linger(m, j, 0x13, 20.0);
    stand_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher de la tornade (onzième image de [`tornado_throw`]).
fn tornado_release(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y) = (m.players[j].x, m.players[j].y);
    m.sounds.push(0x217);
    release_trail(m);
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 30.0 * s, y, -10.0);
    d.state = 0x93;
    (d.vx, d.vy, d.vz) = (5.0 * s, 0.0, 0.0);
    d.momentum = [8.0 * s, 0.0, 20.0];
    let (dx, dy, dz) = (d.x, d.y, d.z);
    m.fx_spawn(5, 0, 0.0, dx - 400.0, dy, dz, 0.0, 0.0, 0.0, 0.0);
    m.fx_spawn(0x21, 0, 0.0, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
    m.fx_spawn(0x44, 0, 0.0, dx, dy, dz, 0.0, 0.2, 0.6, 0.9);
    m.fx_spawn(0x44, 0, 22.5, dx, dy + 100.0, dz - 100.0, 0.0, 0.0, 0.0, 0.4);
    heavy_flash(m, j, 40.0, [1.0; 3]);
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// Les éclats du lâcher d'un super au sol, son souffle à `reach` devant : une
/// étoile, deux anneaux, une étincelle, l'éclair, et trois traits vers
/// l'arrière.
pub(crate) fn heavy_flash(m: &mut Match, j: usize, reach: f32, color: [f32; 3]) {
    heavy_flash_with(m, j, reach, color, [180.0, 230.0, 130.0]);
}

/// [`heavy_flash`], ses traits dans l'ordre `streaks`.
pub(crate) fn heavy_flash_with(m: &mut Match, j: usize, reach: f32, color: [f32; 3], streaks: [f32; 3]) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    puff(m, j, reach, -30.0, 0.0, color);
    star(m, j);
    ring(m, j, 40.0, SAND);
    ring(m, j, 60.0, [1.0, 0.9, 0.8]);
    let blue = m.rand_mod(10) as f32 * 0.1;
    let angle = any_angle(m);
    fx(m, j, 0x1d, 0, angle, x, y, z, 0.0, 1.0, 0.3, blue);
    wake(m, j, facing(j, -30.0), x - 20.0 * s, y + 40.0, 0.0);
    for angle in streaks {
        let angle = facing(j, angle);
        fx(m, j, 0x42, 0, angle, x + 40.0 * s, y, -20.0, f32::from_bits(0x14), 1.0, 0.7, 0.3);
    }
}

/// État `0x96`, le disque téléguidé (←→C au rattrapage) : la partie se fige 40
/// images. Elle compte deux par deux jusqu'à sa dixième image ; le disque part
/// à la onzième, et elle le dirige (`0x97`).
fn remote_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    if m.players[j].substate == 0 {
        announce(m, j, 0x223);
    }
    if m.players[j].substate == 2 {
        m.sounds.push(2);
        m.sounds.push(0x212);
    }
    if m.players[j].substate < 10 {
        m.players[j].substate += 1;
    }
    if m.players[j].substate == 0xb {
        remote_release(m, j);
    }
    if 0xc < m.players[j].substate {
        get_hit(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 0x97;
        p.substate = 0;
        (p.vx, p.vy, p.speed) = (0.0, 0.0, 0.0);
    }
}

/// Le lâcher du disque téléguidé (onzième image de [`remote_throw`]) : une
/// spirale à 70°, vers le bas si le haut est tenu et vers le haut si c'est le
/// bas, d'où elle s'enroule vers la direction tenue.
fn remote_release(m: &mut Match, j: usize) {
    let s = side(j);
    trail(m, 0x32, 2);
    let back = m.recoil_side(j);
    let p = &mut m.players[j];
    (p.vx, p.vy, p.speed) = (-2.0 * back, 0.0, 6.0);
    let (x, y, z) = (p.x, p.y, p.z);
    let up = match tilt(m, j) {
        Tilt::Up => true,
        Tilt::Down => false,
        Tilt::Straight => m.rand_mod(2) == 0,
    };
    let (angle, rate) = if up { (70.0, -10.0) } else { (-70.0, 10.0) };
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 20.0 * s, y, z);
    d.spin_angle = facing(j, angle);
    d.spin_rate = rate * s;
    d.spin_speed = 17.0;
    (d.vx, d.vy) = polar(d.spin_angle, d.spin_speed);
    d.vz = 0.0;
    d.field_10 = 0.0;
    d.momentum = [10.0 * s, 0.0, 10.0];
    d.field_58 = 10.0;
    d.state = 0x9d;
    let (dx, dy) = (d.x, d.y);
    puff(m, j, -z * 0.8, -30.0, z, [0.0; 3]);
    star(m, j);
    ring(m, j, 0.0, SAND);
    m.fx_spawn(5, 0, 0.0, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    disc_blades(m, 0.0);
    air_burst(m, j);
    air_wake(m, j, 215.0);
}

/// État `0x97`, le téléguidage : suspendue en l'air, hors d'atteinte, elle
/// retourne la spirale à chaque pression sur A ou C, jusqu'à ce que le disque
/// change d'état.
fn remote_control(m: &mut Match, j: usize) {
    m.players[j].substate += 1;
    let reverses = match cpu_move(m, j) {
        Some(choice) => choice == REVERSE,
        None => {
            let (held, input) = (&m.players[j].held, &m.input[j]);
            !held[0] && !held[2] && (input.a || input.c)
        }
    };
    if reverses {
        remote_reverse(m, j);
    }
    halo(m, j);
    decide_as(m, 99999, REMOTE_MODE, j);
    if m.disc.state != 0x9d {
        let p = &mut m.players[j];
        p.facing_scale = 1.0;
        p.state = 9;
        p.substate = 0;
        p.speed = 10.0;
    }
}

/// La spirale change de sens ; son éventail se rouvre, et tout éclate autour
/// d'elle et du disque.
fn remote_reverse(m: &mut Match, j: usize) {
    m.sounds.push(0x218);
    m.disc.spin_rate = -m.disc.spin_rate;
    for blade in m.fx.each_mut(0x3f, SCENE) {
        blade.timer = 0;
    }
    remote_flash(m, [1.0, 0.6, 0.6], [0.6, 1.0, 1.0]);
    chip_star(m, m.effects_owner(j), [[3.0, -6.0], [4.0, -6.0]]);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    for _ in 0..0xf {
        let speed = m.rand_mod(20) as f32;
        let ty = around(m, y, 50);
        let tx = around(m, x, 50);
        m.fx_emit_b(tx, ty, 0.0, [0.3, 0.6, 0.3], speed, 270.0);
    }
    for _ in 0..5 {
        // Chaque axe tire son angle, derrière elle.
        let behind = |m: &mut Match| {
            let spread = m.rand_mod(180) as f32;
            math::DEG2RAD * if j == 0 { spread + 90.0 } else { 90.0 - spread }
        };
        let launch = |m: &mut Match| {
            let vy = (math::sin(behind(m)) * 3.0) as f32;
            let vx = (math::cos(behind(m)) * 3.0) as f32;
            [vx, vy, -6.0]
        };
        chip(m, m.effects_owner(j), [x, y - 50.0, z], 1.0, launch, any_angle);
    }
    fx(m, j, 0x15, 0, 16.0, x, y, 0.0, 0.0, 0.3, 1.0, 0.6);
    for kind in [0x13, 0x14] {
        let angle = any_angle(m);
        fx(m, j, kind, 0, angle, x, y, z, 0.0, 0.7, 0.3, 0.3);
    }
    fx(m, j, 0x1f, 0, 180.0, x, y, z, 0.0, 0.4, 0.4, 1.0);
    fx(m, j, 0x1f, 0, 0.0, x, y - 50.0, z, 0.0, 0.4, 0.4, 1.0);
    for _ in 0..5 {
        let angle = any_angle(m);
        fx(m, j, 0x1a, 0, angle, x, y - 50.0, z, 0.0, 0.6, 0.4, 0.4);
    }
}

/// Ce qui la suit dans tous ses états : une étincelle au hasard autour d'elle,
/// une image sur huit.
pub fn sparkle(m: &mut Match, j: usize) {
    let p = &m.players[j];
    if p.substate % 8 != 0 {
        return;
    }
    let (x, y, z) = (p.x, p.y, p.z);
    let blue = 1.0 - m.rand_mod(10) as f32 * 0.1;
    let sz = (z - m.rand_mod(60) as f32) - 20.0;
    let sy = (m.rand_mod(50) as f32 + y) - 25.0;
    let sx = (m.rand_mod(50) as f32 + x) - 25.0;
    m.fx_emit_a(sx, sy, sz, [1.0, 1.0, blue], 0.0, 0.0, 0.0);
}

/// Le halo au sol qui la suit en l'air, une image sur huit.
fn halo(m: &mut Match, j: usize) {
    let p = &m.players[j];
    if p.substate % 8 == 0 {
        let (x, y) = (p.x, p.y);
        fx(m, j, 0x15, 0, 8.0, x, y, 0.0, 0.0, 0.1, 0.8, 0.6);
    }
}

/// États `0xbe..0xc6`, le vol dirigé (B en l'air) : elle y rattrape le disque
/// comme en saut, et rien ne peut l'y toucher.
fn hover(m: &mut Match, j: usize) {
    decide(m, 0x3c, j);
    place_ready_catch_box(m, j);
    if m.disc.z < -10.0 && !m.disc.uncatchable && disc_in_catch_box(m, j, 20.0) {
        take_disc(m, j, profile_of(m, j).catch.anim_rates[2]);
        hover_catch_flash(m, j);
        m.players[j].speed = 3.0;
        hold_in_air(m, j);
    }
    halo(m, j);
    m.players[j].substate += 1;
}

/// Les éclats d'un rattrapage en vol : à droite pour les deux joueurs, seul le
/// décalage qui suit la hauteur du disque est en miroir.
fn hover_catch_flash(m: &mut Match, j: usize) {
    let (x, y, dz) = (m.players[j].x, m.players[j].y, m.disc.z);
    let rise = dz * side(j);
    fx(m, j, 0xb, 0, 0.0, (x + 40.0) - rise, y + 10.0, dz, 0.0, 0.2, 0.2, 1.0);
    for _ in 0..2 {
        let angle = any_angle(m);
        fx(m, j, 8, 0, angle, x - rise, y - 25.0, dz, 0.0, 0.5, 1.0, 0.3);
    }
    for _ in 0..50 {
        let angle = m.rand_mod(180) as f32 - 90.0;
        let vz = -(m.rand_mod(5) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a((x + 40.0) - rise, y - 10.0, dz, BLUE, speed, vz, angle);
    }
    for _ in 0..8 {
        let angle = any_angle(m);
        let speed = m.rand_mod(6) as f32 + 2.0;
        m.fx_emit_b(x + 40.0, y - 10.0, dz, [0.0, 0.3, 0.3], speed, angle);
    }
}

/// État `0xca`, la victoire du match : elle s'envole
/// ([`super::physics::physics`]), et crie une fois en haut.
fn victory(m: &mut Match, j: usize) -> bool {
    m.players[j].field_6b = true;
    decide(m, 99999, j);
    let p = &mut m.players[j];
    match p.substate {
        0 => {
            p.z = -0.5;
            (p.vx, p.vy, p.speed) = (0.0, 0.0, 4.0);
        }
        0x28 => {
            let [first, second] = profile_of(m, j).voices.victory;
            cry(m, [second, first], 2);
        }
        _ => {}
    }
    hold_pose(m, j)
}
