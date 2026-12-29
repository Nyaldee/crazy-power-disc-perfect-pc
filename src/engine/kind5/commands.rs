//! Les commandes des coups spéciaux de la sorte 5 (`FUN_00663ce0`, joueur 0,
//! et `FUN_00679b90`, joueur 1), cherchées par `resolve_move` avant les
//! commandes communes : ←→C et C au rattrapage ; ←→C, ↑→C, ↓→C et C en tenue
//! (l'avant pour →). Sans assez de jauge (`anim_phase`), le joueur relance
//! ou lâche le disque à pleine charge.

use crate::engine::Match;
use crate::engine::fighter::resolve::paid_strike;
use crate::engine::fighter::{CMD_C, CMD_SPECIAL_1, CMD_SPECIAL_2, CMD_SPECIAL_3};
use crate::input::Buttons;

/// Le quart de la période du créneau (`0x6e`) avant la charge, en images.
const SQUARE_PERIOD: f32 = 8.0;

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 5.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, _held: &Buttons) -> Option<bool> {
    // Bloc, coût, état du coup, échelle au départ.
    let (strikes, fallback): (&[(usize, f32, i32, f32)], i32) = match mode {
        // Le marteau, puis la frappe en saut.
        10..0x15 => (
            &[(CMD_SPECIAL_3, 100.0, 0x96, 1.0), (CMD_C, 25.0, 0x78, 1.0)],
            0x2d,
        ),
        // Le super, les deux spirales, puis le créneau, dont l'échelle du
        // joueur 1 part de 0.
        0x15..0x1f => (
            &[
                (CMD_SPECIAL_3, 100.0, 0x8c, 1.0),
                (CMD_SPECIAL_1, 25.0, 0x65, 0.0),
                (CMD_SPECIAL_2, 25.0, 100, 0.0),
                (CMD_C, 25.0, 0x6e, if j == 0 { 1.0 } else { 0.0 }),
            ],
            0x28,
        ),
        _ => return None,
    };
    let cursor = m.cursor(j, owner);
    for &(block, cost, state, scale) in strikes {
        if m.players[j].scan(block, cursor).is_none() {
            continue;
        }
        if paid_strike(m, j, cost, state, fallback) {
            m.players[j].facing_scale = scale;
            if state == 0x6e {
                m.disc.field_10 = SQUARE_PERIOD;
            }
        }
        return Some(true);
    }
    None
}
