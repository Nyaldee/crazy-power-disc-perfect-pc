//! La physique des coups de la sorte 3 (cas de `FUN_005a57c0` et
//! `FUN_005bcf20`).

use crate::engine::Match;
use crate::engine::disc_brain::spawn_item;
use crate::engine::fighter::physics::{position_clamp, relaunch, step};
use crate::engine::fighter::{fx, side};

/// Les états de coup de la sorte 3 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        // La relance C et le lob retombent comme une relance.
        0x65 | 0x96 => relaunch(m, j),
        100 | 0x79 | 0x7a | 0x8c..=0x8e => position_clamp(m, j),
        // La frappe avance de 20 à sa 15e image.
        0x6e | 0x6f => {
            if m.players[j].substate == 0xe {
                m.players[j].x += 20.0 * side(j);
            }
            position_clamp(m, j);
        }
        0x78 => plunge(m, j),
        _ => return false,
    }
    true
}

/// Le piqué (`0x78`) : elle file sans pesanteur, puis tombe à 25 par image
/// dès sa 7e image ; au sol, l'onde (`0x79`) part dans une secousse, des
/// étincelles et dix débris.
fn plunge(m: &mut Match, j: usize) {
    step(m, j);
    let p = &mut m.players[j];
    p.z -= p.speed;
    if p.substate == 6 {
        p.speed = -25.0;
    }
    if 0.0 <= p.z {
        m.sounds.push(0x70);
        let p = &mut m.players[j];
        p.z = 0.0;
        p.state = 0x79;
        p.substate = 0;
        m.shake_b = 0x14;
        m.shake_on = true;
        m.shake_a = 10;
        landing_burst(m, j);
    }
    position_clamp(m, j);
}

fn landing_burst(m: &mut Match, j: usize) {
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    for _ in 0..0x14 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_b(x, y, 0.0, [0.2, 0.4, 1.0], speed, angle);
    }
    for _ in 0..10 {
        spawn_item(m, (x, y), [100, 100], 4, 10, 2.0);
    }
    for k in 0..2 {
        let angle = (k * 60 + 50) as f32;
        let k = k as f32;
        fx(
            m,
            j,
            0xf,
            0,
            angle,
            x,
            y,
            z,
            0.0,
            1.0,
            0.8 - k * 0.2,
            0.6 - k * 0.2,
        );
    }
    fx(m, j, 0x15, 0, 30.0, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
    fx(m, j, 0x26, 0, 90.0, x, y, 0.0, 0.0, 1.0, 0.3, 0.1);
}
