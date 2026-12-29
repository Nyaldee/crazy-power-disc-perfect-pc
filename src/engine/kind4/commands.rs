//! Les commandes des coups spéciaux de la sorte 4, cherchées par
//! `resolve_move` avant les commandes communes : C et une direction à l'état
//! prêt ; C au rattrapage ; →←C et C en tenue ; ↓↑C en saut. Sans assez de
//! jauge (`anim_phase`), le joueur reste figé un instant, ou relance le
//! disque à pleine charge.

use crate::engine::Match;
use crate::engine::fighter::resolve::{paid_strike, pay};
use crate::engine::fighter::{CMD_C, CMD_SPECIAL_1, CMD_SPECIAL_2};
use crate::engine::math::polar;
use crate::engine::player::Player;
use crate::input::Buttons;

/// La vitesse de départ de l'élan.
const DASH_SPEED: f32 = 60.0;

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 4.
pub fn commands(
    m: &mut Match,
    mode: i32,
    j: usize,
    owner: usize,
    held: &Buttons,
) -> Option<bool> {
    let cursor = m.cursor(j, owner);
    let p = &mut m.players[j];
    if mode < 10 {
        // L'élan, dans la direction tenue.
        if p.scan(CMD_C, cursor).is_some() {
            dash(p, held);
            return Some(true);
        }
    } else if mode < 0x15 {
        // La frappe.
        if p.scan(CMD_C, cursor).is_some() {
            paid_strike(m, j, 30.0, 0x6e, 0x2d);
            return Some(true);
        }
    } else if mode < 0x1f {
        // Le super, puis le tir montant ; ensuite, les commandes communes.
        for (block, cost, state) in [(CMD_SPECIAL_1, 100.0, 0x8c), (CMD_C, 30.0, 100)] {
            if p.scan(block, cursor).is_some() {
                paid_strike(m, j, cost, state, 0x28);
                return Some(true);
            }
        }
    } else if mode < 0x29 {
        // La charge.
        if p.scan(CMD_SPECIAL_2, cursor).is_some() {
            p.substate = 0;
            if pay(p, 100.0) {
                p.state = 0x96;
                m.disc_trail_length = 0;
                m.disc_trail_step = 1;
            } else {
                p.state = 99;
                p.facing_scale = 1.0;
            }
            return Some(true);
        }
    }
    None
}

/// L'élan (`0x78` à `0x7f`) : la gauche l'emporte sur la droite, le haut sur
/// le bas, et une diagonale part à 45°. Les directions sont
/// celles de l'écran, pour les deux joueurs. Sans assez de jauge, le joueur
/// reste figé ; sans direction, il ne se passe rien.
fn dash(p: &mut Player, held: &Buttons) {
    if p.anim_phase < 30.0 {
        p.facing_scale = 1.0;
        p.state = 0x62;
        p.substate = 0;
        return;
    }
    let sign = |minus: bool, plus: bool| -> i32 {
        if minus {
            -1
        } else if plus {
            1
        } else {
            0
        }
    };
    let h = sign(held.left, held.right);
    let v = sign(held.up, held.down);
    let state = match (h, v) {
        (0, 0) => {
            p.facing_scale = 1.0;
            p.state = 0;
            return;
        }
        (-1, 0) => 0x78,
        (1, 0) => 0x79,
        (0, -1) => 0x7a,
        (0, _) => 0x7b,
        (-1, -1) => 0x7c,
        (_, -1) => 0x7d,
        (-1, _) => 0x7e,
        _ => 0x7f,
    };
    pay(p, 30.0);
    let angle = match (h, v) {
        (_, 0) => 0.0,
        (0, _) => 90.0,
        _ => 45.0,
    };
    let (vx, vy) = polar(angle, DASH_SPEED);
    p.substate = 0;
    p.state = state;
    p.vx = if h < 0 { -vx } else { vx };
    p.vy = if v < 0 { -vy } else { vy };
}
