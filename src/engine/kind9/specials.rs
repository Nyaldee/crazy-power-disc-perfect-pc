//! Les coups de la sorte 9 dans le cerveau (états `100..0xac`, hors du moteur
//! commun), d'après `FUN_007dc490` (joueur 0), `FUN_007f68a0` (joueur 1) et
//! `FUN_0080ff50` (ordinateur, qui lit sa variante [`Match::ai_move`] au lieu
//! des directions).
//!
//! - C à l'état prêt (`0x8c`) : la bombe, lancée en cloche dans le camp
//!   adverse ; la direction tenue règle sa portée.
//! - ↑←C ou ↓←C en tenue (100) : la boucle (le disque `0x8f`, puis `0x90`),
//!   lancée en reculant ; tenir C l'accélère.
//! - C en tenue (`0x6e`) : le tir qui revient (`0x8e`), parti en arrière.
//! - C au rattrapage (`0x78..0x7b`) : elle se téléporte en haut, en bas ou au
//!   milieu du court, et frappe vers le bas.
//! - C en l'air (`0x82`, `0x83`) : le coup de pied, qui frappe le disque en
//!   vol (`0x91`).
//! - ←→C en tenue (`0x96`) : le mur (`0x92`), un disque qui accélère, sous un
//!   rideau haut comme le court.
//! - ←→C en l'air (`0xa0`) : la boule de feu.
//! - Le tour complet en tenue (`0xac`, `0xaa`, `0xab`) : un bond jusqu'à sa
//!   ligne, quatre rayons, puis le mur.
//!
//! Le cerveau connaît aussi un état `0x6f`, une variante du tir qui revient,
//! qu'aucun code du jeu n'atteint : il n'est pas repris.
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::strikes::{BLUE, announce, burst, cry, end_after, glide_after, release_trail, stand_after};
use super::disc::shake;
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::throws::{linger, wake};
use crate::engine::fighter::{Tilt, cpu_move, decide, fx, side, tilt};
use crate::engine::jet::specials::impact_burst;
use crate::engine::kind5::disc::around;
use crate::engine::kind8::disc::{any_angle, place};
use crate::engine::kind8::specials::{SAND, ahead, air_burst, air_wake, facing, heavy_flash, heavy_flash_with, puff, ring, star};
use crate::engine::math::{self, polar};
use crate::engine::obstacles::{Kind, Obstacle};
use crate::engine::{Match, collide_box};

/// Les états de coup de la sorte 9 dans le cerveau ; `None` pour un état
/// commun.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    let strike = match m.players[j].state {
        100 => loop_throw,
        0x6e => returning_throw,
        0x78 => vanish,
        0x79 => reappear,
        0x7a => coil_up,
        0x7b => dive_throw,
        0x82 => kick,
        0x83 => kick_end,
        0x8c => bomb,
        0x96 => wall_throw,
        0xa0 => fire_ball,
        0xaa => beams,
        0xab => beams_end,
        0xac => leap,
        _ => return None,
    };
    decide(m, 99999, j);
    strike(m, j);
    Some(false)
}

/// La place du joueur.
fn at(m: &Match, j: usize) -> [f32; 3] {
    let p = &m.players[j];
    [p.x, p.y, p.z]
}

// ---------------------------------------------------------------------------
// Au sol.
// ---------------------------------------------------------------------------

/// État 100, la boucle : elle part à la treizième image, pendant le petit saut
/// en arrière qui finit le coup ([`super::physics::physics`]).
fn loop_throw(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let substate = p.substate;
    if substate < 0xb && p.held[2] {
        m.disc.field_10 += 0.05;
    }
    if substate == 4 {
        m.sounds.push(0x235);
        m.sounds.push(2);
        cry(m, [0x245, 0x244], 2);
    }
    if substate == 0xc {
        loop_release(m, j);
    }
    m.players[j].substate += 1;
}

/// Le lâcher de la boucle : une cloche qui passe le milieu du camp adverse
/// (aux deux cinquièmes) en cinquante images.
fn loop_release(m: &mut Match, j: usize) {
    let s = side(j);
    let [x, y, z] = at(m, j);
    let front = x + 80.0 * s;
    let rise = if j == 0 { 290.0 } else { 250.0 };
    fx(m, j, 0x2a, 0, rise, x, y, z, 0.0, 1.0, 0.4, 0.2);
    fx(m, j, 0xd, 0, rise, front, y, 0.0, 0.0, 1.0, 1.0, 0.0);
    fx(m, j, 0xd, 0, rise, front, y - 100.0, z, 0.0, 1.0, 0.4, 0.2);
    fx(m, j, 0xf, 0, 80.0, front, y, z, 0.0, 1.0, 1.0, 1.0);
    for _ in 0..4 {
        let kind = if m.rand_mod(2) == 0 { 0x13 } else { 0x14 };
        let angle = any_angle(m);
        fx(m, j, kind, 0, angle, x + 80.0 * m.flair_side(j), y + 10.0, 0.0, 0.0, 1.0, 0.4, 0.2);
        let angle = any_angle(m);
        fx(m, j, 0x1d, 0, angle, front, y, 0.0, 0.0, 1.0, 0.4, 0.2);
    }
    for _ in 0..0x1e {
        let speed = m.rand_mod(50) as f32;
        let ty = m.rand_mod(20) as f32 + y;
        let tx = x + m.rand_mod(20) as f32 * s;
        m.fx_emit_b(tx, ty, z, [0.5, 0.2, 0.5], speed, ahead(j));
    }
    release_trail(m);
    let reach = if j == 0 { m.court_right - m.center_x } else { m.center_x - m.court_left };
    let target = m.center_x + reach * 0.4 * s;
    let vz = m.rand_mod(10) as f32 + 15.0;
    let d = &mut m.disc;
    d.spin_rate *= d.field_10;
    (d.x, d.y, d.z) = (x + 30.0 * s, y, -13.0);
    d.state = 0x8f;
    d.settle_timer = 0;
    (d.vx, d.vz) = ((target - x) / 50.0, vz);
    d.momentum = [5.0 * s, 0.0, 8.0];
    puff(m, j, 100.0 * s, -30.0, 0.0, [0.0; 3]);
    fx(m, j, 0x12, 0, m.flair_angle(j, 0.0), x, y, z, 0.0, 1.0, 0.7, 0.4);
    ring(m, j, 0.0, SAND);
    let blue = m.rand_mod(10) as f32 * 0.1;
    let angle = any_angle(m);
    fx(m, j, 0x1d, 0, angle, x, y, z, 0.0, 1.0, 0.3, blue);
    wake(m, j, m.flair_angle(j, -30.0), x - 20.0 * m.flair_side(j), y + 40.0, 0.0);
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0x6e`, le tir qui revient : il part à la onzième image.
fn returning_throw(m: &mut Match, j: usize) {
    if m.players[j].substate == 4 {
        m.sounds.push(2);
        m.sounds.push(0x230);
        cry(m, [0x247, 0x246], 2);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        returning_release(m, j);
    }
    linger(m, j, 0x13, 20.0);
    stand_after(m, j, 0x17);
}

/// La visée du tir qui revient, pour un joueur 0 : l'angle de ses lueurs, sa
/// vitesse et son accélération. Visé, il recule d'abord ; droit, il part de
/// l'arrêt.
fn returning_aim(m: &Match, j: usize) -> (f32, [f32; 2], f32) {
    let input = m.input[j];
    let forward = if j == 0 { input.right } else { input.left };
    let choice = cpu_move(m, j).unwrap_or(match (input.up, input.down, forward) {
        (true, _, true) => 2,
        (_, true, true) => 3,
        (true, ..) => 1,
        (_, true, _) => 4,
        _ => 0,
    });
    match choice {
        1 => (-50.0, [-4.0, -10.0], 1.0),
        2 => (-100.0, [-4.0, -5.0], 1.0),
        3 => (100.0, [-4.0, 5.0], 1.0),
        4 => (50.0, [-4.0, 10.0], 1.0),
        _ => (0.0, [0.0, 0.0], 1.7),
    }
}

/// Le lâcher du tir qui revient (onzième image de [`returning_throw`]).
fn returning_release(m: &mut Match, j: usize) {
    let s = side(j);
    let [x, y, _] = at(m, j);
    release_trail(m);
    let (angle, [vx, vy], pull) = returning_aim(m, j);
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 100.0 * s, y, -10.0);
    (d.vx, d.vy, d.vz) = (vx * s, vy, 0.0);
    d.field_58 = pull * s;
    d.momentum = [6.0 * s, 0.0, 8.0];
    d.state = 0x8e;
    if j == 0 {
        d.settle_timer = 0;
    }
    let [dx, dy, dz] = place(m);
    m.fx_spawn(5, 0, angle, dx - 400.0, dy, dz, 0.0, 0.0, 0.0, 0.0);
    m.fx_spawn(0x21, 0, angle, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
    m.fx_spawn(0x29, 0, angle, dx, dy, dz, 0.0, 1.0, 1.0, 0.0);
    // Le joueur 1 pose ses deux traits de biais dans l'autre ordre.
    let streaks = if j == 0 { [180.0, 230.0, 130.0] } else { [180.0, 130.0, 230.0] };
    heavy_flash_with(m, j, 100.0, [0.0; 3], streaks);
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0x8c`, la bombe : lancée à la seizième image. Rien ne peut l'y
/// toucher.
fn bomb(m: &mut Match, j: usize) {
    m.players[j].substate += 1;
    match m.players[j].substate {
        0xd => {
            m.sounds.push(0x231);
            m.sounds.push(0);
            cry(m, [0x249, 0x248], 2);
        }
        0x10 => bomb_release(m, j),
        _ => {}
    }
    let p = &mut m.players[j];
    if 0x1f < p.substate {
        p.state = 10;
        p.substate = 0;
    }
}

/// La part du camp adverse que franchit la bombe : un cinquième vers
/// l'arrière, quatre vers l'avant, sinon la moitié.
fn bomb_reach(m: &Match, j: usize) -> f32 {
    let input = m.input[j];
    let (back, forward) = if j == 0 { (input.left, input.right) } else { (input.right, input.left) };
    match cpu_move(m, j).unwrap_or(if back { 1 } else if forward { 2 } else { 0 }) {
        1 => 0.2,
        2 => 0.8,
        _ => 0.5,
    }
}

/// Le lancer de la bombe (seizième image de [`bomb`]).
fn bomb_release(m: &mut Match, j: usize) {
    let s = side(j);
    let [x, y, z] = at(m, j);
    fx(m, j, 0xd, 0, facing(j, -60.0), x - 20.0 * s, y + 10.0, -60.0, 0.0, 0.2, 0.4, 1.0);
    let rise = facing(j, 120.0);
    fx(m, j, 0x2a, 0, rise, x, y, -100.0, f32::from_bits(2), 1.0, 1.0, 1.0);
    fx(m, j, 0xa, 0, rise, x + 20.0 * s, y, -150.0, f32::from_bits(2), 0.5, 0.5, 1.0);
    for _ in 0..2 {
        let angle = any_angle(m) - 180.0;
        fx(m, j, 0xc, 0, angle, x + 20.0 * s, y, -150.0, f32::from_bits(6), 0.2, 0.1, 0.6);
    }
    for size in [40.0, 60.0] {
        fx(m, j, 0xf, 0, size, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
    }
    fx(m, j, 0x33, 0, if j == 0 { 1.0 } else { 180.0 }, x, y - 100.0, z - 100.0, 0.0, 0.7, 0.7, 1.0);
    for _ in 0..10 {
        let speed = m.rand_mod(100) as f32;
        let ty = around(m, y, 40);
        let tx = around(m, x + 30.0 * s, 60);
        m.fx_emit_b(tx, ty, z - 100.0, [1.0, 0.8, 0.0], speed, facing(j, -60.0));
    }
    let camp = if j == 0 { m.court_right - m.center_x } else { m.center_x - m.court_left };
    let target = m.center_x + camp * bomb_reach(m, j) * s;
    let vy = m.rand_mod(3) as f32 - 1.0;
    m.obstacles.push(Obstacle::launched(Kind::Bomb, 0, [x, y, z - 60.0], [(target - x) / 45.0, vy, 20.0]));
}

// ---------------------------------------------------------------------------
// Le mur, et les rayons qui le précèdent.
// ---------------------------------------------------------------------------

/// État `0x96`, le mur (←→C en tenue) : la partie se fige 40 images ; il part
/// à la onzième.
fn wall_throw(m: &mut Match, j: usize) {
    m.mark_trail(j, 0xf);
    if m.players[j].substate == 1 {
        announce(m, j, 0x24e);
    }
    if m.players[j].substate == 6 {
        m.sounds.push(0x23a);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        let (mx, my) = polar(ahead(j), 4.0);
        wall_release(m, j, 0.0, [mx, my, 18.0]);
    }
    linger(m, j, 0x13, 20.0);
    stand_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher du mur, au hasard de la hauteur du court, à la vitesse `vx` :
/// deux halos dans son propre but, et trois rideaux derrière le disque.
fn wall_release(m: &mut Match, j: usize, vx: f32, momentum: [f32; 3]) {
    let s = side(j);
    let [x, y, _] = at(m, j);
    release_trail(m);
    let (top, bottom) = (m.court_top, m.court_bottom);
    let ty = m.rand_mod((bottom - top) as i32) as f32 + top;
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 100.0 * s, ty, -10.0);
    (d.vx, d.vy, d.vz) = (vx, 0.0, 0.0);
    d.field_58 = 2.0 * s;
    d.momentum = momentum;
    d.state = 0x92;
    let [dx, dy, dz] = place(m);
    m.fx_spawn(5, 0, ahead(j), dx - 400.0, dy, dz, 0.0, 0.0, 0.0, 0.0);
    m.fx_spawn(0x21, 0, ahead(j), dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
    let goal = if j == 0 { m.court_left } else { m.court_right };
    for (size, shade) in [(51.0, 1.0), (45.0, 0.6)] {
        fx(m, j, 0x15, 1, size, goal, 240.0, 0.0, 0.0, shade, shade, shade);
    }
    heavy_flash(m, j, 100.0, [1.0; 3]);
    fx(m, j, 0x2a, 0, facing(j, 180.0), x + 80.0 * s, y, -20.0, 0.0, 0.9, 0.6, 1.0);
    // Un rideau tient le haut et le bas du court dans `y` et `z`.
    let veil = if j == 0 { -360.0 } else { -180.0 };
    m.fx_spawn(0x43, 0, veil, dx - 130.0 * s, top, bottom, f32::from_bits(1), 0.4, 0.4, 0.0);
    m.fx_spawn(0x43, 0, veil, dx - 50.0 * s, top, bottom, 0.0, 1.0, 1.0, 0.4);
    m.fx_spawn(0x43, 0, ahead(j), dx, top, bottom, 0.0, 1.0, 1.0, 1.0);
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0xac`, le bond des rayons : elle emporte le disque jusqu'à sa ligne,
/// où elle atterrit dans l'état `0xaa` ([`super::physics::physics`]).
fn leap(m: &mut Match, j: usize) {
    m.players[j].substate += 1;
    let [x, y, z] = at(m, j);
    (m.disc.x, m.disc.y, m.disc.z) = (x, y, z);
}

/// La colonne où naissent les rayons.
fn beam_x(j: usize) -> f32 {
    if j == 0 { 200.0 } else { 440.0 }
}

/// Les quatre rayons, ou leurs charges : deux de chaque côté d'elle, à 90, l'un
/// `gap` plus haut que l'autre, en opposition.
fn place_beams(m: &mut Match, j: usize, kind: Kind, z: f32, gap: f32) {
    let y = m.players[j].y;
    let x = beam_x(j);
    for (variant, y, z, angle) in [(1, y + 90.0, z, 0.0), (1, y + 90.0, z - gap, 180.0), (0, y - 90.0, z - gap, 0.0), (0, y - 90.0, z, 180.0)] {
        m.obstacles.push(Obstacle::launched(kind, variant, [x, y, z], [angle, 0.0, 0.0]));
    }
}

/// État `0xaa`, les rayons (le tour complet en tenue) : hors d'atteinte, elle
/// les charge dès la première image et les ouvre à la trentième, pour deux
/// cents images.
fn beams(m: &mut Match, j: usize) {
    m.players[j].body_box = [0; 4];
    if m.players[j].substate == 1 {
        announce(m, j, 0x250);
    }
    m.players[j].substate += 1;
    let substate = m.players[j].substate;
    let [x, y, z] = at(m, j);
    if substate % 8 == 0 {
        let green = m.rand_mod(4) as f32 * 0.1;
        let angle = any_angle(m);
        fx(m, j, 0x1d, 0, angle, x, y + 100.0, z - 100.0, 0.0, 1.0, green, 0.0);
    }
    if substate % 10 == 0 {
        let size = if m.rand_mod(2) == 0 { 20.0 } else { 19.0 };
        fx(m, j, 0x15, 1, size, x, y, z, 0.0, 1.0, 1.0, 1.0);
    }
    let speed = m.rand_mod(40) as f32 + 10.0;
    let ty = around(m, y, 100);
    let tx = around(m, x, 100);
    m.fx_emit_b(tx, ty, z, [0.6; 3], speed, 270.0);
    match substate {
        1 => place_beams(m, j, Kind::Charge, z - 60.0, 50.0),
        0x1a => {
            for size in [70.0, 69.0, 68.0] {
                // À gauche pour les deux joueurs.
                let left = m.court_left;
                fx(m, j, 0x15, 1, size, left, y, 0.0, 0.0, 1.0, 1.0, 1.0);
            }
            shake(m, 10, 8);
        }
        0x1e => {
            m.sounds.push(0x23e);
            place_beams(m, j, Kind::Beam, z, 50.0);
        }
        _ => {}
    }
    end_after(m, j, 199, 0xab, 0);
}

/// État `0xab`, la fin des rayons : elle lance le mur à la onzième image, et
/// éteint les rayons à la dix-huitième.
fn beams_end(m: &mut Match, j: usize) {
    m.players[j].body_box = [0; 4];
    if m.players[j].substate == 4 {
        m.sounds.push(2);
        cry(m, [0x242, 0x241], 2);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        shake(m, 10, 10);
        let vx = if m.has(Flaw::WallStart) { 5.0 } else { 5.0 * side(j) };
        let momentum = if j == 0 {
            [-4.0, 0.0, 8.0]
        } else {
            let (mx, my) = polar(180.0, 15.0);
            [mx, my, 10.0]
        };
        wall_release(m, j, vx, momentum);
        if j == 0 {
            let [x, y, z] = at(m, j);
            fx(m, j, 0x2e, 0, 0.0, x, y, z, 0.0, 1.0, 1.0, 1.0);
        }
    }
    if m.players[j].substate == 0x12 {
        for o in m.obstacles.iter_mut().filter(|o| o.kind == Kind::Beam) {
            o.timer = 1000;
        }
    }
    linger(m, j, 0x13, 20.0);
    stand_after(m, j, 0x17);
}

// ---------------------------------------------------------------------------
// En l'air.
// ---------------------------------------------------------------------------

/// État `0x78`, la téléportation (C au rattrapage) : à la sixième image, elle
/// passe à 50 du haut ou du bas du court, ou à mi-hauteur.
fn vanish(m: &mut Match, j: usize) {
    if m.players[j].substate == 3 {
        let [x, y, z] = at(m, j);
        fx(m, j, 0x2e, 0, 90.0, x, y, 0.0, f32::from_bits(5), 0.8, 0.8, 1.0);
        fx(m, j, 0x17, 0, 60.0, x, y, z, f32::from_bits(7), 0.8, 0.8, 1.0);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 2 {
        m.sounds.push(0x233);
    }
    if m.players[j].substate <= 5 {
        return;
    }
    let y = match tilt(m, j) {
        Tilt::Up => m.court_top + 50.0,
        Tilt::Down => m.court_bottom - 50.0,
        Tilt::Straight => (m.court_bottom - m.court_top) * 0.5 + m.court_top,
    };
    let back = m.recoil_side(j);
    let p = &mut m.players[j];
    p.y = y;
    (p.vx, p.vy, p.speed) = (-back, 0.0, 8.0);
    p.facing_scale = 1.0;
    p.state = 0x79;
    p.substate = 0;
}

/// État `0x79` : elle réapparaît.
fn reappear(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.substate += 1;
    if p.substate == 10 {
        p.facing_scale = 1.0;
        p.state = 0x7a;
        p.substate = 6;
    }
    get_hit(m, j);
}

/// État `0x7a` : elle s'arme, six images.
fn coil_up(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.substate -= 1;
    if p.substate == 0 {
        p.facing_scale = 1.0;
        p.state = 0x7b;
        cry(m, [0x24d, 0x24c], 2);
    }
}

/// État `0x7b`, la frappe vers le bas : elle compte deux par deux jusqu'à sa
/// dixième image ; le disque part à la onzième.
fn dive_throw(m: &mut Match, j: usize) {
    if m.players[j].substate == 6 {
        m.sounds.push(2);
    }
    if m.players[j].substate < 10 {
        m.players[j].substate += 1;
    }
    if m.players[j].substate == 0xb {
        dive_release(m, j);
    }
    if 0xc < m.players[j].substate {
        get_hit(m, j);
    }
    m.players[j].substate += 1;
    glide_after(m, j, 0x17);
}

/// Le lâcher de la frappe (onzième image de [`dive_throw`]), droit ou à 10
/// degrés.
fn dive_release(m: &mut Match, j: usize) {
    const CHARGE: f32 = 1.2;
    let s = side(j);
    let [x, y, z] = at(m, j);
    puff(m, j, -z, -100.0, z, [0.0; 3]);
    star(m, j);
    ring(m, j, 0.0, SAND);
    let front = x - z * 0.7 * s;
    fx(m, j, 0x2a, 1, 215.0, front, y, z, 0.0, 1.0, 1.0, 1.0);
    fx(m, j, 0x13, 1, facing(j, 35.0), front, y, z, 0.0, 1.0, 1.0, 1.0);
    for angle in [170.0, -100.0] {
        fx(m, j, 0x24, 1, facing(j, angle), front, y + 150.0, z - 150.0, 0.0, 1.0, 0.4, 0.1);
    }
    release_trail(m);
    m.players[j].facing_scale = CHARGE;
    if cpu_move(m, j).is_some() {
        m.ai_move = m.rand_mod(3);
    }
    let angle = match tilt(m, j) {
        Tilt::Up => -10.0,
        Tilt::Down => 10.0,
        Tilt::Straight => 0.0,
    };
    let (vx, vy) = polar(angle, 15.0 / CHARGE);
    let (mx, my) = polar(angle, CHARGE);
    let d = &mut m.disc;
    (d.vx, d.vy, d.vz) = (vx * s, vy, -12.5 / CHARGE);
    d.momentum = [mx * s, my, 6.0 * CHARGE];
    (d.x, d.y, d.z) = (x + 40.0 * s, y, z - 20.0);
    d.state = 0xd;
    if j == 0 {
        d.settle_timer = 0;
    }
    air_burst(m, j);
    air_wake(m, j, 145.0);
}

/// État `0x82`, le coup de pied (C en l'air) : son pied, tendu de la onzième à
/// la quatorzième image, frappe le disque en vol.
fn kick(m: &mut Match, j: usize) {
    if m.players[j].substate == 4 {
        m.sounds.push(0x234);
        cry(m, [0x24b, 0x24a], 2);
    }
    m.players[j].substate += 1;
    let substate = m.players[j].substate;
    if substate == 8 {
        kick_flash(m, j);
        m.players[j].speed = 8.0;
    }
    if (0xb..0xf).contains(&substate) {
        let p = &mut m.players[j];
        let (x, y) = (p.x as i32, p.y as i32);
        let (left, right) = if j == 0 { (x, x + 0x50) } else { (x - 0x50, x) };
        p.catch_box = [left, y - 0x2d, right, y + 0x2d];
    }
    let p = &m.players[j];
    if collide_box(p.catch_box, p.z - 40.0, m.disc.hitbox, m.disc.z, 60.0) {
        kick_disc(m, j);
    }
    let p = &mut m.players[j];
    if 0x1f < p.substate {
        p.state = 9;
        p.substate = 0;
    }
}

/// L'élan du coup de pied.
fn kick_flash(m: &mut Match, j: usize) {
    let [x, y, z] = at(m, j);
    fx(m, j, 0x1d, 0, 0.0, x, y + 100.0, z - 160.0, f32::from_bits(5), 1.0, 0.7, 0.3);
    let turn = if j == 0 { 181.0 } else { 180.0 };
    fx(m, j, 0x33, 0, turn, x - z * 1.2 * side(j), y + 100.0, z - 100.0, 0.0, 1.0, 1.0, 1.0);
    fx(m, j, 0xf, 0, 60.0, x, y, z - 60.0, f32::from_bits(4), 0.0, 0.3, 0.9);
    for i in 0..5 {
        fx(m, j, 0x1a, 0, 60.0 - i as f32 * 50.0, x, y, z - 60.0, 0.0, 1.0, 0.4, 0.3);
    }
}

/// Le disque frappé du pied : rabattu au sol (`0x91`), un peu vers le haut ou
/// le bas selon la direction tenue et sa propre course.
fn kick_disc(m: &mut Match, j: usize) {
    let s = side(j);
    let [dx, dy, dz] = place(m);
    impact_burst(m, m.effects_owner(j), dx, dy, dz);
    m.sounds.push(0x238);
    m.freeze += 10;
    m.players[j].state = 0x83;
    let bend = match tilt(m, j) {
        Tilt::Up => -4.0,
        Tilt::Down => 4.0,
        Tilt::Straight => 0.0,
    };
    let [x, y, _] = at(m, j);
    let d = &mut m.disc;
    let angle = math::angle_to(x, y, x + 5.0, y + d.vy + bend);
    let (vx, vy) = polar(angle, 5.0);
    let (mx, my) = polar(angle, 15.0);
    d.state = 0x91;
    d.settle_timer = 0;
    d.spin_angle = angle;
    (d.vx, d.vy, d.vz) = (vx * s, vy, -20.0);
    d.gravity = 0.8;
    d.momentum = [-mx * s, my, 15.0];
    for _ in 0..50 {
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, 0.0, BLUE, speed, vz, angle);
    }
}

/// État `0x83` : le coup de pied a porté, et elle finit son saut.
fn kick_end(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.substate += 1;
    if p.substate == 8 {
        p.speed = 8.0;
    }
    if 0x1f < p.substate {
        p.state = 9;
        p.substate = 0;
    }
}

/// État `0xa0`, la boule de feu (←→C en l'air) : la partie se fige 40 images ;
/// suspendue, elle la lance à la douzième, droit ou à 30 degrés.
fn fire_ball(m: &mut Match, j: usize) {
    m.mark_trail(j, 0xf);
    let substate = m.players[j].substate;
    if substate == 1 {
        announce(m, j, 0x24f);
    }
    if substate == 8 {
        m.sounds.push(0x23b);
    }
    if substate < 0xc {
        let p = &mut m.players[j];
        (p.speed, p.vx, p.vy) = (0.0, 0.0, 0.0);
    }
    if substate == 0xc {
        let back = m.recoil_side(j);
        let p = &mut m.players[j];
        (p.speed, p.vx) = (8.0, -2.0 * back);
        let angle = facing(j, match tilt(m, j) {
            Tilt::Up => -30.0,
            Tilt::Down => 30.0,
            Tilt::Straight => 0.0,
        });
        let (vx, vy) = polar(angle, 14.0);
        let [x, y, z] = at(m, j);
        m.obstacles.push(Obstacle::launched(Kind::FireBall, 0, [x, y, z - 40.0], [vx, vy, 7.0]));
        air_burst(m, j);
        air_wake(m, j, 215.0);
    }
    get_hit(m, j);
    m.players[j].substate += 1;
    glide_after(m, j, 0x23);
}
