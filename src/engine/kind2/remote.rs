//! Le ←→C au rattrapage de la sorte 2 : le disque téléguidé. La partie se
//! fige, la sorte 2 bondit (`0x96`) et lobe le disque devant elle ; il
//! retombe en vol plané ([`super::disc::REMOTE`]). Elle flotte ensuite à 50
//! de hauteur (`0x97`) en payant sa jauge (0,1 par image) et le dirige aux
//! flèches : A le tire (5 de jauge), B le relobe. Jauge vide, ou disque
//! perdu, elle retombe (`0x98`) et le disque, lâché, est renvoyé (`0x14`).
//! L'ordinateur le dirige à la boussole vers l'adversaire, et le tire sur la
//! variante 10 ; il ne le relobe jamais.

use crate::engine::flaws::Flaw;
use super::disc::REMOTE;
use super::specials::{Burst, Footing, Heading, halo, launch_trail, lob_flash, shatter};
use crate::engine::fighter::{cpu_move, decide, decide_as, fx, side};
use crate::engine::{Match, effects, math, overlays};

/// La traînée du joueur pendant tout le coup : quinze entrées.
fn trail(m: &mut Match, j: usize) {
    m.mark_trail(j, 0xf);
}

/// État `0x96` : la bannière, la partie figée 36 images ; à la 11e image le
/// disque part, à la 12e la sorte 2 flotte, et le cerveau ordinateur
/// s'arrête là (rend vrai).
pub fn rise(m: &mut Match, j: usize) -> bool {
    decide(m, 99999, j);
    trail(m, j);
    if m.players[j].substate == 1 {
        m.sounds.push(9);
        m.sounds.push(100);
        overlays::banner(m, j);
        m.freeze += 0x24;
        let frozen = if m.has(Flaw::FrozenPlayer) { 1 } else { 1 - j };
        m.hitstop[frozen] += 6;
        m.timer += 6;
    }
    if m.players[j].substate == 4 {
        m.sounds.push(0x54);
        m.sounds.push(0x50);
    }
    if m.players[j].substate == 0xb {
        launch(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0xb < p.substate {
        p.state = 0x97;
        p.substate = 0;
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
        return true;
    }
    false
}

/// Le disque lobé à 6 depuis 80 devant, à la hauteur du joueur, dans deux
/// traits `0x23` qui le suivront et une gerbe d'éclats. Le joueur 1 tire
/// ses éclats autrement (angle de 90 à 269°, vitesse en x de −9 à 5).
fn launch(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    launch_trail(m);
    let d = &mut m.disc;
    d.x = x + 80.0 * s;
    d.y = y;
    d.z = z;
    d.vx = math::polar(0.0, 6.0).0 * s;
    d.vy = 0.0;
    d.vz = 10.0;
    d.gravity = 0.7;
    d.momentum = [math::polar(0.0, 10.0).0 * s, 0.0, 16.0];
    d.state = REMOTE[j].lob;
    let (dx, dy, dz) = (d.x, d.y, d.z);
    lob_flash(m, j, dz);
    m.fx_spawn(0x23, 0, 90.0, dx, dy, dz, 0.0, 0.6, 0.3, 0.1);
    m.fx_spawn(0x23, 0, -90.0, dx, dy, dz, 0.0, 0.6, 0.3, 0.1);
    let (turn, drift) = if j == 0 { (-90.0, 6.0) } else { (90.0, 9.0) };
    let burst = Burst {
        turn,
        vx: (15, drift),
        vy: (10, 5.0),
        drop: 12,
    };
    shatter(m, j, 20, (x - dz * s, y, z - 20.0), burst);
}

/// État `0x97` : la sorte 2 flotte et dirige son disque. Rend vrai quand
/// elle retombe, où le cerveau ordinateur s'arrête.
pub fn hover(m: &mut Match, j: usize) -> bool {
    trail(m, j);
    if m.players[j].substate % 3 == 0 {
        halo(m, j, Footing::Air, [1.0, 0.6, 0.2]);
        if m.rand_mod(8) == 0 {
            let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
            let turn = if j == 0 { -90.0 } else { 90.0 };
            let burst = Burst {
                turn,
                vx: (4, 2.0),
                vy: (4, 2.0),
                drop: 20,
            };
            shatter(m, j, 2, (x, y, z - 20.0), burst);
        }
    }
    follow(m, j);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..5 {
        let angle = m.rand_mod(360) as f32;
        let vz = -(m.rand_mod(10) as f32);
        let speed = m.rand_mod(10) as f32;
        m.fx_emit_a(x, y, z, [0.8, 0.6, 0.2], speed, vz, angle);
    }
    // Elle oscille autour de 50 de hauteur.
    let p = &mut m.players[j];
    p.z += if -50.0 < p.z { -0.5 } else { 0.5 };
    if m.disc.state == REMOTE[j].hover {
        steer(m, j);
    }
    decide_as(m, 99999, 0x78, j);
    let p = &mut m.players[j];
    p.substate += 1;
    p.anim_phase -= 0.1;
    if !REMOTE[j].owns(m.disc.state) {
        let p = &mut m.players[j];
        p.anim_phase = 0.0;
        p.state = 0x98;
        p.substate = 10;
    } else if m.players[j].anim_phase <= 0.0 {
        give_up(m, j);
    } else {
        return false;
    }
    true
}

/// Les anneaux `0x1d` suivent la sorte 2, les traits `0x23` le disque.
fn follow(m: &mut Match, j: usize) {
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let owner = if m.has(Flaw::HaloPull) { 0 } else { j };
    for ring in m.fx.each_mut(0x1d, owner) {
        (ring.x, ring.y, ring.z) = (x, y, z);
    }
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for ray in m.fx.each_mut(0x23, effects::SCENE) {
        (ray.x, ray.y, ray.z) = (x, y, z);
    }
}

/// Les flèches poussent le disque plané (0,2 par image, 3 au plus) ; sans
/// flèche sur un axe, il y ralentit de 0,1. A le tire, B le relobe.
/// L'ordinateur ne le laisse jamais ralentir.
fn steer(m: &mut Match, j: usize) {
    let to = Heading::of(m, j);
    let cpu = cpu_move(m, j);
    let d = &mut m.disc;
    if cpu.is_none() {
        if !to.left && !to.right {
            d.vx = ease(d.vx);
        }
        if !to.up && !to.down {
            d.vy = ease(d.vy);
        }
    }
    if to.left {
        d.vx -= 0.2;
    }
    if to.right {
        d.vx += 0.2;
    }
    if to.up {
        d.vy -= 0.2;
    }
    if to.down {
        d.vy += 0.2;
    }
    d.vx = bound(d.vx);
    d.vy = bound(d.vy);
    if let Some(choice) = cpu {
        if choice == 10 {
            shoot(m, j);
        }
        return;
    }
    let (input, held) = (m.input[j], m.players[j].held);
    if !held[0] && input.a {
        shoot(m, j);
    }
    if m.disc.state != REMOTE[j].shot && !held[1] && input.b {
        relob(m, j);
    }
}

/// La vitesse ramenée de 0,1 vers zéro, nulle sous 0,1.
fn ease(v: f32) -> f32 {
    let v = if v <= 0.0 { v + 0.1 } else { v - 0.1 };
    if (-0.1..=0.1).contains(&v) { 0.0 } else { v }
}

/// La vitesse bornée à ±3.
fn bound(v: f32) -> f32 {
    v.clamp(-3.0, 3.0)
}

/// Les éclats qui jaillissent du disque tiré ou relobé.
const DISC_BURST: Burst = Burst {
    turn: -90.0,
    vx: (10, 5.0),
    vy: (10, 5.0),
    drop: 12,
};

/// A : le disque part huit fois plus vite (tiré), l'écran tremble, 5 de
/// jauge.
fn shoot(m: &mut Match, j: usize) {
    m.sounds.push(0x55);
    let d = &mut m.disc;
    d.vx *= 8.0;
    d.vy *= 8.0;
    d.state = REMOTE[j].shot;
    d.settle_timer = 0;
    m.timer += 4;
    m.players[j].anim_phase -= 5.0;
    m.shake_b = 6;
    m.shake_on = true;
    m.shake_a = 6;
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    fx(m, j, 0xf, 0, 10.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    let at = (m.disc.x, m.disc.y, m.disc.z);
    shatter(m, effects::SCENE, 20, at, DISC_BURST);
    let (dx, dy, dz) = at;
    for _ in 0..20 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(26) as f32 + 4.0;
        m.fx_emit_b(dx, dy, dz, [1.0, 0.6, 0.2], speed, angle);
    }
}

/// B : le disque est relobé.
fn relob(m: &mut Match, j: usize) {
    m.sounds.push(0x57);
    let at = (m.disc.x, m.disc.y, m.disc.z);
    shatter(m, effects::SCENE, 20, at, DISC_BURST);
    let d = &mut m.disc;
    d.vz = 10.0;
    d.gravity = 0.7;
    d.state = REMOTE[j].lob;
}

/// La jauge épuisée : la sorte 2 retombe, l'écran tremble, et le disque
/// lâché part en l'air (`0x14`).
fn give_up(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.state = 0x98;
    p.substate = 10;
    m.timer += 4;
    m.shake_b = 0xf;
    m.shake_on = true;
    m.shake_a = 6;
    let d = &mut m.disc;
    d.state = 0x14;
    d.z -= 20.0;
    d.vx = 0.0;
    d.vy = 0.0;
    d.vz = 12.0;
    d.momentum = [0.0, 0.0, 6.0];
    let (x, y, z) = (d.x, d.y, d.z);
    m.fx_spawn(0x15, 0, 80.0, x, y, z, 0.0, 1.0, 0.6, 1.0);
    for _ in 0..2 {
        let angle = m.rand_mod(180) as f32 - 90.0;
        m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        if j == 0 || !m.has(Flaw::ForeignEffects) {
            fx(m, j, 0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
        } else {
            m.fx_spawn(0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
        }
    }
}

/// État `0x98` : la chute, où la sorte 2 entre au sous-compteur 10 ; une
/// image plus tard, elle plane (`9`).
pub fn fall(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    trail(m, j);
    let p = &mut m.players[j];
    p.substate += 1;
    if 9 < p.substate {
        p.state = 9;
        p.substate = 0;
    }
}
