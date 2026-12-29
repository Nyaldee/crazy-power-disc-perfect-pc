//! La physique d'un combattant (pour jet, `jet_physics`, `FUN_005457d0` pour
//! le joueur 0 ; `FUN_0055d1c0` pour le joueur 1) : appliquée après le
//! cerveau, elle déplace le joueur selon son état, le tient dans son camp,
//! fait retomber les sauts, et porte le disque tenu.
//!
//! Le camp du joueur 0 va de la ligne de but gauche au bord gauche du filet,
//! celui du joueur 1 du bord droit du filet à la ligne de but droite. Le
//! maintien dans le camp se fait de deux façons ([`Hold`]) : par la boîte de
//! portée (`reach_box`, posée en tête du cerveau, donc d'avant le
//! déplacement de l'image), ou par la position elle-même, à la marge du
//! bord. Les sortes et les deux joueurs ne le font pas toujours de la même
//! façon : là où ils diffèrent, le profil le dit ([`super::Holds`]).

use super::{Hold, P1DiveWalls, Rings, Skid, Wall, fx, profile_of, side};
use crate::engine::Match;

/// La gravité des sauts : retirée de `speed` chaque image.
const JUMP_GRAVITY: f32 = 0.7;

/// Les bords gauche et droit du camp du joueur `j`.
fn camp(m: &Match, j: usize) -> (f32, f32) {
    if j == 0 {
        (m.court_left, m.net_left)
    } else {
        (m.net_right, m.court_right)
    }
}

/// La marge de camp de la sorte du joueur `j`.
fn margin(m: &Match, j: usize) -> f32 {
    profile_of(m, j).physics.margin
}

/// Un bord dépassé par la boîte de portée ; `reached` : un bord atteint
/// compte.
fn hits(edge: f32, past: f32, reached: bool) -> bool {
    past < edge || (reached && past == edge)
}

pub fn box_left(m: &mut Match, j: usize, reached: bool) {
    let (left, _) = camp(m, j);
    let margin = margin(m, j);
    let p = &mut m.players[j];
    if hits(left, p.reach_box[0] as f32, reached) {
        p.x = left + margin;
    }
}

pub fn box_right(m: &mut Match, j: usize, reached: bool) {
    let (_, right) = camp(m, j);
    let margin = margin(m, j);
    let p = &mut m.players[j];
    if hits(p.reach_box[2] as f32, right, reached) {
        p.x = right - margin;
    }
}

/// Le plongeon arrêté contre le côté gauche de son camp y est ramené.
fn stuck_left(m: &mut Match, j: usize, wall: Wall) {
    match wall {
        Wall::Reached => box_left(m, j, true),
        Wall::Past => box_left(m, j, false),
        Wall::Inside => {
            let (left, _) = camp(m, j);
            let margin = margin(m, j);
            let p = &mut m.players[j];
            if left <= p.reach_box[0] as f32 {
                p.x = left + margin;
            }
        }
    }
}

/// Le même contre le côté droit.
fn stuck_right(m: &mut Match, j: usize, wall: Wall) {
    match wall {
        Wall::Reached => box_right(m, j, true),
        Wall::Past => box_right(m, j, false),
        Wall::Inside => {
            let (_, right) = camp(m, j);
            let margin = margin(m, j);
            let p = &mut m.players[j];
            if p.reach_box[2] as f32 <= right {
                p.x = right - margin;
            }
        }
    }
}

fn box_top(m: &mut Match, j: usize, reached: bool) {
    let margin = margin(m, j);
    let p = &mut m.players[j];
    if hits(m.court_top, p.reach_box[1] as f32, reached) {
        p.y = m.court_top + margin;
    }
}

fn box_bottom(m: &mut Match, j: usize, reached: bool) {
    let margin = margin(m, j);
    let p = &mut m.players[j];
    if hits(p.reach_box[3] as f32, m.court_bottom, reached) {
        p.y = m.court_bottom - margin;
    }
}

/// Les quatre bords par la boîte de portée, stricts.
pub fn box_clamp(m: &mut Match, j: usize) {
    hold(m, j, Hold::PAST);
}

/// Les côtés gauche et droit du camp, tenus selon `hold`.
fn hold_x(m: &mut Match, j: usize, hold: Hold) {
    match hold {
        Hold::Reach { reached_x, .. } => {
            box_left(m, j, reached_x);
            box_right(m, j, reached_x);
        }
        Hold::Position => {
            let (left, right) = camp(m, j);
            let margin = margin(m, j);
            let p = &mut m.players[j];
            if p.x - margin < left {
                p.x = left + margin;
            }
            if right < p.x + margin {
                p.x = right - margin;
            }
        }
        Hold::Free => {}
    }
}

/// Le haut et le bas du terrain, tenus selon `hold`.
fn hold_y(m: &mut Match, j: usize, hold: Hold) {
    match hold {
        Hold::Reach { reached_y, .. } => {
            box_top(m, j, reached_y);
            box_bottom(m, j, reached_y);
        }
        Hold::Position => {
            let (top, bottom) = (m.court_top, m.court_bottom);
            let margin = margin(m, j);
            let p = &mut m.players[j];
            if p.y - margin < top {
                p.y = top + margin;
            }
            if bottom < p.y + margin {
                p.y = bottom - margin;
            }
        }
        Hold::Free => {}
    }
}

/// Les quatre bords, tenus selon `hold`.
pub fn hold(m: &mut Match, j: usize, hold: Hold) {
    hold_x(m, j, hold);
    hold_y(m, j, hold);
}

/// Les quatre bords par la position, à la marge près.
pub fn position_clamp(m: &mut Match, j: usize) {
    hold(m, j, Hold::Position);
}

pub fn step(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.x += p.vx;
    p.y += p.vy;
}

/// La poussière de la réception d'un saut, les anneaux de la sorte
/// ([`super::Physics::landing_rings`]).
pub fn landing_dust(m: &mut Match, j: usize) {
    dust_rings(m, j, profile_of(m, j).physics.landing_rings);
}

/// Des anneaux de poussière sous le joueur, à 10°, 30°…
pub fn dust_rings(m: &mut Match, j: usize, rings: Rings) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    let [r, g, b] = rings.color;
    for i in 0..rings.count {
        let angle = (i * 20 + 10) as f32;
        fx(m, j, 0xf, 0, angle, x, y, z, 0.0, r, g, b);
    }
}

/// Un lancer tient le joueur dans son camp selon `hold`, après l'avoir fait
/// reculer chez les sortes qui reculent ([`super::Physics::throw_recoil`]).
pub fn throwing(m: &mut Match, j: usize, how: Hold) {
    if let (Some(keeps), true) = (profile_of(m, j).physics.throw_recoil, how != Hold::Free) {
        step(m, j);
        let p = &mut m.players[j];
        p.vx *= keeps;
        p.vy *= keeps;
    }
    hold(m, j, how);
}

/// Un saut qui retombe : rend vrai à l'image où il touche le sol (`z`
/// ramené à 0, `speed` à 0).
pub fn fall(m: &mut Match, j: usize) -> bool {
    let p = &mut m.players[j];
    p.speed -= JUMP_GRAVITY;
    p.z -= p.speed;
    if 0.0 <= p.z {
        p.z = 0.0;
        p.speed = 0.0;
        true
    } else {
        false
    }
}

/// Le disque suit le joueur qui le porte.
fn carry_disc(m: &mut Match, j: usize) {
    let p = &m.players[j];
    m.disc.x = p.x;
    m.disc.y = p.y;
    m.disc.z = p.z;
}

/// Les deux traces de pas, une image sur deux, d'un joueur poussé : devant
/// et derrière lui.
pub fn skid_marks(m: &mut Match, j: usize, skid: Skid) {
    if m.players[j].substate % 2 != 0 {
        return;
    }
    let s = if profile_of(m, j).physics.p1_mirrors_skids { side(j) } else { m.flair_side(j) };
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    for [dx, dy] in [skid.front, skid.back] {
        let ty = (m.rand_mod(4) - 2) as f32 + (y + dy);
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 0x10, 0, angle, x + dx * s, ty, z, 0.0, 1.0, 0.8, 0.6);
    }
}

/// Une image de la physique du joueur `j` : l'état propre à sa sorte
/// ([`super::Moves::physics`]) ou l'état commun, puis la jauge.
pub fn physics(m: &mut Match, j: usize) {
    if !(profile_of(m, j).moves.physics)(m, j) {
        common(m, j);
    }
    gauge(m, j);
}

/// Les états communs.
fn common(m: &mut Match, j: usize) {
    let physics = &profile_of(m, j).physics;
    let holds = &physics.holds;
    let sounds = &profile_of(m, j).voices.sounds;
    match m.players[j].state {
        0 => hold(m, j, holds.common[j]),
        0x27 => throwing(m, j, holds.base_throw[j]),
        0x28..=0x2b | 0x46 => throwing(m, j, holds.throws[j]),
        0x32 => hold(m, j, holds.parry[j]),
        0x33 => hold(m, j, holds.holding[j]),
        1..=8 => {
            step(m, j);
            position_clamp(m, j);
        }
        // Le saut (B), et le plané qui le prolonge chez certaines sortes :
        // il retombe à l'état 10. Certaines sortes s'y dirigent.
        9 | 0xb..=0x14 => {
            if let Some(nudge) = physics.air_control {
                let input = &m.input[j];
                let (up, down, right, left) = (input.up, input.down, input.right, input.left);
                let p = &mut m.players[j];
                if up {
                    p.y -= nudge;
                }
                if down {
                    p.y += nudge;
                }
                if right {
                    p.x += nudge;
                }
                if left {
                    p.x -= nudge;
                }
            }
            step(m, j);
            position_clamp(m, j);
            if fall(m, j) {
                let p = &mut m.players[j];
                p.substate = 0;
                p.state = 10;
                if physics.landing_shakes {
                    m.shake_b = 4;
                    m.shake_on = true;
                    m.shake_a = 4;
                }
                landing_dust(m, j);
                m.sounds.push(sounds.landing);
            }
        }
        0x15..=0x1c => dive(m, j),
        // Le plongeon arrêté contre un mur : il y reste collé.
        0x1e => stuck_left(m, j, holds.walls[j][0]),
        0x1f => stuck_right(m, j, holds.walls[j][1]),
        0x20 => box_top(m, j, true),
        0x21 => box_bottom(m, j, true),
        // Les relances depuis un rattrapage en l'air : le joueur retombe en
        // portant le disque ; s'il n'a pas encore lancé, il le tient au sol.
        0x2d | 0x2e | 0x47 => relaunch(m, j),
        // La poussée d'une réception de plongeon : elle ralentit de
        // `knock_x/y` et dure `knock_z` images.
        0x30 | 0x37..=0x3a => {
            m.players[j].x += m.players[j].vx;
            hold_x(m, j, Hold::PAST);
            m.players[j].y += m.players[j].vy;
            hold_y(m, j, Hold::PAST);
            let p = &mut m.players[j];
            p.vx -= p.knock_x;
            p.vy -= p.knock_y;
            carry_disc(m, j);
            m.players[j].knock_z -= 1.0;
        }
        // La poussée d'un rattrapage à l'arrêt : `substate` fois la vitesse,
        // décroissante.
        0x31 | 0x34 => {
            let p = &mut m.players[j];
            p.x += p.substate as f32 * p.vx;
            m.disc.x = p.x;
            hold_x(m, j, Hold::PAST);
            let p = &mut m.players[j];
            p.y += p.substate as f32 * p.vy;
            m.disc.y = p.y;
            hold_y(m, j, Hold::PAST);
            skid_marks(m, j, physics.slide_skid);
            m.players[j].substate -= 1;
        }
        // Le recul de la parade.
        0x35 => {
            let hold = holds.parried[j];
            let p = &mut m.players[j];
            p.x += p.substate as f32 * p.vx;
            hold_x(m, j, hold);
            let p = &mut m.players[j];
            p.y += p.substate as f32 * p.vy;
            hold_y(m, j, hold);
            skid_marks(m, j, physics.parried_skid);
            m.players[j].substate -= 1;
        }
        // Le rattrapage en l'air : il retombe en tenue.
        0x36 => {
            let hold = holds.air_catch[j];
            m.players[j].x += m.players[j].vx;
            let overrun = m.players[j].x;
            hold_x(m, j, hold);
            m.disc.x = if j == 1 && physics.p1_air_catch_overruns { overrun } else { m.players[j].x };
            m.players[j].y += m.players[j].vy;
            hold_y(m, j, hold);
            m.disc.y = m.players[j].y;
            let p = &mut m.players[j];
            p.speed -= JUMP_GRAVITY;
            p.z -= p.speed;
            m.disc.z = p.z;
            if 0.0 <= p.z {
                p.state = 0x33;
                p.z = 0.0;
                p.substate = 0;
                p.facing_scale = 1.0;
                m.disc.y = p.y;
                m.disc.z = -10.0;
                m.disc.state = 6;
                landing_dust(m, j);
                if physics.air_catch_lands_aloud {
                    m.sounds.push(sounds.landing);
                }
            }
        }
        // La ruée : elle ralentit de `knock_x`.
        0x3b => {
            let hold = holds.common[j];
            m.players[j].x += m.players[j].vx;
            hold_x(m, j, hold);
            m.players[j].y += m.players[j].vy;
            hold_y(m, j, hold);
            carry_disc(m, j);
            let p = &mut m.players[j];
            p.vx -= p.knock_x;
            p.vy -= p.knock_y;
        }
        // Projeté : il dérive de la moitié de l'élan reçu, monte puis retombe.
        0x3c => {
            let hold = holds.common[j];
            let p = &mut m.players[j];
            p.x += p.knock_x / 2.0;
            hold_x(m, j, hold);
            let p = &mut m.players[j];
            p.y += p.knock_y / 2.0;
            hold_y(m, j, hold);
            let p = &mut m.players[j];
            p.speed += JUMP_GRAVITY;
            p.z -= p.knock_z - p.speed;
            if 0.0 <= p.z {
                p.state = 0x3d;
                p.substate = 0;
                p.z = 0.0;
                p.speed = 0.0;
                landing_dust(m, j);
                m.sounds.push(sounds.crash);
            }
        }
        0x3d => bounce(m, j, holds.bounce[j]),
        99 => landing_fall(m, j),
        _ => {}
    }
}

/// Les relances depuis un rattrapage en l'air (`0x2d`, `0x2e`, `0x47`, et
/// le lâcher en l'air de la sorte 2) : le joueur retombe en portant le
/// disque ; s'il n'a pas encore lancé, il le tient au sol.
pub fn relaunch(m: &mut Match, j: usize) {
    let aloud = profile_of(m, j).physics.relaunch_lands_aloud;
    relaunch_with(m, j, aloud);
}

/// La relance, avec ou sans le son de la réception (`3`).
pub fn relaunch_with(m: &mut Match, j: usize, aloud: bool) {
    relaunch_under(m, j, JUMP_GRAVITY, aloud);
}

/// La relance sans pesanteur ni son : le joueur garde son élan vertical.
pub fn relaunch_adrift(m: &mut Match, j: usize) {
    relaunch_under(m, j, 0.0, false);
}

fn relaunch_under(m: &mut Match, j: usize, gravity: f32, aloud: bool) {
    let profile = profile_of(m, j);
    let hold = profile.physics.holds.relaunch[j];
    m.players[j].x += m.players[j].vx;
    hold_x_right_first(m, j, hold);
    m.players[j].y += m.players[j].vy;
    hold_y_bottom_first(m, j, hold);
    let p = &mut m.players[j];
    p.speed -= gravity;
    p.z -= p.speed;
    if p.substate < 0xb {
        m.disc.x = p.x;
        m.disc.y = p.y;
    }
    if 0.0 <= m.players[j].z {
        let p = &mut m.players[j];
        p.z = 0.0;
        p.speed = 0.0;
        landing_dust(m, j);
        if aloud {
            m.sounds.push(profile.voices.sounds.landing);
        }
        let p = &mut m.players[j];
        if p.substate < 0xc {
            p.state = 0x33;
            m.disc.z = -10.0;
            m.disc.y = p.y;
            m.disc.state = 6;
        } else {
            p.state = 10;
        }
        p.facing_scale = 1.0;
    }
}

/// Les côtés, la ligne de droite d'abord (l'ordre des relances).
fn hold_x_right_first(m: &mut Match, j: usize, hold: Hold) {
    match hold {
        Hold::Reach { reached_x, .. } => {
            box_right(m, j, reached_x);
            box_left(m, j, reached_x);
        }
        Hold::Position | Hold::Free => hold_x(m, j, hold),
    }
}

/// Le haut et le bas, le bas d'abord (l'ordre des relances).
fn hold_y_bottom_first(m: &mut Match, j: usize, hold: Hold) {
    match hold {
        Hold::Reach { reached_y, .. } => {
            box_bottom(m, j, reached_y);
            box_top(m, j, reached_y);
        }
        Hold::Position | Hold::Free => hold_y(m, j, hold),
    }
}

/// Une retombée sans réception de disque : le joueur reprend (`10`) au sol,
/// dans sa poussière.
pub fn landing_fall(m: &mut Match, j: usize) {
    if fall_back(m, j) {
        landing_dust(m, j);
    }
}

/// [`landing_fall`] sans la poussière ; dit s'il a touché le sol.
pub fn fall_back(m: &mut Match, j: usize) -> bool {
    step(m, j);
    position_clamp(m, j);
    let landed = fall(m, j);
    if landed {
        let p = &mut m.players[j];
        p.substate = 0;
        p.state = 10;
    }
    landed
}

/// Après l'état, la jauge suit la phase d'animation, tenue entre 0 et 100.
fn gauge(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.anim_phase = p.anim_phase.clamp(0.0, 100.0);
    p.gauge = p.anim_phase / 100.0;
}

/// Le plongeon : il ralentit dès la 3e image ; tant qu'il dure, un mur
/// heurté l'arrête (`0x1e..0x21`), avec un éclat.
fn dive(m: &mut Match, j: usize) {
    if 1 < m.players[j].substate {
        let drag = profile_of(m, j).physics.dive_drag;
        let p = &mut m.players[j];
        p.vx *= drag;
        p.vy *= drag;
        box_clamp(m, j);
        step(m, j);
    }
    if 0xb <= m.players[j].substate {
        return;
    }
    if j == 0 {
        dive_walls_left_camp(m, j);
    } else {
        dive_walls_right_camp(m, j);
    }
}

/// Les murs du joueur 0 : un seul heurté par image, d'abord sa ligne de but,
/// puis le filet, le haut et le bas. Le filet vibre.
fn dive_walls_left_camp(m: &mut Match, j: usize) {
    let (left, right) = camp(m, j);
    let margin = margin(m, j);
    let p = &m.players[j];
    let (reach, state) = (p.reach_box, p.state);
    if (reach[0] as f32) < left {
        if matches!(state, 0x15 | 0x19 | 0x1b) {
            stop_dive(m, j, left + margin, 0x1e);
        }
    } else if right < reach[2] as f32 {
        if matches!(state, 0x16 | 0x1a | 0x1c) {
            stop_dive(m, j, right - margin, 0x1f);
            m.bump_net = 10;
        }
    } else {
        dive_top_bottom(m, j, reach);
    }
}

/// Les murs du joueur 1 : d'abord le filet ou sa ligne de but, puis, dans la
/// même image, le haut ou le bas ([`P1DiveWalls`]).
fn dive_walls_right_camp(m: &mut Match, j: usize) {
    let P1DiveWalls { states: [at_net, at_goal], net_shakes } = profile_of(m, j).physics.p1_dive_walls;
    let (left, right) = camp(m, j);
    let margin = margin(m, j);
    let p = &m.players[j];
    let (reach, state) = (p.reach_box, p.state);
    if left <= reach[0] as f32 {
        if right < reach[2] as f32 && matches!(state, 0x16 | 0x1a | 0x1c) {
            stop_dive(m, j, right - margin, at_goal);
            if !net_shakes {
                m.bump_net = 10;
            }
        }
    } else if matches!(state, 0x15 | 0x19 | 0x1b) {
        stop_dive(m, j, left + margin, at_net);
        if net_shakes {
            m.bump_net = 10;
        }
    }
    dive_top_bottom(m, j, reach);
}

fn stop_dive(m: &mut Match, j: usize, x: f32, state: i32) {
    let p = &mut m.players[j];
    p.x = x;
    p.substate = 0;
    p.state = state;
    m.sounds.push(0xe6);
}

fn dive_top_bottom(m: &mut Match, j: usize, reach: [i32; 4]) {
    let margin = margin(m, j);
    if (reach[1] as f32) < m.court_top {
        let p = &mut m.players[j];
        p.y = m.court_top + margin;
        p.substate = 0;
        p.state = 0x20;
        m.bump_top = 10;
        m.sounds.push(0xe6);
    } else if m.court_bottom < reach[3] as f32 {
        let p = &mut m.players[j];
        p.y = m.court_bottom - margin;
        p.substate = 0;
        p.state = 0x21;
        m.bump_bottom = 10;
        m.sounds.push(0xe6);
    }
}

/// Au sol après la projection : un rebond (images 3 et 4), puis la force du
/// coup se recompose à la 11e image et fixe la durée avant la reprise.
fn bounce(m: &mut Match, j: usize, hold: Hold) {
    let substate = m.players[j].substate;
    if substate <= 2 {
        return;
    }
    if substate < 5 {
        let p = &mut m.players[j];
        p.x += p.knock_x / 6.0;
        hold_x(m, j, hold);
        let p = &mut m.players[j];
        p.y += p.knock_y / 6.0;
        hold_y(m, j, hold);
        let p = &mut m.players[j];
        p.speed += JUMP_GRAVITY;
        p.z -= p.knock_z / 4.0 - p.speed;
        p.substate = 3;
        if 0.0 <= p.z {
            p.substate = 4;
            p.z = 0.0;
            landing_dust(m, j);
        }
    } else if 9 < substate {
        let p = &mut m.players[j];
        if substate == 10 {
            // La durée : la somme des valeurs absolues de l'élan reçu.
            if p.knock_x <= 0.0 {
                p.knock_x = -p.knock_x;
            }
            if 0.0 < p.knock_y {
                p.knock_x += p.knock_y;
            } else {
                p.knock_x -= p.knock_y;
            }
            if 0.0 < p.knock_z {
                p.knock_x += p.knock_z;
            } else {
                p.knock_x -= p.knock_z;
            }
        } else if (p.knock_x as i32) <= substate {
            p.knock_x = 0.0;
            p.knock_y = 0.0;
            p.knock_z = 0.0;
            p.state = 10;
            p.substate = 0;
            p.z = 0.0;
            p.speed = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fighter::brain::control;
    use crate::engine::jet::players;
    use crate::input::Buttons;

    fn arena() -> Match {
        let mut m = Match::new(players(), crate::rng::Rng::new(1));
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.court_top = 140.0;
        m.court_bottom = 420.0;
        m.net_left = 300.0;
        m.net_right = 340.0;
        m.center_x = 320.0;
        m.players[0].x = 150.0;
        m.players[0].y = 280.0;
        m.players[1].x = 490.0;
        m.players[1].y = 280.0;
        m
    }

    fn frame(m: &mut Match, j: usize) {
        control(m, j);
        physics(m, j);
    }

    #[test]
    fn b_est_un_saut_qui_retombe() {
        let mut m = arena();
        m.input[0] = Buttons {
            b: true,
            right: true,
            ..Buttons::default()
        };
        frame(&mut m, 0);
        assert_eq!(m.players[0].state, 0xd);
        m.input[0] = Buttons::default();
        let mut peak = 0.0f32;
        for _ in 0..60 {
            frame(&mut m, 0);
            peak = peak.min(m.players[0].z);
            if m.players[0].state == 10 {
                break;
            }
        }
        assert_eq!(m.players[0].state, 10, "retombé");
        assert!(peak < -50.0, "monté haut : {peak}");
        assert!(m.sounds.flush().contains(&3));
    }

    #[test]
    fn la_marche_bute_sur_le_filet() {
        let mut m = arena();
        m.players[0].x = 265.0;
        m.input[0] = Buttons {
            right: true,
            ..Buttons::default()
        };
        for _ in 0..20 {
            frame(&mut m, 0);
        }
        assert_eq!(m.players[0].x, 270.0, "30 avant le bord du filet");
    }

    #[test]
    fn le_joueur_1_bute_sur_l_autre_bord_du_filet() {
        let mut m = arena();
        m.players[1].x = 375.0;
        m.input[1] = Buttons {
            left: true,
            ..Buttons::default()
        };
        for _ in 0..20 {
            frame(&mut m, 1);
        }
        assert_eq!(m.players[1].x, 370.0, "30 après le bord droit du filet");
    }

    #[test]
    fn le_plongeon_s_arrete_contre_le_mur_du_haut() {
        let mut m = arena();
        m.players[0].y = 180.0;
        m.input[0] = Buttons {
            a: true,
            up: true,
            ..Buttons::default()
        };
        frame(&mut m, 0);
        m.input[0] = Buttons::default();
        for _ in 0..10 {
            frame(&mut m, 0);
            if m.players[0].state == 0x20 {
                break;
            }
        }
        assert_eq!(m.players[0].state, 0x20);
        assert_eq!(m.bump_top, 10);
    }

    #[test]
    fn jet_tient_ses_lancers_par_la_boite_au_joueur_0_par_la_position_au_joueur_1() {
        let mut m = arena();
        // Les deux joueurs trop près du filet, mais leur boîte de portée
        // (celle d'avant le déplacement) encore dans le camp.
        m.players[0].x = 280.0;
        m.players[0].reach_box = [200, 250, 260, 310];
        m.players[1].x = 360.0;
        m.players[1].reach_box = [380, 250, 440, 310];
        for j in 0..2 {
            m.players[j].state = 0x27;
            physics(&mut m, j);
        }
        assert_eq!(m.players[0].x, 280.0, "la boîte ne dépasse pas");
        assert_eq!(m.players[1].x, 370.0, "30 après le bord droit du filet");
    }

    #[test]
    fn la_jauge_est_bornee() {
        let mut m = arena();
        m.players[0].anim_phase = 150.0;
        physics(&mut m, 0);
        assert_eq!((m.players[0].anim_phase, m.players[0].gauge), (100.0, 1.0));
    }
}
