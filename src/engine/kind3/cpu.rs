//! Les coups propres de l'ordinateur de la sorte 3 (`FUN_005d4570`) : à
//! l'état prêt, la frappe (`0x6e`) sur un disque qui arrive juste devant, ou
//! le saut vers un disque plus loin, la frappe en l'air (`0x78`) en vue ; au
//! rattrapage, le coup spécial ←→C (`0x96`) ou la relance C (`0x65`) ; en
//! tenue, le super (`0x8c`) ou le lancer C (100).

use crate::engine::Match;
use crate::engine::ai::{Aim, JUMP, aim, distance_to_target, face_target};
use crate::engine::fighter::{Cpu, FollowDive};

/// La décision de la sorte 3.
pub const CPU: Cpu = Cpu {
    back_odds: [40, 80],
    jump_band: [-40.0, -80.0],
    jump_margin: [20.0; 4],
    near_dive: 60.0,
    follow_dive: FollowDive::Shadow,
    dive_leap: [50.0, 100.0, 65.0],
    landing_reach: 40.0,
    wait_line: 70.0,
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

/// À l'état prêt, sur le disque prévu quinze images plus loin : la frappe,
/// sinon le saut vers lui.
fn ready(m: &mut Match, j: usize, patience: i32) -> bool {
    m.predict_disc(15);
    if !strike_unlikely(m, j, patience) {
        let p = &mut m.players[j];
        p.anim_phase -= 40.0;
        p.substate = 0;
        p.state = 0x6e;
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
        return true;
    }
    leap(m, j, patience);
    false
}

/// La frappe (`0x6e`) : 40 de jauge, une chance sur `(niveau + 10) / 2`, le
/// disque qui arrivera juste devant, à hauteur de frappe et en descente, loin
/// dans le camp adverse. Rend vrai si le coup n'est pas joué.
fn strike_unlikely(m: &mut Match, j: usize, patience: i32) -> bool {
    let p = &m.players[j];
    let (x, y) = (p.x, p.y);
    p.anim_phase < 40.0
        || m.disc.settle_timer < patience
        || 1 < m.rand_mod(m.cpu_level + 10)
        || m.field_2c75
        || {
            let [tx, ty, tz] = m.ai_target;
            x - 90.0 > tx
                || x + 30.0 < tx
                || y - 50.0 > ty
                || y + 50.0 < ty
                || !(-50.0..=-10.0).contains(&tz)
        }
        || m.disc.vx <= 0.0
        || 0.0 < m.disc.vz
        || (m.cpu_level * 10) as f32 + m.center_x > m.ai_target[0]
}

/// Le saut vers un disque qui descend, entre 80 et 160, dans le camp
/// adverse : la frappe en l'air (100) y est prévue, 25 de jauge, à
/// `70 − 4 × niveau` pour cent. La décision continue ensuite.
fn leap(m: &mut Match, j: usize, patience: i32) {
    m.ai_distance = distance_to_target(m, j);
    let dist = m.ai_distance.abs();
    let leaps = 80.0 < dist
        && dist < 160.0
        && -80.0 <= m.ai_target[2]
        && m.disc.vz <= 0.0
        && m.center_x <= m.ai_target[0]
        && m.cpu_level * 4 + 30 <= m.rand_mod(100)
        && patience <= m.disc.settle_timer
        && !m.field_2c75
        && 25.0 <= m.players[j].anim_phase
        && 0.0 < m.disc.vx;
    if leaps {
        m.ai_move = 100;
        face_target(m, j);
        aim(m, j, &JUMP, Aim::Eight);
    }
}

/// Au rattrapage : le coup spécial ←→C (`0x96`), la jauge pleine, une fois
/// sur `2 × niveau + 2` ; sinon la relance C (`0x65`), 30 de jauge, avec un
/// lâcher tiré au hasard.
fn catch(m: &mut Match, j: usize) -> bool {
    if 100.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level * 2 + 2) == 0 {
        let p = &mut m.players[j];
        p.anim_phase -= 100.0;
        p.substate = 0;
        p.state = 0x96;
        return true;
    }
    if 30.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) < 2 {
        let p = &mut m.players[j];
        p.anim_phase -= 30.0;
        p.substate = 0;
        p.state = 0x65;
        m.ai_move = m.rand_mod(3);
        m.players[j].facing_scale = 1.0;
        return true;
    }
    false
}

/// En tenue : le super (`0x8c`), la jauge pleine, une fois sur `2 × niveau +
/// 2`, avec une variante parmi neuf ; sinon le lancer C (100), 30 de jauge,
/// avec un lâcher tiré au hasard.
fn hold(m: &mut Match, j: usize) -> bool {
    let (state, cost, variants) =
        if 100.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level * 2 + 2) == 0 {
            (0x8c, 100.0, 9)
        } else if 30.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level + 4) < 2 {
            (100, 30.0, 3)
        } else {
            return false;
        };
    let p = &mut m.players[j];
    p.anim_phase -= cost;
    p.substate = 0;
    p.state = state;
    (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
    p.facing_scale = 1.0;
    m.ai_move = m.rand_mod(variants);
    true
}

/// Mode `< 0x29`, le saut : la frappe en l'air (`0x78`) prévue au départ du
/// saut, après sa troisième image, en relançant l'élan de moitié.
fn jump(m: &mut Match, j: usize, _patience: i32) {
    if m.ai_move != 100 || m.players[j].substate <= 2 {
        return;
    }
    m.ai_move = 0;
    let p = &mut m.players[j];
    p.anim_phase -= 25.0;
    p.substate = 0;
    p.state = 0x78;
    p.speed = 2.0;
    p.vx *= 1.5;
    p.vy *= 1.5;
}
