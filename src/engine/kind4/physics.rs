//! La physique des coups de la sorte 4 (cas de `FUN_006064d0` et
//! `FUN_0061eb20`).

use crate::engine::Match;
use crate::engine::fighter::physics::{box_clamp, position_clamp, relaunch, step};

/// Le freinage des élans : la vitesse perd un quart chaque image.
const BRAKE: f32 = 0.75;

/// Les états de coup de la sorte 4 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    let substate = m.players[j].substate;
    match m.players[j].state {
        // La frappe en tenue retombe comme une relance.
        0x6e => relaunch(m, j),
        100 => position_clamp(m, j),
        // Le super reste où il est, sans même tenir son camp.
        0x8c => {}
        // L'élan file après sa 5e image et s'arrête net sous 1.
        0x78..=0x7f => {
            if 4 < substate {
                coast(m, j, true);
            }
            position_clamp(m, j);
        }
        // La glissade du rattrapage, tenue par la boîte de portée.
        0x80 => {
            if 4 < substate {
                coast(m, j, false);
            }
            box_clamp(m, j);
        }
        0x81 => {
            coast(m, j, true);
            position_clamp(m, j);
        }
        // La charge s'élève d'un par image après sa 9e.
        0x96 => {
            if 8 < substate {
                m.players[j].z -= 1.0;
            }
            position_clamp(m, j);
        }
        _ => return false,
    }
    true
}

/// Un pas, puis le freinage ; `stops` : une vitesse sous 1 tombe à 0.
fn coast(m: &mut Match, j: usize, stops: bool) {
    step(m, j);
    let p = &mut m.players[j];
    for v in [&mut p.vx, &mut p.vy] {
        *v *= BRAKE;
        if stops && -1.0 < *v && *v < 1.0 {
            *v = 0.0;
        }
    }
}
