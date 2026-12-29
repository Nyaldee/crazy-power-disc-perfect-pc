//! Les commandes des coups spéciaux de la sorte 2, cherchées par
//! `resolve_move` avant les commandes communes : C à l'état prêt ; ←→C et C
//! au rattrapage ; ←→C en tenue ; C en saut ; C dans la suite du ←→C de la
//! tenue. Sans assez de jauge (`anim_phase`), le joueur reste figé un
//! instant ou relance le disque à pleine charge.

use crate::engine::Match;
use crate::engine::fighter::resolve::pay;
use crate::engine::fighter::{CMD_C, CMD_SPECIAL_1, profile_of};
use crate::input::Buttons;

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 2.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, _: &Buttons) -> Option<bool> {
    let max_charge = profile_of(m, j).charge.max;
    let cursor = m.cursor(j, owner);
    let p = &mut m.players[j];
    if mode < 10 {
        if p.scan(CMD_C, cursor).is_some() {
            p.substate = 0;
            p.state = if pay(p, 20.0) { 100 } else { 0x62 };
            // Le joueur 0 laisse l'anneau tel quel, le joueur 1 l'efface.
            return Some(owner == 1);
        }
    } else if mode < 0x15 {
        if p.scan(CMD_SPECIAL_1, cursor).is_some() {
            p.substate = 0;
            // Le jeu exige 100 de jauge, mais n'en prend que 40.
            if p.anim_phase < 100.0 {
                p.facing_scale = max_charge;
                p.state = 0x2d;
            } else {
                p.anim_phase -= 40.0;
                p.state = 0x96;
                p.speed = 7.0;
            }
            return Some(true);
        }
        if p.scan(CMD_C, cursor).is_some() {
            p.substate = 0;
            if pay(p, 20.0) {
                p.state = 0x78;
            } else {
                p.state = 0x2d;
                p.facing_scale = max_charge;
            }
            return Some(true);
        }
    } else if mode < 0x1f {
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
    } else if mode < 0x29 {
        if p.scan(CMD_C, cursor).is_some() {
            p.substate = 0;
            p.state = if pay(p, 20.0) { 0x6e } else { 99 };
            return Some(true);
        }
    } else if (0x33..0x3d).contains(&mode) {
        // Pendant la suite du ←→C de la tenue (`0x8d`, mode `0x33`) : C passe
        // en `0x94`, et le chrono du match gagne 4. L'anneau reste tel quel.
        if p.scan(CMD_C, cursor).is_some() {
            p.state = 0x94;
            p.substate = 0;
            m.timer += 4;
            return Some(false);
        }
    }
    None
}
