//! Les coups propres de l'ordinateur de la sorte 5 (`FUN_0068ca70`) : au
//! rattrapage, le marteau (`0x96`) ou la frappe en saut (`0x78`) ; en tenue,
//! le super (`0x8c`), une spirale (100, `0x65`) ou le créneau (`0x6e`). Il
//! n'en a ni à l'état prêt ni en saut.

use crate::engine::Match;
use crate::engine::fighter::{Cpu, FollowDive};

/// La décision de la sorte 5.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [30.0; 4],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 80.0, remeasures: false },
    dive_leap: [60.0, 130.0, 70.0],
    landing_reach: 35.0,
    wait_line: 80.0,
    waits: None,
    hold_specials_first: false,
    hold_runs_on: false,
    ready: |_, _, _| false,
    high_disc: None,
    close_jump: None,
    catch: Some(catch),
    hold,
    jump: |_, _, _| {},
    moves: None,
};

/// Le départ d'un coup, payé `cost` de jauge.
pub(crate) fn strike(m: &mut Match, j: usize, cost: f32, state: i32) {
    let p = &mut m.players[j];
    p.anim_phase -= cost;
    p.substate = 0;
    p.state = state;
}

/// La jauge pleine, une fois sur `2 × niveau + 2` : son coup le plus cher.
pub(crate) fn spends_all(m: &mut Match, j: usize) -> bool {
    100.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level * 2 + 2) == 0
}

/// 25 de jauge, deux fois sur `niveau + 4` : un coup ordinaire.
fn spends_some(m: &mut Match, j: usize) -> bool {
    25.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) < 2
}

/// Au rattrapage : le marteau (`0x96`), sinon la frappe en saut (`0x78`),
/// dans la direction de la dernière variante tirée.
fn catch(m: &mut Match, j: usize) -> bool {
    if spends_all(m, j) {
        strike(m, j, 100.0, 0x96);
    } else if spends_some(m, j) {
        strike(m, j, 25.0, 0x78);
    } else {
        return false;
    }
    m.players[j].facing_scale = 1.0;
    true
}

/// En tenue : le super (`0x8c`), sinon, à pile ou face, une spirale vers le
/// bas ou le haut (100, `0x65`), déjà chargée au hasard, ou le créneau
/// (`0x6e`), sa période et son départ tirés aussi.
fn hold(m: &mut Match, j: usize) -> bool {
    if spends_all(m, j) {
        strike(m, j, 100.0, 0x8c);
        m.players[j].facing_scale = 1.0;
    } else if spends_some(m, j) {
        if m.rand_mod(2) == 0 {
            let state = if m.rand_mod(2) == 0 { 100 } else { 0x65 };
            strike(m, j, 25.0, state);
            let charge = m.rand_mod(10) as f32;
            let p = &mut m.players[j];
            (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
            p.facing_scale = charge;
        } else {
            strike(m, j, 25.0, 0x6e);
            m.ai_move = m.rand_mod(2);
            m.disc.field_10 = (m.rand_mod(6) + 8) as f32;
        }
    } else {
        return false;
    }
    true
}
