//! Les coups propres de l'ordinateur de jet (`FUN_00574b20`) : à l'état
//! prêt, le coup spécial ↓↑C et la frappe ; en saut, la frappe en l'air
//! (`0x6e`) ou le coup spécial sauté (`0x96`), prévus au départ du saut dans
//! [`Match::ai_move`] et joués après sa quatrième image ; en tenue, le
//! lancer `0x82`.

use crate::engine::Match;
use crate::engine::ai::{Aim, JUMP, aim, face_target, target_outside};
use crate::engine::fighter::{Cpu, FollowDive};

/// La décision de jet.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [30.0; 4],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 80.0, remeasures: false },
    dive_leap: [60.0, 140.0, 70.0],
    landing_reach: 40.0,
    wait_line: 80.0,
    waits: None,
    hold_specials_first: false,
    hold_runs_on: true,
    ready,
    high_disc: Some(high_disc),
    close_jump: Some(close_jump),
    catch: None,
    hold,
    jump,
    moves: None,
};

/// À l'état prêt : le coup spécial, sinon la frappe.
fn ready(m: &mut Match, j: usize, patience: i32) -> bool {
    if !special_unlikely(m, j, patience) {
        let p = &mut m.players[j];
        p.anim_phase -= 100.0;
        p.substate = 0;
        p.state = 0x8c;
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
        return true;
    }
    if !smash_unlikely(m, j, patience) {
        let p = &mut m.players[j];
        p.anim_phase -= 40.0;
        p.substate = 0;
        p.state = 100;
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
        return true;
    }
    false
}

/// Le coup spécial `↓↑C` : la jauge pleine, le disque posé depuis assez
/// longtemps, une chance sur `2 × niveau + 5`, et le disque qui arrivera
/// juste devant le joueur, à hauteur de frappe, dans le camp adverse. Rend
/// vrai si le coup n'est pas joué.
fn special_unlikely(m: &mut Match, j: usize, patience: i32) -> bool {
    m.players[j].anim_phase < 100.0
        || m.disc.settle_timer < patience
        || m.rand_mod(m.cpu_level * 2 + 5) != 0
        || {
            m.predict_disc(10);
            target_outside(m, j, 60.0, 20.0, 40.0, 40.0)
        }
        || m.disc.z != -10.0
        || m.ai_target[0] < m.center_x
}

/// La frappe (100) : 40 de jauge, une chance sur `(niveau + 4) / 2`, le
/// disque qui arrivera juste devant, loin dans le camp adverse.
fn smash_unlikely(m: &mut Match, j: usize, patience: i32) -> bool {
    m.players[j].anim_phase < 40.0
        || m.disc.settle_timer < patience
        || 1 < m.rand_mod(m.cpu_level + 4)
        || {
            m.predict_disc(10);
            target_outside(m, j, 100.0, 0.0, 50.0, 50.0)
        }
        || m.disc.z != -10.0
        || (m.cpu_level * 10) as f32 + m.center_x > m.ai_target[0]
}

/// Le disque trop haut pour le saut : la frappe en saut, s'il arrive plus
/// haut encore, juste devant. Rend faux s'il n'y arrive pas.
fn high_disc(m: &mut Match, j: usize, patience: i32) -> bool {
    let tz = m.ai_target[2];
    let out_of_reach = -110.0 <= tz
        || tz <= -140.0
        || m.ai_target[0] < m.center_x
        || m.disc.settle_timer < patience
        || {
            let p = &m.players[j];
            let [tx, ty, _] = m.ai_target;
            p.x - 80.0 > tx || tx > p.x || (p.y - 50.0) - 40.0 > ty || p.y + 37.0 + 40.0 < ty
        };
    if out_of_reach {
        return false;
    }
    if !matches!(m.disc.state, 0xd | 0x5a | 0x9d) && 30.0 <= m.players[j].anim_phase {
        jump_strike(m, j);
    }
    true
}

/// Le saut vers le disque, avec une frappe en l'air (`0x6e`) ou le coup
/// spécial sauté (100) en vue.
fn jump_strike(m: &mut Match, j: usize) {
    if m.rand_mod(m.cpu_level + 3) != 0 || m.players[j].anim_phase < 100.0 {
        if m.rand_mod(m.cpu_level + 8) < 2 && 30.0 <= m.players[j].anim_phase {
            m.ai_move = 0x6e;
        }
    } else {
        m.ai_move = 100;
    }
    if m.ai_move == 100 || m.ai_move == 0x6e {
        if target_outside(m, j, 80.0, 0.0, 40.0, 40.0) {
            face_target(m, j);
            aim(m, j, &JUMP, Aim::Eight);
        } else {
            m.players[j].state = 0xb;
        }
    }
}

/// Le saut devant l'adversaire qui a rattrapé en l'air : une fois sur
/// `niveau + 3`, avec 30 de jauge, une frappe en l'air en vue.
fn close_jump(m: &mut Match, j: usize) {
    if m.rand_mod(m.cpu_level + 3) == 0 && 30.0 <= m.players[j].anim_phase {
        m.ai_move = 0x6e;
    }
}

/// En tenue : le lancer `0x82`, 30 de jauge, sur un adversaire à 250 ou
/// plus ; l'échelle de la pose est tirée au hasard sous 20.
fn hold(m: &mut Match, j: usize) -> bool {
    if !(30.0 <= m.players[j].anim_phase
        && 250.0 <= m.ai_target[0]
        && m.rand_mod(m.cpu_level + 4) < 2)
    {
        return false;
    }
    let p = &mut m.players[j];
    p.anim_phase -= 30.0;
    p.substate = 0;
    p.state = 0x82;
    m.ai_move = m.rand_mod(3);
    let p = &mut m.players[j];
    (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
    m.players[j].facing_scale = m.rand_mod(20) as f32;
    true
}

/// Mode `< 0x29`, le saut : la frappe en l'air ou le coup spécial sauté
/// prévus au départ du saut, après sa quatrième image.
fn jump(m: &mut Match, j: usize, _patience: i32) {
    if 3 >= m.players[j].substate {
        return;
    }
    if m.ai_move == 100 {
        m.ai_move = 0;
        let p = &mut m.players[j];
        p.anim_phase -= 100.0;
        p.substate = 0;
        p.state = 0x96;
    } else if m.ai_move == 0x6e {
        m.ai_move = 0;
        let p = &mut m.players[j];
        p.anim_phase -= 30.0;
        p.substate = 0;
        p.state = 0x6e;
        m.ai_move = m.rand_mod(3);
    }
}
