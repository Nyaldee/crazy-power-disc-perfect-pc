//! Les états du disque propres à la sorte 4, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! Le tir en biais (`0x7d`) ricoche sur les murs du haut et du bas à 5° de
//! l'horizontale, en accélérant, avec ses traînées. Le disque de la frappe
//! (`0x7e`) accélère de 10 % par image en rebondissant. Celui du super
//! (`0x7f`) flotte en l'air, puis part en trombe (`0x80`) à 50, en
//! ricochant aussi.

use crate::engine::disc_brain::{
    fence, fly, goal_line, mirror_trails, place_hitbox, step, wall_dent, wall_sparks,
};
use crate::engine::effects::SCENE;
use crate::engine::math::polar;
use crate::engine::Match;

// ---------------------------------------------------------------------------
// Les transitions.
// ---------------------------------------------------------------------------

/// État `0x7d`, le tir en biais.
pub fn steep_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    m.disc.settle_timer += 1;
}

/// État `0x7e`, le disque de la frappe : une lueur et une fumée derrière
/// lui.
pub fn strike_tick(m: &mut Match) {
    m.disc.landing_marker = 1;
    let (x, z) = (m.disc.x, m.disc.z);
    if m.disc.vx < 0.0 {
        push_trail(m, z * 0.5 + x, -5.0, 180.0, Smoke::Behind);
    } else {
        push_trail(m, x - z * 0.5, 0.0, 0.0, Smoke::Ahead);
    }
    m.disc.settle_timer += 1;
}

/// État `0x7f`, le disque du super qui flotte, crépitant ; après 68 images,
/// il part en trombe (`0x80`) à 50 vers le camp adverse, dans une forte
/// secousse.
pub fn super_hover(m: &mut Match) {
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..6 {
        let green = 1.0 - m.rand_mod(10) as f32 * 0.1;
        let ty = (m.rand_mod(40) as f32 + y) - 20.0;
        let tx = (m.rand_mod(40) as f32 + x) - 20.0;
        m.fx_emit_a(tx, ty, z, [1.0, green, 0.0], 0.0, 0.0, 0.0);
    }
    if m.disc.settle_timer <= 0x43 {
        return;
    }
    m.sounds.push(0x91);
    m.disc.state = 0x80;
    m.disc.settle_timer = m.rand_mod(6);
    let d = &mut m.disc;
    d.vx = if 0.0 < d.vx { -50.0 } else { 50.0 };
    d.vy = 0.0;
    d.vz = 0.0;
    d.gravity = 0.0;
    m.shake_b = 100;
    m.shake_on = true;
    m.shake_a = 4;
    for k in 0..2 {
        let angle = k as f32 * 180.0;
        m.fx_spawn(0x2a, 0, angle, x, y, z, 0.0, 1.0, 0.0, 0.0);
    }
    m.fx_spawn(0x2e, 0, 0.0, 0.0, y, z, 0.0, 1.0, 1.0, 1.0);
    for _ in 0..100 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(10) + 8) as f32);
        let speed = m.rand_mod(40) as f32;
        m.fx_emit_a(x, y, 0.0, [1.0, 1.0, 0.0], speed, vz, angle);
    }
}

/// État `0x80`, le super en trombe : comme le disque de la frappe, mais sa
/// lueur arrière reste derrière lui.
pub fn super_tick(m: &mut Match) {
    m.disc.landing_marker = 1;
    let (x, z) = (m.disc.x, m.disc.z);
    if m.disc.vx < 0.0 {
        push_trail(m, x - z * 0.5, -5.0, 180.0, Smoke::Ahead);
    } else {
        push_trail(m, x - z * 0.5, 0.0, 0.0, Smoke::Ahead);
    }
    m.disc.settle_timer += 1;
}

/// Où part la fumée d'une poussée, autour du disque : en arrière (tirée
/// sous 20 de `x + 10`), ou en avant (tirée sous 20 de `x − 10`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Smoke {
    Behind,
    Ahead,
}

/// La lueur `0x2b` du disque poussé, à `glow_x` et `glow_dy` du disque,
/// tournée de `angle`, et sa fumée, qui part à l'opposé.
fn push_trail(m: &mut Match, glow_x: f32, glow_dy: f32, angle: f32, smoke: Smoke) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x2b, 0, angle, glow_x, y + glow_dy, z, 0.0, 1.0, 0.6, 1.0);
    let speed = (m.rand_mod(18) + 15) as f32;
    let ty = (m.rand_mod(40) as f32 + y) - 20.0;
    let r = m.rand_mod(20) as f32;
    let tx = match smoke {
        Smoke::Behind => (x - r) + 10.0,
        Smoke::Ahead => (r + x) - 10.0,
    };
    let smoke_angle = if angle == 0.0 { 180.0 } else { 0.0 };
    m.fx_emit_b(tx, ty, z, [0.4, 0.4, 1.0], speed, smoke_angle);
}

// ---------------------------------------------------------------------------
// La physique.
// ---------------------------------------------------------------------------

/// Le ricochet sur un mur : 5° de l'horizontale.
const RICOCHET_ANGLE: f32 = 5.0;
const RICOCHET_SPEED: f32 = 14.5;
const RICOCHET_PUSH: f32 = 9.0;

/// État `0x7d`, le tir en biais : il marque aux lignes de but ; contre le
/// mur du haut ou du bas, il ricoche dans un fracas, ses traînées de lancer
/// remplacées par une seule, retournée, et ses lueurs de lancer (`0x21`,
/// `0x29`) tournées vers le rebond.
pub fn steep(m: &mut Match) {
    step(m);
    place_hitbox(m);
    let Some(top) = wall_hit(m) else {
        return;
    };
    m.sounds.push(0x90);
    m.timer += 2;
    ricochet(m, top);
    m.fx.clear(5, SCENE);
    let back = m.disc.vx < 0.0;
    let trail = match (top, back) {
        (false, true) => 175.0,
        (false, false) => 5.0,
        (true, true) => 185.0,
        (true, false) => -5.0,
    };
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(5, 0, trail, x - 400.0, y, 0.0, 0.0, 0.0, 0.0, 0.0);
    bump(m, top);
    crash(m, top);
    let flash = match (top, back) {
        (false, true) => 5.0,
        (false, false) => 175.0,
        (true, true) => -5.0,
        (true, false) => 185.0,
    };
    m.fx_spawn(0x2a, 0, flash, x, y, z, 0.0, 1.0, 0.8, 0.1);
    mirror_trails(m);
    let glow = match (top, back) {
        (false, true) => 185.0,
        (false, false) => -5.0,
        (true, true) => 175.0,
        (true, false) => 5.0,
    };
    for kind in [0x21, 0x29] {
        if let Some(e) = m.fx.each_mut(kind, SCENE).next() {
            e.angle = glow;
        }
    }
}

/// État `0x7e`, le disque de la frappe : il accélère de 10 % par image en
/// remontant vers 50 de haut, et rebondit en silence sur les murs.
pub fn strike_push(m: &mut Match) {
    step(m);
    let d = &mut m.disc;
    d.vx *= 1.1;
    if d.z != -50.0 {
        let z = d.z as i32;
        d.z = if d.z < -50.0 { z + 2 } else { z - 2 } as f32;
    }
    place_hitbox(m);
    let Some(top) = wall_hit(m) else {
        return;
    };
    m.timer += 2;
    m.disc.vy = -m.disc.vy;
    bump(m, top);
    crash(m, top);
}

/// État `0x7f`, le disque du super qui flotte, tenu dans le court.
pub fn super_float(m: &mut Match) {
    fly(m);
    place_hitbox(m);
    fence(m);
    m.disc.vz -= m.disc.gravity;
}

/// État `0x80`, le super en trombe : il freine de 4 % par image et ricoche
/// en silence sur les murs.
pub fn super_rush(m: &mut Match) {
    step(m);
    m.disc.vx *= 0.96;
    place_hitbox(m);
    let Some(top) = wall_hit(m) else {
        return;
    };
    m.timer += 2;
    ricochet(m, top);
    let trail = if top { -5.0 } else { 5.0 };
    let (x, y) = (m.disc.x, m.disc.y);
    m.fx_spawn(5, 0, trail, x - 400.0, y, 0.0, 0.0, 0.0, 0.0, 0.0);
    bump(m, top);
    crash(m, top);
    mirror_trails(m);
}

/// Les bords d'un ricochet : les lignes de but marquent ; un mur touché
/// ramène le disque à son bord et rend `Some(top)` (vrai pour le mur du
/// haut).
fn wall_hit(m: &mut Match) -> Option<bool> {
    goal_line(m)?;
    let d = &mut m.disc;
    if d.y - 10.0 <= m.court_top {
        d.y = m.court_top + 10.0 + 1.0;
        Some(true)
    } else if m.court_bottom <= d.y + 16.0 {
        d.y = (m.court_bottom - 16.0) - 1.0;
        Some(false)
    } else {
        None
    }
}

/// Le disque repart du mur à 5° de l'horizontale, à 14,5, dans le même sens
/// en x.
fn ricochet(m: &mut Match, top: bool) {
    let (vx, vy) = polar(RICOCHET_ANGLE, RICOCHET_SPEED);
    let (mx, my) = polar(RICOCHET_ANGLE, RICOCHET_PUSH);
    let d = &mut m.disc;
    let s = if d.vx < 0.0 { -1.0 } else { 1.0 };
    let away = if top { 1.0 } else { -1.0 };
    d.vx = vx * s;
    d.momentum[0] = mx * s;
    d.vy = vy * away;
    d.momentum[1] = my * away;
    d.momentum[2] = 10.0;
}

/// Le mur touché tremble.
fn bump(m: &mut Match, top: bool) {
    if top {
        m.bump_top = 10;
    } else {
        m.bump_bottom = 10;
    }
}

/// Le fracas contre un mur : étincelles, éclat du mur, flammes et éclats.
fn crash(m: &mut Match, top: bool) {
    wall_sparks(m, if top { 0.0 } else { 180.0 }, 180, 5, 10);
    wall_dent(m, top);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..2 {
        let angle = m.rand_mod(180) as f32 - 90.0;
        m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        m.fx_spawn(0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
}
