//! Le super de la sorte 2 (←→C en tenue, 100 de jauge) : la partie se fige,
//! le disque part lentement (`0x6c`, [`super::disc`]) en accélérant, et la
//! sorte 2 le suit (`0x8d`). C l'arrête net (`0x94`, disque `0x6e`) ; elle
//! le charge tant que C reste tenu (`0x93`, deux secondes au plus), puis le
//! relance (`0x8e`), ou le fait sauter de 100 vers le haut (`0x91`) ou le bas
//! (`0x92`) avant de le relancer. Le disque garde sa vitesse d'un arrêt à
//! l'autre. Dès qu'il n'est plus ni lancé ni arrêté (un but, un renvoi), elle
//! retombe dans l'état `10`. L'ordinateur arrête le disque, le charge et
//! choisit sa relance au hasard.
//!
//! Les états `0x8f` et `0x90` du jeu (relancer le disque de 100 plus haut,
//! ou à hauteur de sol) ne sont atteints par aucun code exporté, ni
//! cerveaux, ni lecture des entrées, ni disque, ni ordinateur : ils ne sont
//! pas portés.

use super::specials::{Burst, flares, heading, launch_trail, shatter};
use crate::engine::effects;
use crate::engine::fighter::{cpu_move, decide, decide_as, fx, side};
use crate::engine::{Match, math, overlays};

/// La traînée du joueur pendant tout le super : quinze entrées.
fn trail(m: &mut Match, j: usize) {
    m.mark_trail(j, 0xf);
}

/// Le disque perdu (ni lancé ni arrêté) : le super s'interrompt.
fn drop_if_lost(m: &mut Match, j: usize) {
    if m.disc.state != 0x6c && m.disc.state != 0x6e {
        let p = &mut m.players[j];
        p.state = 10;
        p.substate = 0;
        p.facing_scale = 1.0;
    }
}

/// État `0x8c` : la bannière, la partie figée 40 images ; à la 11e image le
/// disque part, et la sorte 2 passe à la suite après la 24e.
pub fn launch(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    trail(m, j);
    if m.players[j].substate == 1 {
        m.sounds.push(9);
        m.sounds.push(99);
        overlays::banner(m, j);
        m.freeze += 0x28;
    }
    if m.players[j].substate == 4 {
        m.sounds.push(0x54);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        throw(m, j);
    }
    let p = &mut m.players[j];
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 0x8d;
        p.substate = 0;
    }
}

/// Le disque du super, posé 45 devant, part à 3 vers l'adversaire.
fn throw(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y) = (m.players[j].x, m.players[j].y);
    launch_trail(m);
    let pace = math::polar(0.0, 3.0).0 * s;
    let d = &mut m.disc;
    d.x = x + 45.0 * s;
    d.y = y;
    d.state = 0x6c;
    d.z = -10.0;
    d.vx = pace;
    d.vy = 0.0;
    d.momentum = [pace, 0.0, 8.0];
    let trail_angle = if 0.0 <= d.vx { 0.0 } else { 180.0 };
    let (dx, dy) = (d.x, d.y);
    m.fx_spawn(5, 0, trail_angle, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    glows(m, j);
    let ahead = heading(j);
    fx(
        m,
        j,
        0xd,
        0,
        ahead,
        x - 20.0 * s,
        y + 10.0,
        0.0,
        0.0,
        0.2,
        0.4,
        1.0,
    );
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 3) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
    }
    fx(
        m,
        j,
        3,
        1,
        0.0,
        x + 60.0 * s,
        y - 10.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
    );
    flares(m, j);
    fx(
        m,
        j,
        0xd,
        0,
        ahead,
        x - 20.0 * s,
        y + 10.0,
        0.0,
        0.0,
        0.2,
        0.4,
        1.0,
    );
    fx(m, j, 0x12, 0, ahead, x, y, 0.0, 0.0, 1.0, 0.7, 0.4);
    rays(m, j, Shift::Up);
    rays(m, j, Shift::Down);
}

/// Les deux lueurs de la scène autour du disque qui part.
fn glows(m: &mut Match, j: usize) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x1e, 0, heading(j), x, y, z, 0.0, 1.0, 0.8, 0.4);
    m.fx_spawn(0x21, 0, heading(j), x, y, z, 0.0, 1.0, 0.8, 1.0);
}

/// Le rayon `0x22` d'un côté : vers le haut à −360° (360° pour le joueur 1),
/// vers le bas à 180° (0°).
fn rays(m: &mut Match, j: usize, side_of: Shift) {
    let angle = match side_of {
        Shift::Up => -360.0 * side(j),
        _ => 180.0 - heading(j),
    };
    let (x, y) = (m.players[j].x, m.players[j].y);
    fx(m, j, 0x22, 0, angle, x, y - 10.0, 0.0, 0.0, 0.6, 0.7, 1.0);
}

/// État `0x8d` : la sorte 2 suit son disque ; C l'arrête (la commande est
/// lue au mode `0x33`, [`super::commands`] ; l'ordinateur décide au mode
/// `0x6e`, [`super::cpu`]).
pub fn follow(m: &mut Match, j: usize) {
    decide_as(m, 0x33, 0x6e, j);
    trail(m, j);
    m.players[j].substate += 1;
    drop_if_lost(m, j);
}

/// État `0x94` : à la 4e image, le disque s'arrête (`0x6e`, sans ombre) et
/// perd sa traînée de lancer ; à la 8e, la charge commence.
pub fn stop(m: &mut Match, j: usize) {
    m.players[j].substate += 1;
    decide(m, 99999, j);
    trail(m, j);
    if m.players[j].substate == 4 {
        m.fx.remove_first(5, effects::SCENE);
        m.disc.state = 0x6e;
        m.disc.no_shadow = true;
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        let angle = if j == 0 { 60.0 } else { 120.0 };
        fx(m, j, 0x15, 0, angle, x, y, z, 0.0, 1.0, 1.0, 1.0);
        for _ in 0..2 {
            let angle = m.rand_mod(180) as f32 - 90.0;
            m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
        }
        m.fx_spawn(0x20, 0, 0.0, x, y, z, 0.0, 1.0, 1.0, 1.0);
    }
    let p = &mut m.players[j];
    if p.substate == 8 {
        p.substate = 0;
        p.state = 0x93;
    }
    drop_if_lost(m, j);
}

/// État `0x93` : la charge, un halo toutes les dix images. C lâché, ou passé
/// la 60e image, l'écran tremble et la relance part dans la direction tenue.
/// L'ordinateur lâche C à chaque image avec `niveau + 5` chances sur 100, et
/// tire sa relance au hasard. Seul le joueur 0 remet le compteur du disque à
/// zéro.
pub fn charge(m: &mut Match, j: usize) {
    decide(m, 999999, j);
    trail(m, j);
    if m.players[j].substate % 10 == 0 {
        flares(m, j);
        let blue = m.rand_mod(10) as f32 * 0.1;
        let angle = m.rand_mod(360) as f32;
        let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
        fx(m, j, 0x1d, 0, angle, x, y, z, 0.0, 0.3, 0.3, blue);
    }
    let cpu = cpu_move(m, j).is_some();
    let released = if cpu {
        m.rand_mod(100) <= m.cpu_level + 4
    } else {
        !m.players[j].held[2]
    };
    if released || 0x3b < m.players[j].substate {
        m.players[j].substate = 0;
        m.shake_b = 6;
        m.shake_on = true;
        m.shake_a = 6;
        if j == 0 {
            m.disc.settle_timer = 0;
        }
        let input = m.input[j];
        m.players[j].state = if cpu {
            [0x91, 0x92, 0x8e][m.rand_mod(3) as usize]
        } else if input.up {
            0x91
        } else if input.down {
            0x92
        } else {
            0x8e
        };
        flares(m, j);
    }
    m.players[j].substate += 1;
    drop_if_lost(m, j);
}

/// Le décalage du disque relancé.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shift {
    None,
    Up,
    Down,
}

/// États `0x8e`, `0x91`, `0x92` : la relance, à la 5e image, dans une
/// gerbe d'éclats ; la sorte 2 se remet à suivre le disque à la 15e.
pub fn relaunch(m: &mut Match, j: usize, shift: Shift) {
    decide(m, 99999, j);
    trail(m, j);
    if m.players[j].substate == 1 {
        m.sounds.push(0x53);
        m.sounds.push(0x58);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 5 {
        relaunch_disc(m, j, shift);
    }
    let p = &mut m.players[j];
    if p.substate == 0xf {
        p.substate = 0;
        p.state = 0x8d;
    }
    drop_if_lost(m, j);
}

/// Le disque relancé repart (`0x6c`) avec sa vitesse d'avant l'arrêt, sauté
/// de 100 s'il le faut. Seule la relance droite du joueur 0 remet
/// son compteur à zéro.
fn relaunch_disc(m: &mut Match, j: usize, shift: Shift) {
    let d = &mut m.disc;
    match shift {
        Shift::None if j == 0 => d.settle_timer = 0,
        Shift::None => {}
        Shift::Up => d.y -= 100.0,
        Shift::Down => d.y += 100.0,
    }
    d.state = 0x6c;
    let (x, y, z) = (d.x, d.y, d.z);
    let turn = m.flair_angle(j, 0.0);
    m.fx_spawn(5, 0, turn, x - 400.0, y, 0.0, 0.0, 0.0, 0.0, 0.0);
    glows(m, j);
    for _ in 0..6 {
        let angle = m.rand_mod(360) as f32;
        m.fx_spawn(9, 0, angle, x, y, z, 0.0, 0.4, 0.8, 1.0);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
    // Comme dans le jeu, le joueur 1 tire autrement les éclats du saut vers
    // le bas : angle de 90 à 269°, vitesse en x de −9 à 2.
    let (base, drift) = if j == 1 && shift == Shift::Down {
        (90.0, 9.0)
    } else {
        (-90.0, 6.0)
    };
    let burst = Burst {
        turn: base,
        vx: (12, drift),
        vy: (12, 6.0),
        drop: 12,
    };
    shatter(m, effects::SCENE, 20, (x, y, z), burst);
    if shift != Shift::None {
        rays(m, j, shift);
    }
}
