//! La physique des coups de jet (cas de `FUN_005457d0` et `FUN_0055d1c0`).

use crate::engine::Match;
use crate::engine::fighter::physics::{
    box_left, box_right, fall, landing_dust, landing_fall, position_clamp, step,
};
use crate::engine::fighter::side;

/// Les états de coup de jet ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        // Les retombées des coups spéciaux, sans réception de disque.
        0x96 | 0x97 => landing_fall(m, j),
        // L'élan de la frappe : un pas en arrière, puis deux élans en avant.
        // Le joueur 1 fait son premier pas vers l'avant, et reste tenu des
        // deux côtés de son camp, le joueur 0 du seul côté du filet.
        100 | 0x65 => {
            let s = side(j);
            let p = &mut m.players[j];
            if p.substate < 3 {
                p.x -= 1.0;
            } else if p.substate < 6 {
                p.x += 2.0 * s;
            } else if p.substate < 8 {
                p.x += 25.0 * s;
            }
            if j == 0 {
                box_right(m, j, true);
            } else {
                box_left(m, j, false);
                box_right(m, j, false);
            }
        }
        // La frappe en l'air : un nouvel élan (à la 8e image pour le joueur
        // 0, à la 9e pour le joueur 1).
        0x6e | 0x6f => {
            let kick = if j == 0 { 7 } else { 8 };
            if m.players[j].substate == kick {
                m.players[j].speed = 10.0;
            }
            step(m, j);
            position_clamp(m, j);
            if fall(m, j) {
                m.players[j].state = 10;
                landing_dust(m, j);
            }
        }
        0x8c | 0x8f => {
            let s = side(j);
            let p = &mut m.players[j];
            if p.substate == 0xc {
                p.x += 10.0 * s;
            }
            if p.substate < 0x1a {
                p.x += 0.5 * s;
            }
            position_clamp(m, j);
        }
        0x8e => rising_strike(m, j),
        _ => return false,
    }
    true
}

/// La frappe du `↓↑C` : à la 7e image, le disque reprend au-dessus du
/// joueur ; à la 8e, il part droit sur l'adversaire, d'autant plus vite que
/// la charge (les appuis sur A) est forte. Il pèse 20 lancé par le joueur 0,
/// 30 par le joueur 1.
fn rising_strike(m: &mut Match, j: usize) {
    let s = side(j);
    let substate = m.players[j].substate;
    if substate == 6 {
        m.freeze += 0x1e;
        let p = &mut m.players[j];
        p.x += 20.0 * s;
        let (x, y) = (p.x, p.y);
        let d = &mut m.disc;
        d.x = x + 30.0 * s;
        d.y = y - 45.0;
        d.z = -10.0;
        d.state = 0x65;
        d.vx = 0.0;
        d.vy = 0.0;
        d.vz = 0.0;
        m.shake_b = 0x3c;
        m.shake_on = true;
        m.shake_a = 0x14;
        m.reset_disc_trail();
        m.disc_trail_length = 0x14;
        m.disc_trail_step = 1;
    }
    if substate == 7 {
        m.players[j].x += 50.0 * s;
        let target = (m.players[1 - j].x, m.players[1 - j].y);
        let d = &mut m.disc;
        let (dx, dy) = (d.x - target.0, d.y - target.1);
        let dist = f64::from(dy * dy + dx * dx).sqrt() as f32;
        let (ux, uy) = (-dx / dist, -dy / dist);
        let force = 5.0 + m.players[j].facing_scale;
        d.vx = force * ux;
        d.vy = force * uy;
        d.vz = 0.0;
        let weight = if j == 0 { 20.0 } else { 30.0 };
        d.momentum = [ux * 35.0, uy * 35.0, weight];
    }
    if substate < 0x14 {
        m.players[j].x += s;
    }
    position_clamp(m, j);
}
