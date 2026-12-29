//! Les commandes des coups spéciaux de la sorte 7 (`FUN_0072ea90`, joueur 0,
//! et `FUN_00745850`, joueur 1), cherchées par `resolve_move` avant les
//! commandes communes : C à l'état prêt, avec une direction ; ←→C et C au
//! rattrapage et en tenue (l'avant pour →). Sans assez de jauge
//! (`anim_phase`), le joueur relance ou lâche le disque à pleine charge ; à
//! l'état prêt, il passe dans l'état `0x62`.

use crate::engine::Match;
use crate::engine::fighter::resolve::{paid_strike, pay};
use crate::engine::fighter::{CMD_C, CMD_SPECIAL_1};
use crate::engine::math::polar;
use crate::input::Buttons;

/// Le coût de la ruée, et sa vitesse.
pub(super) const RUSH_COST: f32 = 30.0;
pub(super) const RUSH_SPEED: f32 = 40.0;

/// Un coup : son bloc, son coût, son état et son échelle au départ (sinon la
/// charge de la tenue).
type Strike = (usize, f32, i32, Option<f32>);

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 7.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, held: &Buttons) -> Option<bool> {
    let (strikes, fallback): ([Strike; 2], i32) = match mode {
        ..10 => {
            m.players[j].scan(CMD_C, m.cursor(j, owner))?;
            rush(m, j, held);
            return Some(true);
        }
        // La comète, puis le tir en l'air.
        10..0x15 => (
            [(CMD_SPECIAL_1, 100.0, 0x96, Some(0.0)), (CMD_C, 35.0, 0x78, Some(0.0))],
            0x2d,
        ),
        // Le super, puis le zigzag.
        0x15..0x1f => ([(CMD_SPECIAL_1, 100.0, 0x8c, Some(1.0)), (CMD_C, 30.0, 100, None)], 0x28),
        _ => return None,
    };
    let cursor = m.cursor(j, owner);
    let (_, cost, state, scale) = strikes
        .into_iter()
        .find(|&(block, ..)| m.players[j].scan(block, cursor).is_some())?;
    if paid_strike(m, j, cost, state, fallback)
        && let Some(scale) = scale
    {
        m.players[j].facing_scale = scale;
    }
    Some(true)
}

/// La ruée, dans la direction tenue. Sans direction, la jauge est payée, et
/// le joueur, resté à l'état prêt, file dans la direction que garde
/// `knock_x`.
fn rush(m: &mut Match, j: usize, held: &Buttons) {
    let p = &mut m.players[j];
    if !pay(p, RUSH_COST) {
        p.state = 0x62;
        p.substate = 0;
        return;
    }
    let heading = if held.left {
        Some(match (held.up, held.down) {
            (true, _) => (0x72, 225.0),
            (_, true) => (0x73, 135.0),
            _ => (0x6e, 180.0),
        })
    } else if held.right {
        Some(match (held.up, held.down) {
            (true, _) => (0x74, 315.0),
            (_, true) => (0x75, 45.0),
            _ => (0x6f, 0.0),
        })
    } else if held.up {
        Some((0x70, 270.0))
    } else if held.down {
        Some((0x71, 90.0))
    } else {
        None
    };
    if let Some((state, angle)) = heading {
        p.state = state;
        p.substate = 0;
        p.knock_x = angle;
    }
    (p.vx, p.vy) = polar(p.knock_x, RUSH_SPEED);
    p.speed = 0.0;
}
