//! Les coups propres de l'ordinateur de la sorte 7 (`FUN_00759470`) : à
//! l'état prêt, la ruée (`0x6e..0x75`) ; au rattrapage, la comète (`0x96`) ou
//! le tir en l'air (`0x78`) ; en tenue, le super (`0x8c`) ou le zigzag (100).
//! Il n'en a pas en saut.

use crate::engine::flaws::Flaw;
use super::commands::{RUSH_COST, RUSH_SPEED};
use crate::engine::Match;
use crate::engine::ai::{Aim, aim, distance_to_target};
use crate::engine::fighter::{Cpu, FollowDive};
use crate::engine::kind5::cpu::{spends_all, strike};
use crate::engine::math;

/// La décision de la sorte 7.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [30.0; 4],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 80.0, remeasures: false },
    dive_leap: [60.0, 120.0, 70.0],
    landing_reach: 40.0,
    wait_line: 80.0,
    waits: Some(own_super),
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

/// La ruée selon l'angle du disque vers l'ordinateur, de l'est au nord-est
/// dans le sens des aiguilles d'une montre. Il file à l'opposé de cet angle,
/// vers le disque ; l'état choisi donne le cap de ses éclats et de sa frappe.
const RUSH: [i32; 8] = [0x6e, 0x72, 0x70, 0x74, 0x6f, 0x75, 0x71, 0x73];
/// La même table telle que le jeu l'écrit ([`Flaw::CpuRush`]).
const FLAWED_RUSH: [i32; 8] = [0x6f, 0x75, 0x70, 0x74, 0x6e, 0x72, 0x71, 0x73];

/// Son super (le disque `0x9c`) file vers la gauche : il le regarde faire.
fn own_super(m: &Match) -> bool {
    m.disc.state == 0x9c && m.disc.momentum[0] <= 0.0
}

/// À l'état prêt : la ruée, sur un disque qui sera à 120 ou plus, passé le
/// filet ou presque.
fn ready(m: &mut Match, j: usize, patience: i32) -> bool {
    m.predict_disc(6);
    m.ai_distance = distance_to_target(m, j);
    let level = m.cpu_level;
    if m.ai_distance.abs() < 120.0
        || m.ai_target[0] < (level * 10) as f32 + m.net_right
        || m.field_2c75
        || m.rand_mod(level * 2 + 8) != 0
        || m.players[j].anim_phase < RUSH_COST
        || m.disc.settle_timer < patience
        || m.disc.z < -10.0
    {
        return false;
    }
    let p = &mut m.players[j];
    m.ai_angle = math::angle_to(m.ai_target[0], m.ai_target[1], p.x, p.y);
    p.anim_phase -= RUSH_COST;
    p.substate = 0;
    let states = if m.has(Flaw::CpuRush) { &FLAWED_RUSH } else { &RUSH };
    aim(m, j, states, Aim::Eight);
    let (vx, vy) = math::polar(m.ai_angle, RUSH_SPEED);
    let p = &mut m.players[j];
    (p.vx, p.vy) = (-vx, -vy);
    true
}

/// `cost` de jauge, deux fois sur `niveau + 4` : un coup ordinaire.
fn spends(m: &mut Match, j: usize, cost: f32) -> bool {
    cost <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) < 2
}

/// Au rattrapage : la comète, sinon le tir en l'air, vers le haut ou le bas,
/// déjà chargé au hasard.
fn catch(m: &mut Match, j: usize) -> bool {
    if spends_all(m, j) {
        strike(m, j, 100.0, 0x96);
        m.players[j].facing_scale = 0.0;
    } else if spends(m, j, 35.0) {
        strike(m, j, 35.0, 0x78);
        m.ai_move = m.rand_mod(2);
        m.players[j].facing_scale = m.rand_mod(11) as f32;
    } else {
        return false;
    }
    true
}

/// En tenue : le super, sinon le zigzag, déjà chargé au hasard.
fn hold(m: &mut Match, j: usize) -> bool {
    if spends_all(m, j) {
        strike(m, j, 100.0, 0x8c);
        m.players[j].facing_scale = 1.0;
    } else if spends(m, j, 30.0) {
        strike(m, j, 30.0, 100);
        m.players[j].facing_scale = (m.rand_mod(9) + 1) as f32;
    } else {
        return false;
    }
    true
}
