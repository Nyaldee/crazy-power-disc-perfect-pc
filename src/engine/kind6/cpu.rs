//! Les coups propres de l'ordinateur de la sorte 6 (`FUN_006fa930`) : à
//! l'état prêt, le surrégime (`0x8c`) ou le rayon (`0x64`) ; au rattrapage,
//! le pilonnage (`0x96`) ou le tir au sol (`0x78`) ; en tenue, le super
//! (`0xa2`) ou le foret (`0x6e`). Il n'en a pas en saut.

use super::commands::leap_back;
use crate::engine::Match;
use crate::engine::fighter::resolve::take_momentum;
use crate::engine::fighter::{Cpu, FollowDive};
use crate::engine::kind5::cpu::{spends_all, strike};

/// La décision de la sorte 6.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [20.0; 4],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 60.0, remeasures: false },
    dive_leap: [50.0, 110.0, 70.0],
    landing_reach: 40.0,
    wait_line: 80.0,
    waits: None,
    hold_specials_first: false,
    hold_runs_on: false,
    ready,
    high_disc: None,
    close_jump: None,
    catch: Some(catch),
    hold,
    jump: |_, _, _| {},
    moves: None,
};

/// Un coup qui part arrêté.
fn stand_strike(m: &mut Match, j: usize, cost: f32, state: i32) {
    strike(m, j, cost, state);
    let p = &mut m.players[j];
    (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
}

/// À l'état prêt, quand le disque ne vient pas vers lui : le surrégime, s'il
/// sera chez l'adversaire six images plus tard ; sinon le rayon, si
/// l'adversaire est à peu près sur sa ligne.
fn ready(m: &mut Match, j: usize, _patience: i32) -> bool {
    m.predict_disc(6);
    let level = m.cpu_level;
    let target = m.ai_target[0];
    let gauge = m.players[j].anim_phase;
    if 100.0 <= gauge
        && m.rand_mod(level * 40 + 40) == 0
        && target <= m.center_x
        && m.disc.vx <= 0.0
    {
        stand_strike(m, j, 100.0, 0x8c);
        return true;
    }
    if 50.0 <= gauge
        && m.rand_mod(level * 6 + 10) == 0
        && target <= m.net_left
        && m.disc.vx <= 0.0
        && (m.players[0].y - m.players[1].y).abs() <= (level * 3 + 20) as f32
    {
        stand_strike(m, j, 50.0, 0x64);
        return true;
    }
    false
}

/// `cost` de jauge, deux fois sur `niveau + 4` : un coup ordinaire.
fn spends(m: &mut Match, j: usize, cost: f32) -> bool {
    cost <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) < 2
}

/// Au rattrapage : le pilonnage, sinon le tir au sol, dans la direction de
/// la dernière variante tirée.
fn catch(m: &mut Match, j: usize) -> bool {
    if spends_all(m, j) {
        stand_strike(m, j, 100.0, 0x96);
    } else if spends(m, j, 20.0) {
        strike(m, j, 20.0, 0x78);
        take_momentum(m, j);
    } else {
        return false;
    }
    m.players[j].facing_scale = 1.0;
    true
}

/// En tenue : le super, une fois sur `4 × niveau + 2`, sinon le foret, déjà
/// chargé au hasard.
fn hold(m: &mut Match, j: usize) -> bool {
    if 100.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level * 4 + 2) == 0 {
        strike(m, j, 100.0, 0xa2);
        leap_back(m, j);
    } else if spends(m, j, 30.0) {
        strike(m, j, 30.0, 0x6e);
        m.ai_move = m.rand_mod(2);
        m.players[j].facing_scale = (m.rand_mod(6) + 1) as f32;
    } else {
        return false;
    }
    true
}
