//! Les commandes des coups spéciaux de la sorte 6 (`FUN_006c5b60`, joueur 0,
//! et `FUN_006e1ee0`, joueur 1), cherchées par `resolve_move` avant les
//! commandes communes : ↓↑C et C à l'état prêt ; ←→C et C au rattrapage ;
//! →↑←↓→C et C en tenue (l'avant pour →). Sans assez de jauge
//! (`anim_phase`), le joueur relance ou lâche le disque à pleine charge ; à
//! l'état prêt, il passe dans l'état `0x62`.

use crate::engine::Match;
use crate::engine::fighter::resolve::{paid_strike, take_momentum};
use crate::engine::fighter::strikes::free_strike;
use crate::engine::fighter::{CMD_C, CMD_SPECIAL_3, CMD_SPECIAL_4, CMD_SPECIAL_5};
use crate::input::Buttons;

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 6.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, _held: &Buttons) -> Option<bool> {
    // Bloc, coût, état du coup : le plus cher d'abord.
    let strikes: [(usize, f32, i32); 2] = match mode {
        ..10 => [(CMD_SPECIAL_4, 100.0, 0x8c), (CMD_C, 50.0, 0x64)],
        10..0x15 => [(CMD_SPECIAL_3, 100.0, 0x96), (CMD_C, 20.0, 0x78)],
        0x15..0x1f => [(CMD_SPECIAL_5, 100.0, 0xa2), (CMD_C, 30.0, 0x6e)],
        _ => return None,
    };
    let cursor = m.cursor(j, owner);
    let (_, cost, state) = strikes
        .into_iter()
        .find(|&(block, ..)| m.players[j].scan(block, cursor).is_some())?;
    match mode {
        ..10 => free_strike(m, j, cost, state, 1.0, 0x62),
        10..0x15 => {
            if paid_strike(m, j, cost, state, 0x2d) {
                if state == 0x78 {
                    take_momentum(m, j);
                } else {
                    let p = &mut m.players[j];
                    (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
                }
            }
        }
        _ => {
            if paid_strike(m, j, cost, state, 0x28) {
                if state == 0xa2 {
                    leap_back(m, j);
                } else {
                    m.players[j].facing_scale = 0.0;
                }
            }
        }
    }
    Some(true)
}

/// Le bond du super : trente images jusqu'au fond de son camp, à mi-hauteur
/// du court.
pub(super) fn leap_back(m: &mut Match, j: usize) {
    let middle = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
    let p = &mut m.players[j];
    p.facing_scale = 1.0;
    p.vx = ([70.0, 570.0][j] - p.x) / 30.0;
    p.vy = (middle - p.y) / 30.0;
    p.speed = 9.0;
}
