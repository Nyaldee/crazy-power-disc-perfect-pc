//! Ce que la sorte 6 ajoute au lâcher de ses lancers
//! ([`crate::engine::fighter::Throws::release`]) : la secousse, la gerbe,
//! les flammes de bouche, et le recul du canon.

use super::specials::{FIRE, Fan, muzzle_flash, spray};
use crate::engine::Match;
use crate::engine::fighter::{Aim, Release, Tilt, fx, side};
use crate::engine::math::polar;

/// Le lâcher d'un lancer.
pub fn release(m: &mut Match, j: usize, release: Release) {
    m.shake_b = 6;
    m.shake_on = true;
    m.shake_a = 6;
    match release {
        Release::Charged(aim) => {
            muzzle_flash(m, j);
            charged(m, j, aim);
        }
        Release::High => {
            muzzle_flash(m, j);
            high(m, j);
        }
        Release::Curve { up } => {
            muzzle_flash(m, j);
            curve(m, j, up);
        }
        Release::Snap(tilt) => snap(m, j, tilt),
    }
}

/// `angle` pour le joueur 0, le même en miroir pour le joueur 1.
fn mirrored(j: usize, angle: f32) -> f32 {
    if j == 0 { angle } else { 180.0 - angle }
}

/// Les deux fumées qui sortent haut au-dessus d'elle, dans un cône de 40°
/// autour de `heading`, à `at` d'elle.
fn plumes(m: &mut Match, j: usize, heading: f32, at: [f32; 2]) {
    let p = &m.players[j];
    let (x, y, z) = (p.x + at[0] * side(j), p.y + at[1], p.z + 120.0);
    for _ in 0..2 {
        let angle = m.rand_mod(40) as f32 + heading - 20.0;
        fx(m, j, 0x14, 0, angle, x, y, z, 0.0, 1.0, 0.6, 0.0);
    }
}

/// La flamme de bouche, à `at` d'elle.
fn flame(m: &mut Match, j: usize, heading: f32, at: [f32; 2]) {
    let p = &m.players[j];
    let (x, y, z) = (p.x + at[0] * side(j), p.y + at[1], p.z);
    fx(m, j, 7, 0, heading, x, y, z, 0.0, 0.0, 0.0, 0.0);
}

/// Le recul, à l'opposé d'un tir d'angle `angle` (vers l'avant, positif vers
/// le bas).
fn recoil(m: &mut Match, j: usize, angle: f32, speed: f32) {
    let (vx, vy) = polar(angle, speed);
    let p = &mut m.players[j];
    p.vx = -vx * side(j);
    p.vy = -vy;
}

/// Le lancer chargé.
fn charged(m: &mut Match, j: usize, aim: Aim) {
    // Le cap des étincelles et leur place ; le cap des fumées, leur place et
    // celle de la flamme ; l'angle du tir.
    let (heading, sparks, smoke, flash, shot) = match aim {
        Aim::ForwardUp => (0.0, [80.0, -30.0], [90.0, -150.0], [40.0, -30.0], -15.0),
        Aim::ForwardDown => (0.0, [80.0, -30.0], [90.0, -150.0], [40.0, -30.0], 15.0),
        Aim::Straight => (0.0, [80.0, -30.0], [90.0, -150.0], [40.0, -30.0], 0.0),
        Aim::Up => (-45.0, [25.0, -40.0], [50.0, -200.0], [25.0, -40.0], -45.0),
        Aim::Down => (45.0, [25.0, 10.0], [50.0, -80.0], [25.0, 10.0], 45.0),
    };
    let (x, y) = (m.players[j].x, m.players[j].y);
    let fan = Fan {
        count: 30,
        angle: (90, m.flair_angle(j, heading) - 45.0),
        lift: (3, 3.0),
        sinks: false,
        speed: 20,
    };
    spray(m, [x + sparks[0] * m.flair_side(j), y + sparks[1], 0.0], FIRE, fan);
    plumes(m, j, mirrored(j, heading), smoke);
    flame(m, j, flame_heading(j, heading), flash);
    recoil(m, j, shot, 14.0);
}

/// Le cap de la flamme, à l'opposé du tir : le jeu l'écrit entre −45° et
/// 225°.
fn flame_heading(j: usize, heading: f32) -> f32 {
    if j == 0 { 180.0 + heading } else { -heading }
}

/// Le lob tendu : elle ne recule pas.
fn high(m: &mut Match, j: usize) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    let heading = mirrored(j, -45.0);
    let fan = Fan {
        count: 30,
        angle: (40, heading - 20.0),
        lift: (3, 3.0),
        sinks: false,
        speed: 30,
    };
    spray(m, [x + 25.0 * side(j), y, -40.0], FIRE, fan);
    plumes(m, j, heading, [70.0, -220.0]);
    flame(m, j, flame_heading(j, -45.0), [45.0, -60.0]);
}

/// La courbe : trois éclairs en éventail.
fn curve(m: &mut Match, j: usize, up: bool) {
    let s = side(j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    for i in 0..3 {
        let i = i as f32;
        let angle = match (j, up) {
            (0, true) => 50.0 * i + 101.0,
            (0, false) => 50.0 * i + 60.0,
            (_, true) => -100.0 - 50.0 * i,
            (_, false) => 50.0 * i - 61.0,
        };
        let dy = match (j, up) {
            (_, true) => 40.0 * i - 60.0,
            (0, false) => -60.0 - 20.0 * i,
            (_, false) => -40.0 - 20.0 * i,
        };
        let ex = x + (80.0 - 10.0 * i) * s;
        fx(m, j, 0x33, 0, angle, ex, y + dy, z, 0.0, 1.0, 0.8, 0.2);
    }
    let (heading, dy) = if up { (170.0, -40.0) } else { (190.0, 20.0) };
    flame(m, j, mirrored(j, heading), [35.0, dy]);
    recoil(m, j, 0.0, 14.0);
}

/// La relance A : la gerbe s'enfonce, et les éclats suivent la hauteur.
fn snap(m: &mut Match, j: usize, tilt: Tilt) {
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    dive_spray(m, [x + 25.0 * m.flair_side(j), y, z], m.flair_angle(j, 0.0));
    air_plumes(m, j, 135.0);
    air_flame(m, j);
    let angle = match tilt {
        Tilt::Up => -10.0,
        Tilt::Down => 10.0,
        Tilt::Straight => 0.0,
    };
    recoil(m, j, angle, 6.0);
    m.players[j].speed = 3.0;
}

/// La gerbe d'un tir en l'air, qui s'enfonce, autour de `heading`.
pub(super) fn dive_spray(m: &mut Match, at: [f32; 3], heading: f32) {
    let fan = Fan {
        count: 30,
        angle: (40, heading - 20.0),
        lift: (30, 3.0),
        sinks: true,
        speed: 30,
    };
    spray(m, at, FIRE, fan);
}

/// Les deux fumées d'un tir en l'air, vers le bas : autour de 30° pour le
/// joueur 0, de `p1_heading` pour le joueur 1.
pub(super) fn air_plumes(m: &mut Match, j: usize, p1_heading: f32) {
    let s = side(j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let lean = z * 0.005;
    let heading = if j == 0 { 30.0 } else { p1_heading };
    for _ in 0..2 {
        let angle = m.rand_mod(40) as f32 + heading - 20.0;
        let (px, py) = (x + (70.0 - lean) * s, y - 130.0 - lean);
        fx(m, j, 0x14, 0, angle, px, py, z + 120.0, 0.0, 1.0, 0.6, 0.0);
    }
}

/// La flamme d'un tir en l'air.
pub(super) fn air_flame(m: &mut Match, j: usize) {
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let lean = z * 0.005;
    let heading = if j == 0 { 210.0 } else { -30.0 };
    let px = x + (55.0 - lean) * side(j);
    fx(m, j, 7, 0, heading, px, y - 20.0 - lean, z, 0.0, 0.0, 0.0, 0.0);
}
