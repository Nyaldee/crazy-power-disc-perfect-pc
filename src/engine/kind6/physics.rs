//! La physique des coups de la sorte 6 (cas de `FUN_006c25a0` et
//! `FUN_006de940`).

use crate::engine::Match;
use crate::engine::fighter::physics::{
    dust_rings, fall, position_clamp, relaunch, relaunch_adrift, step, throwing,
};
use crate::engine::fighter::{Hold, Rings, side};

/// Les anneaux de l'atterrissage du super, pour chaque joueur.
const LANDING: [Rings; 2] = [
    Rings { count: 5, color: [1.0, 0.8, 0.6] },
    Rings { count: 5, color: [1.0, 0.6, 0.0] },
];

/// Les états de coup de la sorte 6 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        0x2e | 0x2f | 0x6e => throwing(m, j, Hold::Position),
        0x26 | 0x78 | 0x97 => relaunch(m, j),
        0x64 => beam_recoil(m, j),
        0x8c => position_clamp(m, j),
        // Le pilonnage la laisse suspendue.
        0x96 => relaunch_adrift(m, j),
        // Le super tire sur place.
        0xa0 | 0xa1 => {}
        0xa2 => leap(m, j),
        _ => return false,
    }
    true
}

/// État `0x64`, le rayon : elle avance de trois pas brusques, puis recule
/// lentement.
fn beam_recoil(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    match p.substate {
        0x14..=0x16 => p.x += 15.0 * side(j),
        0x17..=0x32 => p.x -= 0.5 * side(j),
        _ => {}
    }
    position_clamp(m, j);
}

/// État `0xa2`, le bond du super vers le fond : retombée, elle se met en
/// batterie (`0xa0`).
fn leap(m: &mut Match, j: usize) {
    step(m, j);
    position_clamp(m, j);
    if fall(m, j) {
        let p = &mut m.players[j];
        p.substate = 0;
        p.state = 0xa0;
        m.shake_b = 4;
        m.shake_on = true;
        m.shake_a = 4;
        dust_rings(m, j, LANDING[j]);
        m.sounds.push(200);
    }
}
