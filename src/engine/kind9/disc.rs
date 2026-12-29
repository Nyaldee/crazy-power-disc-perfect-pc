//! Les états du disque propres à la sorte 9, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! Le tir qui revient (`0x8e`) part en arrière et accélère vers le but, comme
//! le mur (`0x92`), dont les lames couvrent à l'écran toute la hauteur du
//! court. La boucle (`0x8f`)
//! monte en cloche, puis s'enroule en montant et se pose (`0x90`). Le disque
//! frappé du pied (`0x91`) s'écrase au sol, et en repart (`0x9b`) quatre fois
//! plus vite.

use crate::engine::Match;
use crate::engine::disc_brain::{dust, fly, goal_line, place_hitbox, spawn_item, step};
use crate::engine::kind5::disc::{around, turn_trails, wind};
use crate::engine::kind8::disc::{any_angle, heading, place};
use crate::engine::math::{self, polar};

/// Une secousse de l'écran, de force `strength`, `frames` images.
pub(super) fn shake(m: &mut Match, strength: i32, frames: i32) {
    m.shake_b = strength;
    m.shake_on = true;
    m.shake_a = frames;
}

/// La couleur des flammes de la boucle.
const FLAME: [f32; 3] = [1.0, 0.6, 0.3];

// ---------------------------------------------------------------------------
// Les transitions.
// ---------------------------------------------------------------------------

/// État `0x8e`, le tir qui revient : ses étincelles et ses fumées s'ouvrent
/// derrière lui.
pub fn returning_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    let [x, y, z] = place(m);
    let leftward = m.disc.momentum[0] < 0.0;
    let speed = m.rand_mod(20) as f32 + 10.0;
    let ty = (m.rand_mod(30) as f32 + y) - 15.0;
    m.fx_emit_b(x, ty, z, [0.4, 1.0, 0.4], speed, if leftward { 0.0 } else { 180.0 });
    if m.rand_mod(10) == 0 {
        m.fx_spawn(0x2a, 0, if leftward { 180.0 } else { 0.0 }, x, y, z, 0.0, 1.0, 0.0, 0.0);
    }
    if m.disc.settle_timer % 4 == 0 {
        for angle in if leftward { [150.0, 210.0] } else { [30.0, -30.0] } {
            // Du même côté dans les deux sens.
            m.fx_spawn(0x24, 0, angle, x + 30.0, y, z, 0.0, 1.0, 0.6, 0.2);
        }
    }
    m.disc.settle_timer += 1;
}

/// État `0x8f`, la boucle en cloche : à sa cinquantième image, elle prend feu
/// et s'enroule (`0x90`).
pub fn loop_tick(m: &mut Match) {
    m.camera_stays = true;
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
    if m.disc.settle_timer != 0x32 {
        return;
    }
    let [x, y, z] = place(m);
    m.sounds.push(0x236);
    m.fx_spawn(0x40, 0, 0.0, x, y, z, 0.0, 0.8, 0.8, 1.0);
    m.fx_spawn(0x40, 0, 90.0, x, y, z, f32::from_bits(1), 0.8, 0.8, 1.0);
    m.fx_spawn(0x29, 0, 90.0, x, y, z, f32::from_bits(1), 1.0, 1.0, 1.0);
    shake(m, 10, 5);
    let angle = heading(m);
    let [r, g, b] = FLAME;
    for _ in 0..2 {
        let turn = any_angle(m) - 180.0;
        m.fx_spawn(0xc, 0, turn, x, y, z, 0.0, r, g, b);
    }
    m.fx_spawn(0x13, 0, angle, x, y, z, 0.0, r, g, b);
    m.fx_spawn(0x21, 0, angle, x, y, z, 0.0, 1.0, 1.0, 1.0);
    m.fx_spawn(0x2a, 0, angle, x, y, z, 0.0, 1.0, 0.8, 0.6);
    let d = &mut m.disc;
    d.state = 0x90;
    d.settle_timer = 0;
    d.spin_angle = angle;
    d.spin_speed = 15.0;
    (d.vx, d.vy) = polar(angle, d.spin_speed);
    // Le temps que C a été tenu la fait monter plus vite.
    d.vz = -(6.0 * d.field_10);
    d.gravity = 0.0;
    let (mx, my) = polar(angle, 2.0 * d.spin_rate);
    d.momentum = [mx, my, 2.0];
    d.field_58 = 2.0;
}

/// État `0x90`, la boucle qui s'enroule : ses flammes, au sol sous elle.
pub fn coil_tick(m: &mut Match) {
    m.camera_stays = true;
    m.disc.landing_marker = 1;
    let [x, y, _] = place(m);
    let speed = m.rand_mod(40) as f32 + 10.0;
    m.fx_emit_b(x, y, 0.0, [1.0, 0.0, 0.0], speed, 270.0);
    if m.disc.settle_timer % 2 == 0 {
        m.fx_spawn(0x2b, 0, 90.0, x, y, 0.0, 0.0, 1.0, 0.1, 0.1);
        // La colonne prend la réserve du joueur 0, quel que soit le lanceur.
        m.fx_emit(0x32, 0, 270.0, x, y, 0.0, f32::from_bits(0x1e), 1.0, 0.2, 0.8);
    }
    m.disc.settle_timer += 1;
}

/// État `0x91`, le disque frappé du pied, en chute.
pub fn kicked_tick(m: &mut Match) {
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
}

/// État `0x92`, le mur : des étincelles et des lames sur toute la hauteur du
/// court.
pub fn wall_tick(m: &mut Match) {
    m.disc.settle_timer += 1;
    let [x, _, z] = place(m);
    let (top, height) = (m.court_top, (m.court_bottom - m.court_top) as i32);
    let leftward = m.disc.vx <= 0.0;
    for _ in 0..3 {
        let spread = m.rand_mod(40) as f32;
        let speed = m.rand_mod(40) as f32 + 20.0;
        let y = (m.rand_mod(height) as f32 + top) - 60.0;
        m.fx_emit_b(x, y, z, [1.0, 0.4, 0.2], speed, if leftward { -spread } else { spread + 180.0 });
    }
    let y = m.rand_mod(height) as f32 + top;
    m.fx_spawn(0x3e, 0, if leftward { -360.0 } else { 180.0 }, x, y, z, 0.0, 0.7, 0.1, 1.0);
}

/// État `0x9b`, le disque qui rejaillit du sol : ses éclats et ses fumées.
pub fn rebound_tick(m: &mut Match) {
    let [x, y, z] = place(m);
    let d = &m.disc;
    let climb = math::angle_to(x, z, x + d.vx, z - d.vz);
    let settle = d.settle_timer;
    if settle % 2 == 0 {
        let angle = any_angle(m);
        m.fx_spawn(0x1c, 0, angle, x, y - 100.0, z + 100.0, 0.0, 0.5, 0.5, 0.5);
        let angle = any_angle(m);
        m.fx_spawn(0x13, 0, angle, x, y - 150.0, z + 150.0, 0.0, 1.0, 0.4, 0.1);
    }
    if settle % 4 == 0 {
        m.fx_spawn(0xf, 0, 15.0, x, y, 0.0, 0.0, 0.9, 0.7, 0.5);
        let ty = around(m, y, 40);
        m.fx_spawn(0x42, 0, climb, x, ty, z, f32::from_bits(0x14), 1.0, 0.7, 0.3);
    }
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
}

// ---------------------------------------------------------------------------
// La physique.
// ---------------------------------------------------------------------------

/// États `0x8e` et `0x92`, le tir qui revient et le mur : ils accélèrent de
/// `field_58` par image, et ricochent sur les murs sans étincelles. La
/// boîte du mur n'a qu'un pixel de rayon.
pub fn rush(m: &mut Match) {
    step(m);
    m.disc.vx += m.disc.field_58;
    place_hitbox(m);
    let d = &mut m.disc;
    if d.state == 0x92 {
        let (x, y) = (d.x as i32, d.y as i32);
        d.hitbox = [x - 1, y - 1, x + 1, y + 1];
    }
    if goal_line(m).is_none() {
        return;
    }
    let d = &mut m.disc;
    if d.y - 10.0 <= m.court_top {
        d.y = m.court_top + 10.0 + 1.0;
        m.bump_top = 10;
    } else if m.court_bottom <= d.y + 16.0 {
        d.y = (m.court_bottom - 16.0) - 1.0;
        m.bump_bottom = 10;
    } else {
        return;
    }
    d.momentum[1] = -d.momentum[1];
    d.vy = -d.vy;
    m.sounds.push(0xe6);
}

/// État `0x90`, la boucle : elle s'enroule, tenue dans le court sans marquer,
/// et se pose au sol.
pub fn coil(m: &mut Match) {
    wind(m);
    fly(m);
    let d = &mut m.disc;
    (d.momentum[0], d.momentum[1]) = polar(d.spin_angle, d.field_58);
    turn_trails(m);
    place_hitbox(m);
    let (left, right, top, bottom) = (m.court_left, m.court_right, m.court_top, m.court_bottom);
    let d = &mut m.disc;
    if d.x < left {
        d.x = left;
    } else if right < d.x {
        d.x = right;
    } else if d.y - 10.0 < top {
        d.y = top + 10.0;
    } else if bottom < d.y + 16.0 {
        d.y = bottom - 16.0;
    }
    if 0.0 <= d.z {
        d.settle_timer = 0;
        d.landing_marker = 0;
        d.z = 0.0;
        d.state = 0x16;
        (d.vx, d.vy, d.vz) = (0.0, 0.0, 0.0);
        dust(m);
    }
}

/// État `0x91`, le disque frappé du pied : il plonge au sol, où il
/// rejaillit. Il ne marque pas à gauche.
pub fn kicked(m: &mut Match) {
    fly(m);
    if m.disc.x <= m.court_left {
        m.disc.x = m.court_left + 1.0;
    }
    if goal_line(m).is_some() {
        let d = &mut m.disc;
        if d.y - 10.0 <= m.court_top {
            d.y = m.court_top + 10.0 + 1.0;
        } else if m.court_bottom <= d.y + 16.0 {
            d.y = (m.court_bottom - 16.0) - 1.0;
        }
    }
    place_hitbox(m);
    if m.disc.z <= 0.0 {
        return;
    }
    m.sounds.push(0x237);
    let d = &mut m.disc;
    d.state = 0x9b;
    d.z = 0.0;
    d.vx *= 4.0;
    d.vy *= 0.8;
    d.vz = 11.5;
    m.timer += 4;
    shake(m, 5, 6);
    let [x, y, z] = place(m);
    for (kind, size, [r, g, b]) in [
        (0x15, 30.0, [1.0; 3]),
        (0x15, 30.0, [1.0; 3]),
        (0xf, 40.0, [1.0, 0.8, 0.3]),
        (0xf, 50.0, [1.0, 0.8, 0.3]),
        (0xf, 0.0, [1.0, 0.8, 0.6]),
    ] {
        m.fx_spawn(kind, 0, size, x, y, z, 0.0, r, g, b);
    }
    for _ in 0..10 {
        spawn_item(m, (x, y), [0, 0], 4, 12, 4.0);
    }
}
