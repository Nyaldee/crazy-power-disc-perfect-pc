//! Les coups propres de l'ordinateur de la sorte 4 (`FUN_00636ca0`) : à
//! l'état prêt, l'élan vers un disque lointain, ou le saut sur place qui
//! prépare la charge (`0x96`) ; au rattrapage, la frappe (`0x6e`) ; en
//! tenue, le super (`0x8c`) ou le tir en biais (100).

use crate::engine::Match;
use crate::engine::ai::{Aim, aim, distance_to_target, face_target};
use crate::engine::fighter::{Cpu, FollowDive};
use crate::engine::math::{self, polar};

/// La décision de la sorte 4.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [30.0; 4],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 80.0, remeasures: false },
    dive_leap: [60.0, 120.0, 70.0],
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
    jump,
    moves: None,
};

/// Les états de l'élan, par direction (est, sud-est, …, nord-est).
const DASH: [i32; 8] = [0x79, 0x7f, 0x7a, 0x7e, 0x78, 0x7c, 0x7b, 0x7d];

/// À l'état prêt, sur le disque prévu six images plus loin : l'élan vers
/// lui ; sinon, à l'occasion, le saut sur place qui prépare la charge.
fn ready(m: &mut Match, j: usize, patience: i32) -> bool {
    m.predict_disc(6);
    m.ai_distance = distance_to_target(m, j);
    if dash_unlikely(m, j, patience) {
        charge_jump(m, j);
        return false;
    }
    dash(m, j);
    true
}

/// L'élan : 30 de jauge, une chance sur `2 × niveau + 9`, vers un disque à
/// 150 ou plus, devant lui, au ras du sol. Rend vrai si le coup n'est pas
/// joué.
fn dash_unlikely(m: &mut Match, j: usize, patience: i32) -> bool {
    let [tx, ..] = m.ai_target;
    m.ai_distance.abs() < 150.0
        || m.players[j].x < tx
        || tx < m.net_right
        || m.field_2c75
        || m.rand_mod(m.cpu_level * 2 + 9) != 0
        || m.players[j].anim_phase < 30.0
        || m.disc.settle_timer < patience
        || m.disc.z < -10.0
}

/// L'élan vers la cible : la direction est celle de la cible vue du joueur,
/// ramenée à l'une des huit ; hors de `[0, 360)`, l'état reste, et l'élan
/// part sur l'angle brut.
fn dash(m: &mut Match, j: usize) {
    let p = &m.players[j];
    m.ai_angle = math::angle_to(m.ai_target[0], m.ai_target[1], p.x, p.y);
    let p = &mut m.players[j];
    p.substate = 0;
    p.anim_phase -= 30.0;
    aim(m, j, &DASH, Aim::Eight);
    let (vx, vy) = polar(m.ai_angle, 60.0);
    let p = &mut m.players[j];
    p.vx = -vx;
    p.vy = -vy;
}

/// Le saut sur place (`0xb`) qui prépare la charge, la jauge pleine, une
/// fois sur vingt au mieux, sur un disque qui revient dans son camp.
fn charge_jump(m: &mut Match, j: usize) {
    let charges = m.ai_target[0] <= m.center_x
        && m.cpu_level + 0x5f <= m.rand_mod(100)
        && 100.0 <= m.players[j].anim_phase
        && m.disc.vx <= 0.0;
    if charges {
        m.ai_move = 100;
        face_target(m, j);
        m.players[j].state = 0xb;
    }
}

/// Au rattrapage : la frappe (`0x6e`), 30 de jauge, avec un lâcher tiré au
/// hasard.
fn catch(m: &mut Match, j: usize) -> bool {
    if m.players[j].anim_phase < 30.0 || 2 <= m.rand_mod(m.cpu_level + 4) {
        return false;
    }
    let p = &mut m.players[j];
    p.anim_phase -= 30.0;
    p.substate = 0;
    p.state = 0x6e;
    m.ai_move = m.rand_mod(3);
    m.players[j].facing_scale = 1.0;
    true
}

/// En tenue : le super (`0x8c`), la jauge pleine, une fois sur `2 × niveau +
/// 2` ; sinon le tir en biais (100), 30 de jauge, une fois sur `niveau + 4`,
/// vers le haut ou le bas au hasard.
fn hold(m: &mut Match, j: usize) -> bool {
    let (state, cost) =
        if 100.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level * 2 + 2) == 0 {
            (0x8c, 100.0)
        } else if 30.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) == 0 {
            (100, 30.0)
        } else {
            return false;
        };
    let p = &mut m.players[j];
    p.anim_phase -= cost;
    p.substate = 0;
    p.state = state;
    if state == 100 {
        m.ai_move = m.rand_mod(2);
    }
    let p = &mut m.players[j];
    (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
    p.facing_scale = 1.0;
    true
}

/// Mode `< 0x29`, le saut : la charge (`0x96`) prévue au départ du saut,
/// après sa dixième image, toute la jauge.
fn jump(m: &mut Match, j: usize, _patience: i32) {
    if m.ai_move != 100 || m.players[j].substate <= 9 {
        return;
    }
    m.ai_move = 0;
    m.players[j].anim_phase -= 100.0;
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    let p = &mut m.players[j];
    p.substate = 0;
    p.state = 0x96;
}
