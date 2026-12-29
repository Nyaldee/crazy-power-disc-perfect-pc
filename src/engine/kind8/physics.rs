//! La physique des coups de la sorte 8 (cas de `FUN_0078d360` et
//! `FUN_007a4a80`, les mêmes pour les deux joueurs).

use crate::engine::Match;
use crate::engine::fighter::physics::{box_clamp, landing_dust, position_clamp, relaunch, step};

/// Les états de coup de la sorte 8 ; faux pour un état commun.
pub fn physics(m: &mut Match, j: usize) -> bool {
    match m.players[j].state {
        // Le tir lent, le vent et la tornade la laissent sur place.
        100 | 0x6e..=0x70 | 0x8c => box_clamp(m, j),
        // Le rebond et le disque téléguidé retombent comme une relance.
        0x78 | 0x96 => relaunch(m, j),
        0x97 => float(m, j),
        0xbe..=0xc6 => hover(m, j),
        0xca => victory_flight(m, j),
        _ => return false,
    }
    true
}

/// Le téléguidage : elle rejoint 80 de hauteur, et s'y maintient sur son vol
/// dirigé ([`hover`]).
fn float(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    if -80.0 < p.z {
        p.z -= 1.0;
    }
    if p.z < -80.0 {
        p.z += 1.0;
    }
    hover(m, j);
}

/// Le vol dirigé : son élan s'use d'un vingtième par image ; elle monte tant
/// qu'il lui reste de l'élan vertical, puis descend de 0,2 par image jusqu'à
/// se poser.
fn hover(m: &mut Match, j: usize) {
    step(m, j);
    let p = &mut m.players[j];
    p.vx *= 0.95;
    p.vy *= 0.95;
    position_clamp(m, j);
    let p = &mut m.players[j];
    if 0.0 <= p.speed {
        p.speed -= 0.7;
        p.z -= p.speed;
    } else {
        p.z += 0.2;
    }
    if 0.0 <= p.z {
        p.z = 0.0;
        p.substate = 0;
        p.speed = 0.0;
        p.state = 10;
        landing_dust(m, j);
        m.sounds.push(3);
    }
}

/// La victoire du match : elle s'envole, plane et se repose. Au sol, son
/// sous-état saute à 1000, la fin de la pose.
fn victory_flight(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    if (3..1000).contains(&p.substate) {
        p.z -= p.speed;
        p.speed -= if p.speed < 0.0 { 0.1 } else { 0.2 };
    }
    if 1.0 < p.z {
        p.z = 1.0;
        p.substate = 1000;
    }
}
