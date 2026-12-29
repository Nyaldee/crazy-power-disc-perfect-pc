//! Les coups propres de l'ordinateur de la sorte 9 (`FUN_00822320`) : à
//! l'état prêt, la bombe (`0x8c`) ; au rattrapage, la téléportation (`0x78`) ;
//! en tenue, le mur (`0x96`), la boucle (100), le tir qui revient (`0x6e`) ou
//! les rayons (`0xac`) ; en saut, la boule de feu (`0xa0`) et le coup de pied
//! (`0x82`), qu'il prépare en s'élançant.

use super::commands::{leap_to_line, ready_curve};
use crate::engine::Match;
use crate::engine::ai::{Aim, JUMP, aim, face_target, target_outside};
use crate::engine::fighter::{Cpu, FollowDive};
use crate::engine::kind5::cpu::{spends_all, strike};

/// Ce qu'un saut prépare, tenu dans la variante ([`Match::ai_move`]) : le coup
/// de pied, ou la boule de feu.
const KICK: i32 = 100;
const FIRE_BALL: i32 = 0x6e;

/// La décision de la sorte 9.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [30.0; 4],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 70.0, remeasures: false },
    dive_leap: [60.0, 110.0, 70.0],
    landing_reach: 40.0,
    wait_line: 80.0,
    waits: None,
    hold_specials_first: false,
    hold_runs_on: false,
    ready,
    high_disc: Some(high_disc),
    close_jump: None,
    catch: Some(catch),
    hold,
    jump,
    moves: None,
};

/// Un coup joué sur place.
fn stand_still(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    (p.speed, p.vx, p.vy) = (0.0, 0.0, 0.0);
}

/// À l'état prêt : la bombe, quand le disque part vers le camp adverse.
fn ready(m: &mut Match, j: usize, _patience: i32) -> bool {
    m.predict_disc(6);
    if m.players[j].anim_phase < 80.0
        || m.rand_mod(m.cpu_level * 20 + 100) != 0
        || m.net_right < m.ai_target[0]
        || 0.0 < m.disc.vx
    {
        return false;
    }
    strike(m, j, 50.0, 0x8c);
    m.ai_move = m.rand_mod(3);
    stand_still(m, j);
    true
}

/// Un disque trop haut pour le saut : s'il est dans l'autre camp et s'éloigne,
/// un saut qui lancera la boule de feu ; s'il passe à portée de pied, un saut
/// vers lui qui le frappera.
fn high_disc(m: &mut Match, j: usize, patience: i32) -> bool {
    let level = m.cpu_level;
    let [tx, _, tz] = m.ai_target;
    if tx <= m.center_x && level + 0x61 <= m.rand_mod(100) && 100.0 <= m.players[j].anim_phase && m.disc.vx <= 0.0 {
        m.ai_move = FIRE_BALL;
        face_target(m, j);
        m.players[j].state = 0xb;
        return true;
    }
    if -120.0 <= tz
        || tz <= -140.0
        || tx < m.center_x
        || m.disc.settle_timer < patience
        || 1 < m.rand_mod(level + 8)
        || m.players[j].anim_phase < 30.0
        || target_outside(m, j, 70.0, 0.0, 125.0, 70.0)
    {
        return false;
    }
    if !matches!(m.disc.state, 0xd | 0x5a | 0x9d) {
        m.ai_move = KICK;
        if target_outside(m, j, 70.0, 0.0, 40.0, 40.0) {
            face_target(m, j);
            aim(m, j, &JUMP, Aim::Eight);
        } else {
            m.players[j].state = 0xb;
        }
    }
    true
}

/// Au rattrapage : la téléportation, en haut, en bas ou au milieu.
fn catch(m: &mut Match, j: usize) -> bool {
    if m.players[j].anim_phase < 25.0 || 2 <= m.rand_mod(m.cpu_level + 4) {
        return false;
    }
    strike(m, j, 25.0, 0x78);
    m.ai_move = m.rand_mod(3);
    m.players[j].facing_scale = 1.0;
    true
}

/// En tenue : le mur, sinon la boucle (une fois sur quatre) ou le tir qui
/// revient, sinon les rayons.
fn hold(m: &mut Match, j: usize) -> bool {
    if spends_all(m, j) {
        strike(m, j, 100.0, 0x96);
        stand_still(m, j);
        m.players[j].facing_scale = 1.0;
    } else if 45.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) < 2 {
        if m.rand_mod(4) == 0 {
            strike(m, j, 45.0, 100);
            m.players[j].z = 0.0;
            // Sa boucle tourne dans le même sens que celle du joueur 1.
            let up = m.rand_mod(2) == 0;
            ready_curve(m, j, up);
            m.disc.spin_rate = -m.disc.spin_rate;
        } else {
            strike(m, j, 30.0, 0x6e);
            m.ai_move = m.rand_mod(5);
            stand_still(m, j);
            m.players[j].facing_scale = 1.0;
        }
    } else if spends_all(m, j) {
        strike(m, j, 100.0, 0xac);
        m.players[j].z = 0.0;
        leap_to_line(m, j);
    } else {
        return false;
    }
    true
}

/// En l'air : le coup que son saut a préparé.
fn jump(m: &mut Match, j: usize, _patience: i32) {
    let substate = m.players[j].substate;
    let (cost, state) = match m.ai_move {
        FIRE_BALL if 3 < substate => (100.0, 0xa0),
        KICK if 1 < substate => (30.0, 0x82),
        _ => return,
    };
    m.ai_move = 0;
    strike(m, j, cost, state);
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    m.players[j].facing_scale = 0.0;
}
