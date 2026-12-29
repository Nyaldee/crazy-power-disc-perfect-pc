//! La physique des coups de la sorte 5 (cas de `FUN_00661220` et
//! `FUN_00677070`).

use crate::engine::Match;
use crate::engine::fighter::physics::{position_clamp, relaunch};

/// Les états de coup de la sorte 5 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        // Les coups en tenue restent sur place.
        100 | 0x65 | 0x6e | 0x8c => position_clamp(m, j),
        // Ceux du rattrapage retombent comme une relance.
        0x78 | 0x96 => relaunch(m, j),
        _ => return false,
    }
    true
}
