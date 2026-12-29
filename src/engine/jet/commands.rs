//! Les commandes des coups spéciaux de jet, cherchées par `resolve_move`
//! avant les commandes communes : ↓↑C et C à l'état prêt, arrière-avant-C
//! et C en saut. Chacune se paie sur la jauge (`anim_phase`) ; sans assez de
//! jauge, le joueur reste figé un instant (`0x62` au sol, 99 en l'air).

use crate::engine::Match;
use crate::engine::fighter::resolve::pay;
use crate::engine::fighter::{CMD_C, CMD_SPECIAL_1, CMD_SPECIAL_2};
use crate::input::Buttons;

/// Le crochet [`crate::engine::fighter::Moves::commands`] de jet.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, _: &Buttons) -> Option<bool> {
    let cursor = m.cursor(j, owner);
    let p = &mut m.players[j];
    if mode < 10 {
        // Le joueur 0 laisse l'anneau tel quel, le joueur 1 l'efface.
        let clears = owner == 1;
        for (block, cost, state) in [(CMD_SPECIAL_1, 100.0, 0x8c), (CMD_C, 40.0, 100)] {
            if p.scan(block, cursor).is_some() {
                p.substate = 0;
                p.state = if pay(p, cost) { state } else { 0x62 };
                return Some(clears);
            }
        }
    } else if (0x1f..0x29).contains(&mode) {
        if p.scan(CMD_SPECIAL_2, cursor).is_some() {
            p.substate = 0;
            if pay(p, 100.0) {
                p.state = 0x96;
                p.speed = 7.0;
            } else {
                p.state = 99;
            }
            return Some(true);
        }
        if p.scan(CMD_C, cursor).is_some() {
            p.substate = 0;
            p.state = if pay(p, 30.0) { 0x6e } else { 99 };
            return Some(true);
        }
    }
    None
}
