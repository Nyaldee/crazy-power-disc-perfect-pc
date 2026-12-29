//! La physique des coups de la sorte 9 (cas de `FUN_007eef40` et
//! `FUN_00808a20`, les mêmes pour les deux joueurs).

use crate::engine::Match;
use crate::engine::fighter::physics::{box_clamp, fall, hold, landing_dust, position_clamp, relaunch, step};
use crate::engine::fighter::{Hold, fx, profile_of};

/// Les états de coup de la sorte 9 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        100 => curve_leap(m, j),
        // Le tir qui revient, la bombe, le mur et les rayons la laissent sur
        // place.
        0x6e | 0x8c | 0x96 | 0xaa | 0xab => box_clamp(m, j),
        0x78..=0x7a => vanish(m, j),
        // La frappe retombe comme une relance.
        0x7b => relaunch(m, j),
        0x82 | 0x83 | 0xa0 => {
            if airborne(m, j, 10) {
                landing_dust(m, j);
            }
        }
        0xac => {
            if airborne(m, j, 0xaa) {
                landing_shock(m, j);
            }
        }
        _ => return false,
    }
    true
}

/// L'atterrissage dans l'état `state`, à grand bruit.
fn land(m: &mut Match, j: usize, state: i32) {
    let p = &mut m.players[j];
    (p.z, p.speed) = (0.0, 0.0);
    p.substate = 0;
    p.state = state;
    m.sounds.push(profile_of(m, j).voices.sounds.landing);
}

/// Un saut, qui finit dans l'état `state` ; vrai à l'image où il se pose.
fn airborne(m: &mut Match, j: usize, state: i32) -> bool {
    step(m, j);
    position_clamp(m, j);
    let landed = fall(m, j);
    if landed {
        land(m, j, state);
    }
    landed
}

/// Les deux anneaux du bond des rayons.
fn landing_shock(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    for size in [40.0, 60.0] {
        fx(m, j, 0xf, 0, size, x, y, z, 0.0, 1.0, 0.8, 0.6);
    }
}

/// La boucle : le disque lancé, elle recule d'un petit saut.
fn curve_leap(m: &mut Match, j: usize) {
    if 0xc < m.players[j].substate {
        step(m, j);
        let p = &mut m.players[j];
        p.z -= p.speed;
        p.speed -= 0.3;
    }
    position_clamp(m, j);
    if 0.0 < m.players[j].z {
        land(m, j, 10);
        landing_dust(m, j);
    }
}

/// La téléportation : suspendue en l'air, elle emporte le disque. Elle est
/// tenue dès qu'elle atteint le but ou le filet.
fn vanish(m: &mut Match, j: usize) {
    hold(m, j, Hold::Reach { reached_x: true, reached_y: false });
    let p = &m.players[j];
    (m.disc.x, m.disc.y) = (p.x, p.y);
}
