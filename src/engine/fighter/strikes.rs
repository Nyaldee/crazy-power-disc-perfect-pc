//! Les outils communs des coups spéciaux : leur mise en scène, leurs éclats,
//! leur paiement et leur fin. Chaque sorte en a sa copie dans le jeu, à
//! l'identique.

use crate::engine::fighter::resolve::pay;
use crate::engine::fighter::{cpu_move, decide, fx, side};
use crate::engine::{Match, overlays};

/// Le bleu des gerbes et des éclairs de lâcher.
pub const BLUE: [f32; 3] = [0.2, 0.4, 1.0];

/// Le début commun de ses coups : la lecture des entrées et la traînée.
pub fn begin(m: &mut Match, j: usize, trail: i32) {
    decide(m, 99999, j);
    m.mark_trail(j, trail);
}

/// L'une de `voices` : la seconde une fois sur `odds`.
pub fn cry(m: &mut Match, voices: [u32; 2], odds: i32) {
    let voice = voices[usize::from(m.rand_mod(odds) == 0)];
    m.sounds.push(voice);
}

/// C est-il tenu ? L'ordinateur ne charge pas ses coups.
pub fn charging(m: &Match, j: usize) -> bool {
    cpu_move(m, j).is_none() && m.players[j].held[2]
}

/// La mise en scène des deux coups les plus chers : la bannière, et la
/// partie figée 40 images.
pub fn announce(m: &mut Match, j: usize, voice: u32) {
    m.sounds.push(9);
    m.sounds.push(voice);
    overlays::banner(m, j);
    m.freeze += 0x28;
}

/// La traînée du disque effacée, puis `length` entrées, une image sur
/// `step`.
pub fn trail(m: &mut Match, length: i32, step: i32) {
    m.reset_disc_trail();
    m.disc_trail_length = length;
    m.disc_trail_step = step;
}

/// L'éclair d'un lâcher droit, au sol derrière elle.
pub fn ground_streak(m: &mut Match, j: usize) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    let turn = if j == 0 { 0.0 } else { 180.0 };
    let [r, g, b] = BLUE;
    fx(
        m,
        j,
        0xd,
        0,
        turn,
        x - 20.0 * side(j),
        y + 10.0,
        0.0,
        0.0,
        r,
        g,
        b,
    );
}

/// Une gerbe de `count` particules en tous sens, de vitesse tirée sous 20 et
/// d'élan vertical `lift` plus un tirage sous 5.
pub fn burst(m: &mut Match, at: [f32; 3], color: [f32; 3], count: usize, lift: i32) {
    let [x, y, z] = at;
    for _ in 0..count {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + lift) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, z, color, speed, vz, angle);
    }
}

/// La traînée d'un lâcher : effacée, puis vingt entrées une image sur deux.
pub fn release_trail(m: &mut Match) {
    m.reset_disc_trail();
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
}

/// La fin d'un coup : passé l'image `last`, le joueur, sa charge remise à 1,
/// passe à l'état `state`, au sous-compteur `substate`.
pub fn end_after(m: &mut Match, j: usize, last: i32, state: i32, substate: i32) {
    let p = &mut m.players[j];
    if last < p.substate {
        p.facing_scale = 1.0;
        p.state = state;
        p.substate = substate;
    }
}

/// La fin d'un coup au sol : le retour à l'état prêt.
pub fn stand_after(m: &mut Match, j: usize, last: i32) {
    end_after(m, j, last, 0, 0);
}

/// La fin d'un coup en l'air : la retombée, comme d'un saut.
pub fn fall_after(m: &mut Match, j: usize, last: i32) {
    end_after(m, j, last, 0xb, 0xd);
}

/// La fin d'un coup en l'air chez les sortes qui planent : le plané.
pub fn glide_after(m: &mut Match, j: usize, last: i32) {
    end_after(m, j, last, 9, 0);
}

/// Un coup joué sans le disque en main, payé `cost` de jauge : il part dans
/// l'état `state`, à la charge `scale` ; sans assez de jauge, l'état
/// `fallback` le remplace.
pub fn free_strike(m: &mut Match, j: usize, cost: f32, state: i32, scale: f32, fallback: i32) {
    let p = &mut m.players[j];
    p.substate = 0;
    if !pay(p, cost) {
        p.state = fallback;
        return;
    }
    p.state = state;
    p.facing_scale = scale;
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
}
