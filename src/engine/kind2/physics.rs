//! La physique des coups de la sorte 2 (cas de `FUN_004d1880` et
//! `FUN_004f21d0`).

use crate::engine::Match;
use crate::engine::fighter::physics::{fall_back, relaunch, relaunch_with};
use crate::engine::fighter::{fx, profile_of};

/// La vitesse de la ruée, bornée de part et d'autre.
const RUSH_SPEED: f32 = 6.0;
/// La même en l'air.
const AIR_RUSH_SPEED: f32 = 4.0;
/// La pesanteur de la ruée en l'air.
const AIR_RUSH_GRAVITY: f32 = 0.56;

/// Les états de coup de la sorte 2 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        100 | 0x65 | 0x6a | 0x6b => rush(m, j),
        // L'élan du disque cueilli : le joueur est d'abord tenu dans son
        // camp, puis avance.
        0x69 => {
            hold_in_camp(m, j, false);
            let p = &mut m.players[j];
            p.x += p.vx;
            p.y += p.vy;
        }
        0x6e => air_rush(m, j, 100, true),
        0x6f => air_rush(m, j, 0x65, true),
        0x73 => air_rush(m, j, 0x69, false),
        // Le lâcher en l'air retombe comme une relance.
        0x70 => relaunch(m, j),
        // Le rebond au rattrapage retombe comme une relance, sans bruit.
        0x78 => relaunch_with(m, j, false),
        0x96 | 0x98 => remote_jump(m, j),
        // L'attente en l'air du joueur 1 retombe dans un anneau droit.
        99 if j == 1 => {
            if fall_back(m, j) {
                let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
                fx(m, j, 0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
            }
        }
        _ => return false,
    }
    true
}

/// La ruée avance, sa vitesse bornée à ±6 (sauf à son entrée, `0x6a` et
/// `0x6b`), et rebondit contre le filet.
fn rush(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.x += p.vx;
    p.y += p.vy;
    if p.state == 100 || p.state == 0x65 {
        p.vx = p.vx.clamp(-RUSH_SPEED, RUSH_SPEED);
        p.vy = p.vy.clamp(-RUSH_SPEED, RUSH_SPEED);
    }
    hold_in_camp(m, j, true);
}

/// Tient le joueur dans son camp, à la marge du profil de chaque bord. Si
/// `bounces`, le filet le renvoie : il repart à 30 vers son propre but et
/// reprend l'entrée de son état (`0x6a`, `0x6b`), dans un bruit de choc.
/// Le joueur 0 bute d'abord sur son mur puis sur le filet, le joueur 1
/// l'inverse. Comme dans le jeu, tout état autre que 100 passe en `0x6b`,
/// même l'entrée sans disque `0x6a` qui rebondit encore.
fn hold_in_camp(m: &mut Match, j: usize, bounces: bool) {
    let margin = profile_of(m, j).physics.margin;
    if j == 0 {
        let p = &mut m.players[0];
        if p.x - margin < m.court_left {
            p.x = m.court_left + margin;
        }
        if m.net_left < p.x + margin {
            if bounces {
                bounce(m, 0, -30.0);
            }
            m.players[0].x = m.net_left - margin;
        }
    } else {
        if m.players[1].x - margin < m.net_right {
            if bounces {
                bounce(m, 1, 30.0);
            }
            m.players[1].x = m.net_right + margin;
        }
        let p = &mut m.players[1];
        if m.court_right < p.x + margin {
            p.x = m.court_right - margin;
        }
    }
    let p = &mut m.players[j];
    if p.y - margin < m.court_top {
        p.y = m.court_top + margin;
    }
    if m.court_bottom < p.y + margin {
        p.y = m.court_bottom - margin;
    }
}

fn bounce(m: &mut Match, j: usize, vx: f32) {
    m.bump_net = 10;
    m.sounds.push(0xe6);
    let p = &mut m.players[j];
    p.vx = vx;
    p.substate = 0;
    p.state = if p.state == 100 { 0x6a } else { 0x6b };
}

/// La ruée en l'air (`0x6e`, `0x6f`, et `0x73` qui emporte le disque
/// cueilli) : tenue dans son camp, elle avance puis tombe, son élan perdant
/// 0,56 par image, et jamais plus de 1 une fois négatif. Sa vitesse est
/// bornée à ±4 si `bounded` (pas quand elle emporte le disque). Elle atterrit
/// dans l'état `landing`, celui du sol, dans une lueur.
fn air_rush(m: &mut Match, j: usize, landing: i32, bounded: bool) {
    hold_in_camp(m, j, false);
    let p = &mut m.players[j];
    p.x += p.vx;
    p.y += p.vy;
    p.speed = if p.speed < 0.0 {
        -1.0
    } else {
        p.speed - AIR_RUSH_GRAVITY
    };
    p.z -= p.speed;
    if bounded {
        p.vx = p.vx.clamp(-AIR_RUSH_SPEED, AIR_RUSH_SPEED);
        p.vy = p.vy.clamp(-AIR_RUSH_SPEED, AIR_RUSH_SPEED);
    }
    if 0.0 <= p.z {
        p.z = 0.0;
        p.speed = 0.0;
        p.state = landing;
        let (x, y) = (p.x, p.y);
        fx(m, j, 0xf, 0, 50.0, x, y, 0.0, 0.0, 1.0, 0.8, 0.6);
    }
}

/// Le bond et la chute du disque téléguidé (`0x96`, `0x98`) : tenue dans
/// son camp, la sorte 2 monte puis retombe (pesanteur 0,7) ; à l'atterrissage,
/// elle se relève (`10`) dans une lueur.
fn remote_jump(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.x += p.vx;
    p.y += p.vy;
    hold_in_camp(m, j, false);
    let p = &mut m.players[j];
    p.speed -= 0.7;
    p.z -= p.speed;
    if 0.0 <= p.z {
        p.z = 0.0;
        p.substate = 0;
        p.speed = 0.0;
        p.state = 10;
        let (x, y, z) = (p.x, p.y, p.z);
        fx(m, j, 0xf, 0, 10.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    }
}
