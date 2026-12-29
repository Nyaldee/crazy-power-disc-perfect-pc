//! Les états du disque propres à la sorte 7, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! Le zigzag (`0x89`) oscille en racle-murs. Le tir en l'air (`0x8a`) flotte
//! à mi-hauteur et rebondit sur les murs. Le super (`0x9c`) saute par éclairs
//! d'un bord à l'autre, et ne se touche qu'à l'arrêt, entre deux bonds. La
//! comète (`0x9e`) est hors d'atteinte jusqu'au sol, où elle ouvre une zone
//! interdite ([`crate::engine::obstacles::Kind::Zone`]).

use crate::engine::Match;
use crate::engine::disc_brain::{
    fly, goal_line, keep_in_court, mirror_trails, place_hitbox, place_item, step, wall_sparks,
};
use crate::engine::effects::SCENE;
use crate::engine::kind5::disc::{around, held_by_walls, scrape};
use crate::engine::math::{self, polar};
use crate::engine::obstacles::Obstacle;

/// L'orange du sillage, commun au zigzag et au tir en l'air.
const EMBER: [f32; 3] = [0.8, 0.4, 0.0];

/// Le cap du disque.
fn heading(m: &Match) -> f32 {
    let d = &m.disc;
    math::angle_to(d.x, d.y, d.x + d.vx, d.y + d.vy)
}

/// La lueur `0x21` et les traînées de lancer prennent le cap `angle`.
fn turn_escort(m: &mut Match, angle: f32) {
    for kind in [0x21, 5] {
        for e in m.fx.each_mut(kind, SCENE) {
            e.angle = angle;
        }
    }
}

/// Une braise qui remonte le sillage.
fn ember(m: &mut Match, angle: f32) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let speed = m.rand_mod(10) as f32 + 5.0;
    let ty = around(m, y, 40);
    let tx = around(m, x, 40);
    m.fx_emit_b(tx, ty, z, EMBER, speed, angle + 180.0);
}

/// Une secousse de l'écran.
fn shake(m: &mut Match, strength: i32, frames: i32) {
    m.shake_b = strength;
    m.shake_on = true;
    m.shake_a = frames;
}

// ---------------------------------------------------------------------------
// Les transitions.
// ---------------------------------------------------------------------------

/// État `0x89`, le zigzag : deux paires de lames ouvertes à 60° de son cap,
/// et des étincelles.
pub fn zigzag_tick(m: &mut Match) {
    let a = heading(m);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let (dx, dy) = polar(a, 20.0);
    for _ in 0..2 {
        for angle in [a - 60.0, a + 60.0] {
            m.fx_spawn(0x3d, 0, angle, x + dx, y + dy, z, 0.0, 1.0, 0.5, 0.4);
        }
    }
    for _ in 0..3 {
        let angle = around(m, a, 20);
        let speed = -(m.rand_mod(20) as f32) - 10.0;
        let ty = around(m, y, 40);
        let tx = around(m, x, 40);
        m.fx_emit_a(tx, ty, z, [1.0, 0.3, 0.2], speed, -6.0, angle);
        ember(m, a);
    }
    turn_escort(m, a);
    m.disc.landing_marker = 0;
    m.disc.settle_timer += 1;
}

/// État `0x8a`, le tir en l'air : une flamme une image sur deux, et des
/// braises.
pub fn air_shot_tick(m: &mut Match) {
    let a = heading(m);
    if m.disc.settle_timer % 2 == 0 {
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        m.fx_spawn(0x2b, 0, a, x, y, z, 0.0, 1.0, 0.6, 0.4);
    }
    for _ in 0..3 {
        ember(m, a);
    }
    turn_escort(m, a);
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
}

/// État `0x9c`, le super : un bond de quatre images, puis l'arrêt, le tout en
/// vingt images au début (moins `field_10`, qui en gagne une par bond).
pub fn super_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    if m.disc.settle_timer == 0 {
        leap(m);
    }
    let d = &mut m.disc;
    if d.settle_timer == 4 {
        d.vx = 0.0;
        d.vy = 0.0;
        if d.field_10 <= 14.0 {
            d.field_10 += 1.0;
        }
        if d.field_58 < 40.0 {
            d.field_58 += 3.0;
        }
    }
    d.settle_timer += 1;
    if 20.0 <= d.settle_timer as f32 + d.field_10 {
        d.settle_timer = 0;
    }
}

/// Un bond du super, à 45 par image, vers le bas ou le haut (au hasard, sauf
/// à moins de 45 d'un mur) : presque à la verticale d'abord, puis de plus en
/// plus vers l'arrière de celui qu'il vise (`field_58`, en degrés).
fn leap(m: &mut Match) {
    m.sounds.push(0x1f7);
    shake(m, 6, 5);
    let y = m.disc.y;
    let down = if y <= m.court_top + 45.0 {
        true
    } else if m.court_bottom - 45.0 < y {
        false
    } else {
        m.rand_mod(2) == 0
    };
    // L'élan dit vers quel camp il va.
    let lean = if m.disc.momentum[0] < 0.0 { m.disc.field_58 } else { -m.disc.field_58 };
    let base = if down { 90.0 + lean } else { 270.0 - lean };
    let angle = around(m, base, 40);
    m.disc.spin_angle = angle;
    (m.disc.vx, m.disc.vy) = polar(angle, 45.0);
    let a = heading(m);
    leap_flash(m, a);
}

/// Les éclats d'un bond du super, dans son cap `a`.
fn leap_flash(m: &mut Match, a: f32) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x2e, 0, a, x, y, z, f32::from_bits(5), 0.7, 1.0, 0.3);
    m.fx_spawn(0x2a, 0, a, x, y, z, 0.0, 1.0, 0.5, 0.1);
    m.fx_spawn(0x15, 0, 24.0, x, y, z, 0.0, 1.0, 0.5, 0.1);
    m.fx_spawn(0x13, 0, a, x, y, z, 0.0, 1.0, 0.3, 0.1);
    m.fx_spawn(0xa, 0, a, x, y, z, 0.0, 1.0, 0.3, 0.1);
    let angle = m.rand_mod(360) as f32;
    m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.1);
    // Le jeu ajoute 120 degrés à un angle déjà en radians.
    let rad = a * math::DEG2RAD;
    for (toward, reach) in [(rad, 30.0), (rad + 120.0, 20.0), (rad - 120.0, 20.0)] {
        let tx = (math::cos(toward) * reach + f64::from(x)) as f32;
        let ty = (math::sin(toward) * reach + f64::from(y)) as f32;
        m.fx_spawn(0x42, 0, a, tx, ty, z, f32::from_bits(0x14), 1.0, 0.5, 0.1);
    }
    for spread in [70.0, 35.0, -70.0, -35.0] {
        m.fx_spawn(0x24, 0, a + spread, x, y + 100.0, z - 100.0, 0.0, 1.0, 0.7, 0.1);
    }
    for _ in 0..0x14 {
        let angle = f32::from(m.rng.next_u15() & 0x3c) + a + 150.0;
        let speed = m.rand_mod(40) as f32;
        m.fx_emit_b(x, y, z, [0.7, 1.0, 0.1], speed, angle);
    }
}

/// État `0x9e`, la comète : son sillage suit sa course vue de côté ; au sol,
/// elle ouvre la zone interdite.
pub fn comet_tick(m: &mut Match) {
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
    let d = &m.disc;
    let (x, y, z) = (d.x, d.y, d.z);
    let a = math::angle_to(x, z, x + d.vx, z - d.vz);
    for _ in 0..4 {
        let speed = m.rand_mod(20) as f32;
        let ty = around(m, y, 60);
        let tx = around(m, x, 60);
        m.fx_emit_b(tx, ty, z, [1.0, 0.6, 0.6], speed, a + 180.0);
    }
    m.fx_spawn(0x13, 0, a + 180.0, x, y - 100.0, z + 100.0, 0.0, 1.0, 0.8, 0.6);
    let ty = around(m, y, 60);
    let tx = around(m, x, 60);
    let angle = around(m, a, 40);
    m.fx_spawn(0x24, 0, angle, tx, ty, z, 0.0, 1.0, 0.8, 0.6);
    if m.rand_mod(10) == 0 {
        m.fx_spawn(0x2a, 0, a, x, y, z, 0.0, 1.0, 0.4, 0.8);
    }
    if 0.0 <= z {
        comet_impact(m);
    }
}

/// L'impact de la comète : le disque rebondit (`0x15`), et la zone interdite
/// s'ouvre au milieu du camp, dans une pluie de débris.
fn comet_impact(m: &mut Match) {
    m.sounds.push(0x1f8);
    let d = &mut m.disc;
    d.landing_marker = 0;
    d.z = -10.0;
    d.state = 0x15;
    d.vx *= 0.2;
    d.vy *= 0.2;
    d.vz = 9.0;
    d.gravity = 0.5;
    shake(m, 0x10, 0xf);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let zone = Obstacle::zone(m, m.center_x < x);
    m.obstacles.push(zone);
    for _ in 0..2 {
        m.fx_spawn(0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(180) as f32 - 90.0;
        m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
    }
    m.fx_spawn(0x15, 0, 30.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    m.fx_spawn(0x15, 0, 29.0, x, y, z, 0.0, 0.6, 0.8, 1.0);
    m.fx_spawn(0x15, 0, 28.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    m.fx_spawn(0x2a, 0, 90.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    for _ in 0..12 {
        place_item(m, |m| {
            let vx = m.rand_mod(8) as f32 - 4.0;
            let vy = m.rand_mod(8) as f32 - 4.0;
            let vz = -(m.rand_mod(12) as f32) - 4.0;
            ([zone.x, zone.y], [vx, vy, vz])
        });
    }
    for _ in 0..100 {
        let speed = m.rand_mod(40) as f32 + 2.0;
        let (tx, ty) = zone.anywhere(m);
        m.fx_emit_b(tx, ty, 0.0, [0.5, 0.5, 1.0], speed, 270.0);
        let vz = -((m.rand_mod(20) + 4) as f32);
        let (tx, ty) = zone.anywhere(m);
        m.fx_emit_a(tx, ty, 0.0, [0.5, 0.5, 0.0], 0.0, vz, 0.0);
    }
}

// ---------------------------------------------------------------------------
// La physique.
// ---------------------------------------------------------------------------

/// État `0x89`, le zigzag : sa vitesse en y suit le sinus d'un angle qui
/// tourne ; il racle les murs sans rebondir.
pub fn zigzag(m: &mut Match) {
    let d = &mut m.disc;
    d.spin_angle += d.spin_rate;
    d.vy = polar(d.spin_angle, d.spin_speed).1;
    step(m);
    place_hitbox(m);
    if held_by_walls(m) {
        scrape(m);
    }
}

/// La hauteur où flotte le tir en l'air.
const FLOAT: f32 = -60.0;

/// État `0x8a`, le tir en l'air : il flotte autour de 60 de hauteur, et
/// rebondit sur les murs, ses éclats dans le cap d'avant le rebond.
pub fn air_shot(m: &mut Match) {
    let a = heading(m);
    step(m);
    let d = &mut m.disc;
    if d.z <= FLOAT {
        d.z += 1.5;
    }
    if FLOAT <= d.z {
        d.z -= 1.5;
    }
    place_hitbox(m);
    if goal_line(m).is_none() {
        return;
    }
    let top = m.disc.y - 10.0 <= m.court_top;
    if !top && m.disc.y + 16.0 < m.court_bottom {
        return;
    }
    m.sounds.push(0xe6);
    m.sounds.push(0x1f6);
    let d = &mut m.disc;
    d.momentum[1] = -d.momentum[1];
    d.vy = -d.vy;
    if top {
        d.y = m.court_top + 10.0 + 1.0;
        m.bump_top = 10;
        wall_sparks(m, 0.0, 180, 5, 10);
    } else {
        d.y = (m.court_bottom - 16.0) - 1.0;
        m.bump_bottom = 10;
        wall_sparks(m, 180.0, 180, 5, 10);
    }
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(4, 0, a, x, y, z, 0.0, 0.0, 0.0, 0.0);
    m.fx_spawn(0x2a, 0, a, x, y, z, 0.0, 1.0, 0.4, 0.2);
    mirror_trails(m);
}

/// État `0x9c`, le super : à l'arrêt, sa hitbox n'a que 5 de côté ; en plein
/// bond, il n'en a pas.
pub fn super_leap(m: &mut Match) {
    step(m);
    let d = &mut m.disc;
    d.hitbox = if d.vx == 0.0 && d.vy == 0.0 {
        let (x, y) = (d.x as i32, d.y as i32);
        [x - 5, y - 5, x + 5, y + 5]
    } else {
        [0; 4]
    };
    if held_by_walls(m) {
        m.disc.vy = 0.0;
    }
}

/// État `0x9e`, la comète : hors d'atteinte, tenue dans le court.
pub fn comet(m: &mut Match) {
    fly(m);
    m.disc.vz -= m.disc.gravity;
    keep_in_court(m);
    m.disc.hitbox = [0; 4];
}
