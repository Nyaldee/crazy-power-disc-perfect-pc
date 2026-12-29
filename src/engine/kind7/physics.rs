//! La physique des coups de la sorte 7 (cas de `FUN_0072be00` et
//! `FUN_00742bc0`, les mêmes pour les deux joueurs).

use crate::engine::Match;
use crate::engine::fighter::physics::{box_clamp, box_left, box_right, relaunch, step};
use crate::engine::fighter::profile_of;

/// Les états de coup de la sorte 7 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        // Les coups en tenue restent sur place.
        100 | 0x8c => box_clamp(m, j),
        // Ceux du rattrapage retombent comme une relance.
        0x78 | 0x96 => relaunch(m, j),
        0x6e..=0x75 => rush(m, j),
        _ => return false,
    }
    true
}

/// La ruée, freinée d'un cinquième par image dès la deuxième. Elle peut
/// déborder du haut et du bas jusqu'à y poser les pieds.
fn rush(m: &mut Match, j: usize) {
    if m.players[j].substate <= 1 {
        return;
    }
    step(m, j);
    let p = &mut m.players[j];
    p.vx -= p.vx * 0.2;
    p.vy -= p.vy * 0.2;
    box_left(m, j, false);
    box_right(m, j, false);
    let margin = profile_of(m, j).physics.margin;
    let p = &mut m.players[j];
    if p.y < m.court_top {
        p.y = m.court_top + margin;
    }
    if m.court_bottom < p.y {
        p.y = m.court_bottom - margin;
    }
}
