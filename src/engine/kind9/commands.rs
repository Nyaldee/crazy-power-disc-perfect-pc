//! Les commandes des coups spéciaux de la sorte 9 (`FUN_007f2170`, joueur 0,
//! et `FUN_0080bc40`, joueur 1), cherchées par `resolve_move` avant les
//! commandes communes : C à l'état prêt, au rattrapage, en tenue et en l'air ;
//! en tenue, ↑←C, ↓←C, ←→C et le tour complet →↑←↓→C ; ←→C en l'air (l'avant
//! pour →). Sans assez de jauge (`anim_phase`), le joueur relance ou lâche le
//! disque à pleine charge ; à l'état prêt, il passe dans l'état `0x62`, et en
//! l'air il retombe (99).

use crate::engine::Match;
use crate::engine::fighter::resolve::{paid_strike, pay};
use crate::engine::fighter::strikes::free_strike;
use crate::engine::fighter::{CMD_C, CMD_SPECIAL_1, CMD_SPECIAL_2, CMD_SPECIAL_3, CMD_SPECIAL_4, profile_of, side};
use crate::input::Buttons;

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 9. En
/// l'air, il répond toujours : elle ne plane pas.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, _held: &Buttons) -> Option<bool> {
    let cursor = m.cursor(j, owner);
    let entered = |m: &Match, block: usize| m.players[j].scan(block, cursor).is_some();
    match mode {
        ..10 => {
            m.players[j].scan(CMD_C, cursor)?;
            free_strike(m, j, 50.0, 0x8c, 0.0, 0x62);
        }
        10..0x15 => {
            m.players[j].scan(CMD_C, cursor)?;
            charged_strike(m, j, 25.0, 0x78, 0x2d);
        }
        0x15..0x1f if entered(m, CMD_SPECIAL_4) => {
            if ground_strike(m, j, 100.0, 0xac) {
                leap_to_line(m, j);
            }
        }
        0x15..0x1f if entered(m, CMD_SPECIAL_3) => {
            ground_strike(m, j, 100.0, 0x96);
        }
        0x15..0x1f if entered(m, CMD_SPECIAL_1) => curve(m, j, true),
        0x15..0x1f if entered(m, CMD_SPECIAL_2) => curve(m, j, false),
        0x15..0x1f => {
            m.players[j].scan(CMD_C, cursor)?;
            charged_strike(m, j, 30.0, 0x6e, 0x28);
        }
        0x1f..0x29 if entered(m, CMD_SPECIAL_3) => free_strike(m, j, 100.0, 0xa0, 0.0, 99),
        0x1f..0x29 if entered(m, CMD_C) => free_strike(m, j, 30.0, 0x82, 0.0, 99),
        0x1f..0x29 => return Some(false),
        _ => return None,
    }
    Some(true)
}

/// Un coup payé qui part à l'échelle nulle, sinon `fallback` à pleine charge.
fn charged_strike(m: &mut Match, j: usize, cost: f32, state: i32, fallback: i32) {
    if paid_strike(m, j, cost, state, fallback) {
        m.players[j].facing_scale = 0.0;
    }
}

/// Un coup de la tenue qui la pose au sol et garde la traînée du disque et la
/// charge ; sans assez de jauge, le lancer chargé (`0x28`). Rend vrai s'il
/// part.
fn ground_strike(m: &mut Match, j: usize, cost: f32, state: i32) -> bool {
    let max_charge = profile_of(m, j).charge.max;
    let p = &mut m.players[j];
    p.substate = 0;
    if pay(p, cost) {
        p.state = state;
        p.z = 0.0;
        true
    } else {
        p.facing_scale = max_charge;
        p.state = 0x28;
        false
    }
}

/// La boucle (100) vers le haut ou vers le bas : elle recule en sautant.
fn curve(m: &mut Match, j: usize, up: bool) {
    if ground_strike(m, j, 45.0, 100) {
        ready_curve(m, j, up);
        m.disc.spin_rate *= side(j);
    }
}

/// Le recul de la boucle, et le tour que prendra le disque, réglé pour un
/// joueur 0.
pub(super) fn ready_curve(m: &mut Match, j: usize, up: bool) {
    let p = &mut m.players[j];
    (p.vx, p.vy, p.speed) = (-2.0 * side(j), 0.0, 3.0);
    let d = &mut m.disc;
    d.field_10 = 1.0;
    (d.vy, d.spin_rate) = if up { (-2.0, 7.5) } else { (2.0, -7.5) };
}

/// Le bond des rayons (`0xac`) : en trente images, à 80 de sa ligne de but, à
/// mi-hauteur du court.
pub(super) fn leap_to_line(m: &mut Match, j: usize) {
    let x = if j == 0 { m.court_left + 80.0 } else { m.court_right - 80.0 };
    let y = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
    let p = &mut m.players[j];
    (p.vx, p.vy, p.speed) = ((x - p.x) / 30.0, (y - p.y) / 30.0, 10.5);
}
