//! Les commandes des coups spéciaux de la sorte 8 (`FUN_00790320`, joueur 0,
//! et `FUN_007a7a40`, joueur 1), cherchées par `resolve_move` avant les
//! commandes communes : C à l'état prêt ; ←→C et C au rattrapage et en tenue
//! (l'avant pour →) ; B en l'air, puis tenu. Sans assez de jauge
//! (`anim_phase`), le joueur relance ou lâche le disque à pleine charge ; à
//! l'état prêt, il passe dans l'état `0x62`.

use crate::engine::Match;
use crate::engine::fighter::resolve::{paid_strike, pay};
use crate::engine::fighter::{CMD_B, CMD_C, CMD_SPECIAL_1};
use crate::engine::math::polar;
use crate::input::Buttons;

/// Le coût du vent.
pub(super) const WIND_COST: f32 = 20.0;

/// L'élan que donne chaque image au vol dirigé, aussi sa vitesse maximale sur
/// chaque axe.
const HOVER_SPEED: f32 = 4.0;

/// Un coup : son bloc, son coût, son état et son échelle au départ (sinon la
/// charge de la tenue).
type Strike = (usize, f32, i32, Option<f32>);

/// Le crochet [`crate::engine::fighter::Moves::commands`] de la sorte 8.
pub fn commands(m: &mut Match, mode: i32, j: usize, owner: usize, held: &Buttons) -> Option<bool> {
    let cursor = m.cursor(j, owner);
    let (strikes, fallback): ([Strike; 2], i32) = match mode {
        ..10 => {
            m.players[j].scan(CMD_C, cursor)?;
            wind(m, j);
            return Some(true);
        }
        // Le disque téléguidé, puis le rebond.
        10..0x15 => (
            [(CMD_SPECIAL_1, 100.0, 0x96, Some(0.0)), (CMD_C, 30.0, 0x78, Some(0.0))],
            0x2d,
        ),
        // La tornade, puis le tir lent.
        0x15..0x1f => ([(CMD_SPECIAL_1, 100.0, 0x8c, Some(1.0)), (CMD_C, 30.0, 100, None)], 0x28),
        // En l'air, le vol dirigé ; les boutons s'effacent à chaque image.
        0x1f..0x29 => {
            if m.players[j].scan(CMD_B, cursor).is_some() {
                m.players[j].substate = 0;
                m.players[j].state = 0xbe;
            }
            return Some(true);
        }
        0x33..0x3d => return Some(steer(m, j, held)),
        _ => return None,
    };
    let (_, cost, state, scale) = strikes
        .into_iter()
        .find(|&(block, ..)| m.players[j].scan(block, cursor).is_some())?;
    if paid_strike(m, j, cost, state, fallback) {
        if let Some(scale) = scale {
            m.players[j].facing_scale = scale;
        }
        if state == 100 {
            // Ce que le tir lent retient, gagné en tenant C.
            m.disc.spin_angle = 0.0;
        }
    }
    Some(true)
}

/// Le vent (`0x6e`), ou l'état `0x62` sans assez de jauge.
fn wind(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.substate = 0;
    if !pay(p, WIND_COST) {
        p.state = 0x62;
        return;
    }
    p.state = 0x6e;
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
}

/// Le vol dirigé (`0xbe..0xc6`) : la direction tenue donne la pose et l'élan ;
/// B relâché, il laisse place au plané. Rend vrai s'il est relâché.
fn steer(m: &mut Match, j: usize, held: &Buttons) -> bool {
    let (state, heading) = match (held.up, held.down, held.left, held.right) {
        (true, _, true, _) => (0xc3, Some(225.0)),
        (true, _, _, true) => (0xc4, Some(315.0)),
        (_, true, true, _) => (0xc5, Some(135.0)),
        (_, true, _, true) => (0xc6, Some(45.0)),
        (_, _, true, _) => (0xbf, Some(180.0)),
        (_, _, _, true) => (0xc0, Some(0.0)),
        (true, ..) => (0xc1, Some(270.0)),
        (_, true, ..) => (0xc2, Some(90.0)),
        _ => (0xbe, None),
    };
    let p = &mut m.players[j];
    p.state = state;
    if let Some(angle) = heading {
        let (vx, vy) = polar(angle, HOVER_SPEED);
        p.vx += vx;
        p.vy += vy;
    }
    if !held.b {
        p.state = 9;
        p.substate = 0;
        p.clear_rings();
    }
    p.vx = p.vx.clamp(-HOVER_SPEED, HOVER_SPEED);
    p.vy = p.vy.clamp(-HOVER_SPEED, HOVER_SPEED);
    !held.b
}
