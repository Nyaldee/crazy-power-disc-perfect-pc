//! Les missiles et les rayons du super de la sorte 6 (état `0xa0`), mis à
//! jour après les objets : `FUN_00466fb0` (la touche) et `FUN_00467930` (le
//! vol) pour chaque missile, puis `FUN_00467e80` pour le rayon.

use crate::engine::flaws::Flaw;
use crate::engine::effects::{Effect, MISSILE_BURSTS, SMOKES};
use crate::engine::jet::specials::impact_burst;
use crate::engine::{Match, collide_box};

/// Le nombre de missiles en vol.
pub const MISSILES: usize = 50;

/// Un missile (0x34 octets).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Missile {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    /// La vitesse verticale tirée au départ, que rien ne lit.
    pub vz: f32,
    /// Il va vers la gauche (180 dans le jeu, 0 sinon) : c'est celui du
    /// joueur 1.
    pub leftward: bool,
    pub timer: i32,
    pub color: [f32; 3],
}

/// Un rayon du super : une bande de la hauteur du tireur, d'un bout du court
/// à l'autre, trente images.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    pub x: f32,
    pub y: f32,
    pub leftward: bool,
    pub timer: i32,
}

/// Une image des missiles, puis du rayon.
pub fn update(m: &mut Match) {
    for slot in 0..MISSILES {
        if let Some(missile) = m.missiles[slot] {
            m.missiles[slot] = fly(m, missile);
        }
    }
    if let Some(beam) = m.beam {
        m.beam = sweep(m, beam);
    }
}

/// Celui que vise un tir vers la gauche ou vers la droite.
fn target(leftward: bool) -> usize {
    usize::from(!leftward)
}

/// Une image d'un missile. Celui qui touche avance encore, et peut éclater
/// deux fois sur un mur.
fn fly(m: &mut Match, mut missile: Missile) -> Option<Missile> {
    missile.timer += 1;
    if missile.timer % 3 == 0 {
        smoke(m, &missile);
    }
    let struck = strikes(m, &missile);
    missile.x += missile.vx;
    missile.y += missile.vy;
    missile.vx += if missile.leftward { -0.3 } else { 0.3 };
    missile.vy *= 0.95;
    let mut crashed = false;
    for hits_wall in [missile.y <= m.court_top, m.court_bottom <= missile.y] {
        if hits_wall {
            crashed = true;
            m.sounds.push(0xf);
            embers(m, &missile);
            burst(m, &missile, [1.0; 3]);
        }
    }
    let gone = missile.x <= -60.0 || 700.0 <= missile.x;
    (!struck && !crashed && !gone).then_some(missile)
}

/// La fumée derrière un missile, dans la première place de toute la réserve.
fn smoke(m: &mut Match, missile: &Missile) {
    if let Some(slot) = m.fx.free_slot(SMOKES, 0..60) {
        let angle = m.rand_mod(360) as f32;
        let puff = Effect {
            tag: 0,
            angle,
            x: missile.x + if missile.leftward { 40.0 } else { -40.0 },
            y: missile.y,
            z: missile.z,
            timer: 6,
            color: [1.0; 3],
        };
        m.fx.place(SMOKES, slot, puff);
    }
}

/// Les dix braises d'un missile qui éclate.
fn embers(m: &mut Match, missile: &Missile) {
    for _ in 0..10 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(10) as f32 + 2.0;
        m.fx_emit_b(missile.x, missile.y, missile.z, [0.1, 0.8, 0.4], speed, angle);
    }
}

/// L'éclat d'un missile, dans la première place de toute la réserve.
fn burst(m: &mut Match, missile: &Missile, color: [f32; 3]) {
    if let Some(slot) = m.fx.free_slot(MISSILE_BURSTS, 0..70) {
        let angle = m.rand_mod(360) as f32;
        let (x, y, z) = (missile.x, missile.y, missile.z);
        m.fx.place(MISSILE_BURSTS, slot, Effect { tag: 0, angle, x, y, z, timer: 0, color });
    }
}

/// Le missile touche-t-il l'adversaire ? Il le renverse et lui fait lâcher le
/// disque.
fn strikes(m: &mut Match, missile: &Missile) -> bool {
    let o = target(missile.leftward);
    let (x, y) = (missile.x as i32, missile.y as i32);
    let p = &m.players[o];
    if !collide_box(p.body_box, p.z, [x, y - 4, x, y + 4], 0.0, 30.0) {
        return false;
    }
    m.sounds.push(0xe);
    m.sounds.push(0xf);
    burst(m, missile, [1.0, 0.6, 0.1]);
    embers(m, missile);
    let p = &mut m.players[o];
    (p.state, p.substate, p.vx) = (0x3c, 0, 0.0);
    let stopped = if m.has(Flaw::StoppedPlayer) { 1 } else { o };
    let stopped = &mut m.players[stopped];
    (stopped.speed, stopped.vy) = (0.0, 0.0);
    knock(m, o, 2, 8.0);
    if holds_disc(m) {
        let x = m.players[o].x;
        drop_disc(m, x, [0.0, 0.0, 10.0], if o == 1 { 4.0 } else { -4.0 });
    }
    true
}

/// Une image du rayon : il renverse l'adversaire au sol sur sa bande, et
/// s'éteint aussitôt.
fn sweep(m: &mut Match, mut beam: Beam) -> Option<Beam> {
    let o = target(beam.leftward);
    let y = beam.y as i32;
    let x = beam.x as i32;
    let reach = if beam.leftward {
        [x - 0x280, y - 0x28, x, y + 0x28]
    } else {
        [x, y - 0x28, x + 0x280, y + 0x28]
    };
    let p = &m.players[o];
    if collide_box(p.body_box, p.z, reach, 0.0, 40.0) {
        m.sounds.push(0xe);
        let p = &mut m.players[o];
        (p.state, p.substate) = (0x3c, 0);
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
        knock(m, o, 5, 12.0);
        if holds_disc(m) {
            let x = m.players[o].x;
            drop_disc(m, x, [0.0, 0.0, 14.0], if o == 1 { 4.0 } else { -4.0 });
        }
        return None;
    }
    beam.timer += 1;
    (beam.timer <= 0x1d).then_some(beam)
}

/// La projection du joueur `o`, à l'opposé du tireur, l'arrêt sur image et
/// les éclats sur lui.
fn knock(m: &mut Match, o: usize, force: i32, lift: f32) {
    let push = (m.rand_mod(6) * force) as f32;
    let across = ((m.rand_mod(4) - 2) * 10) as f32;
    let p = &mut m.players[o];
    p.knock_x = if o == 1 { push } else { -push };
    p.knock_y = across;
    p.knock_z = lift;
    m.freeze += 5;
    let (x, y, z) = (p.x, p.y, p.z);
    impact_burst(m, o, x, y, z);
}

/// Le disque est-il tenu, ou dans une parade ?
fn holds_disc(m: &Match) -> bool {
    matches!(m.disc.state, 6 | 0x32)
}

/// Le disque tombe des mains du joueur touché (état `0x15`), en `x`.
pub(super) fn drop_disc(m: &mut Match, x: f32, [vx, vy, vz]: [f32; 3], push: f32) {
    let d = &mut m.disc;
    d.settle_timer = 0;
    d.state = 0x15;
    d.x = x;
    (d.vx, d.vy, d.vz) = (vx, vy, vz);
    d.momentum = [push, 0.0, 10.0];
}
