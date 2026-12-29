//! Les commandes des coups spéciaux de la sorte 3, cherchées par
//! `resolve_move` avant les commandes communes : C à l'état prêt ; ←→C et C
//! au rattrapage ; ↓↑C en tenue ; C en saut. Sans assez de jauge
//! (`anim_phase`), le joueur reste figé un instant, ou relance le disque à
//! pleine charge.

use crate::engine::Match;
use crate::engine::fighter::resolve::pay;
use crate::engine::fighter::{CMD_B, CMD_C, CMD_SPECIAL_1, CMD_SPECIAL_2, profile_of};
use crate::input::Buttons;

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 3.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, _: &Buttons) -> Option<bool> {
    let max_charge = profile_of(m, j).charge.max;
    let cursor = m.cursor(j, owner);
    let p = &mut m.players[j];
    if mode < 10 {
        // La frappe.
        if p.scan(CMD_C, cursor).is_some() {
            p.substate = 0;
            p.state = if pay(p, 40.0) { 0x6e } else { 0x62 };
            return Some(true);
        }
    } else if mode < 0x15 {
        // Le lob, puis la relance plongeante.
        for (block, cost, state) in [(CMD_SPECIAL_2, 100.0, 0x96), (CMD_C, 30.0, 0x65)] {
            if p.scan(block, cursor).is_some() {
                p.substate = 0;
                if pay(p, cost) {
                    p.state = state;
                } else {
                    p.facing_scale = max_charge;
                    p.state = 0x2d;
                }
                return Some(true);
            }
        }
    } else if mode < 0x1f {
        // Le super.
        if p.scan(CMD_SPECIAL_1, cursor).is_some() {
            p.substate = 0;
            if pay(p, 100.0) {
                p.state = 0x8c;
            } else {
                p.facing_scale = max_charge;
                p.state = 0x28;
            }
            return Some(true);
        }
        // L'exemplaire du joueur 0 cherche le lancer de base B avant C et les
        // courbes ; celui du joueur 1, à la place commune, après eux.
        if owner == 0 && p.scan(CMD_B, cursor).is_some() {
            m.disc_trail_length = 0;
            m.disc_trail_step = 1;
            let p = &mut m.players[j];
            p.substate = 0;
            p.state = 0x27;
            return Some(true);
        }
    } else if mode < 0x29 {
        // Le piqué : il accélère d'une fois et demie.
        if p.scan(CMD_C, cursor).is_some() {
            p.substate = 0;
            if pay(p, 25.0) {
                p.state = 0x78;
                p.speed = 2.0;
                p.vx *= 1.5;
                p.vy *= 1.5;
            } else {
                p.state = 99;
            }
            return Some(true);
        }
    }
    None
}
