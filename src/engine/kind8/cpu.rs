//! Les coups propres de l'ordinateur de la sorte 8 (`FUN_007bbef0`) : à
//! l'état prêt, le vent (`0x6e`) ; au rattrapage, le disque téléguidé
//! (`0x96`) ou le rebond (`0x78`) ; en tenue, la tornade (`0x8c`) ou le tir
//! lent (100). Il n'en a pas en saut, et ne vole pas.

use super::commands::WIND_COST;
use crate::engine::Match;
use crate::engine::fighter::{Cpu, FollowDive};
use crate::engine::kind5::cpu::{spends_all, strike};
use crate::engine::math;

/// Les modes que ses coups passent à sa décision, au lieu de lire des
/// entrées : le vent, puis le téléguidage.
pub(super) const WIND_MODE: i32 = 0x46;
pub(super) const REMOTE_MODE: i32 = 0x50;

/// La variante ([`Match::ai_move`]) qui retourne le disque téléguidé.
pub(super) const REVERSE: i32 = 100;

/// La décision de la sorte 8.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [40.0; 4],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 50.0, remeasures: false },
    dive_leap: [60.0, 150.0, 75.0],
    landing_reach: 30.0,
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
    moves: Some(moves),
};

/// À l'état prêt : le vent, quand un disque en l'air retombera dans le camp
/// adverse, près de l'adversaire et à sa hauteur à l'écran.
fn ready(m: &mut Match, j: usize, _patience: i32) -> bool {
    if m.disc.gravity == 0.0 {
        return false;
    }
    m.disc_shadow();
    let [p0, p1] = &m.players;
    m.ai_distance = math::distance(p0.x, p0.y, p1.x, p1.y);
    let level = m.cpu_level;
    if m.net_left < m.ai_target[0]
        || 300.0 < m.ai_distance.abs()
        || ((40 - level * 2) as f32) < (m.players[0].y - m.players[j].y).abs()
        || m.rand_mod(level * 5 + 6) != 0
        || m.players[j].anim_phase < 50.0
    {
        return false;
    }
    strike(m, j, WIND_COST, 0x6e);
    true
}

/// 30 de jauge, deux fois sur `niveau + 4` : un coup ordinaire.
fn spends_some(m: &mut Match, j: usize) -> bool {
    30.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) < 2
}

/// Au rattrapage : le disque téléguidé, sinon le rebond.
fn catch(m: &mut Match, j: usize) -> bool {
    if spends_all(m, j) {
        strike(m, j, 100.0, 0x96);
        m.players[j].facing_scale = 1.0;
    } else if spends_some(m, j) {
        strike(m, j, 30.0, 0x78);
        m.players[j].facing_scale = m.rand_mod(11) as f32 * 0.1;
    } else {
        return false;
    }
    true
}

/// En tenue : la tornade, à 200 ou plus de l'adversaire (la cible, à ce
/// moment, porte leur écart), sinon le tir lent, déjà retenu au hasard.
fn hold(m: &mut Match, j: usize) -> bool {
    if 200.0 <= m.ai_target[0] && spends_all(m, j) {
        strike(m, j, 100.0, 0x8c);
        let p = &mut m.players[j];
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
        p.facing_scale = 1.0;
    } else if spends_some(m, j) {
        strike(m, j, 30.0, 100);
        m.players[j].facing_scale = 1.0;
        m.disc.spin_angle = f32::from(m.rng.next_u15() & 7) * 0.1;
    } else {
        return false;
    }
    true
}

/// La suite de ses coups : le vent souffle une image de plus, et le disque
/// téléguidé se retourne au hasard, une fois sur `3 × niveau + 10`, pour
/// repartir vers le milieu du court.
fn moves(m: &mut Match, mode: i32, j: usize) {
    match mode {
        0x3d..0x47 => keep_blowing(m, j),
        0x47..0x51 => {
            if m.ai_move == REVERSE {
                m.ai_move = 0;
            }
            if m.rand_mod(m.cpu_level * 3 + 10) == 0 {
                let d = &m.disc;
                if (d.spin_rate < 0.0 && 0.0 < d.vy) || (0.0 <= d.spin_rate && d.vy < 0.0) {
                    m.ai_move = REVERSE;
                }
            }
        }
        _ => {}
    }
}

/// Le vent s'arrête quand le disque est au repos ou pris, et une fois sur cent
/// par niveau ; sinon il coûte 0,2 de jauge par image, jusqu'à la vider.
fn keep_blowing(m: &mut Match, j: usize) {
    let over = matches!(m.disc.state, 0 | 6 | 0x32) || m.rand_mod(100) <= m.cpu_level + 1;
    let p = &mut m.players[j];
    if over {
        p.substate = 0;
        p.state = 0x70;
    } else if p.anim_phase < 1.0 {
        p.state = 0x62;
        p.substate = 0;
    } else {
        p.anim_phase -= 0.2;
    }
}
