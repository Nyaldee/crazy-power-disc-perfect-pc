//! Les coups de la sorte 3 dans le cerveau (états `100..0x96`, hors du
//! moteur commun), d'après `FUN_00594aa0` (joueur 0), `FUN_005aca60`
//! (joueur 1) et `FUN_005c3ec0` (ordinateur), qui ne diffèrent ici que par le choix
//! des directions : le joueur les tient, l'ordinateur les lit dans
//! [`Match::ai_move`].
//!
//! - C à l'état prêt (`0x6e`) : une grande frappe devant elle, qui renvoie
//!   le disque au vol (`0x78`).
//! - C au rattrapage (`0x65`) : la relance qui pique vers le sol (le disque
//!   `0x77`).
//! - C en saut (`0x78..0x7a`) : elle pique au sol, et l'onde de sa chute
//!   renvoie le disque en cloche vers elle.
//! - C en tenue (100) : le tir rasant (`0x75` en biais, `0x76` droit).
//! - ↓↑C en tenue (`0x8c..0x8e`) : le super, le disque monté au ciel puis
//!   retombé là où elle vise.
//! - ←→C au rattrapage (`0x96`) : le lob (`0x7b`).
//!
//! Son plongeon (A) est aussi à elle ([`super::dive`]).
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent. Seule la fin du plongeon arrête le
//! cerveau ordinateur.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::moves::shout;
use crate::engine::fighter::strikes::{burst, release_trail};
use crate::engine::fighter::{Tilt, cpu_move, decide, fx, side, tilt};
use crate::engine::jet::specials::{impact_burst, stops_slow_super};
use crate::engine::math::polar;
use crate::engine::{Match, collide_box, overlays};

/// Les états de coup de la sorte 3 dans le cerveau ; `None` pour un état
/// commun.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    match m.players[j].state {
        0x15..=0x1c => return Some(super::dive::diving(m, j)),
        100 => skim_throw(m, j),
        0x65 => dive_relaunch(m, j),
        0x6e => strike(m, j),
        0x6f => strike_follow(m, j),
        0x78 => plunge(m, j),
        0x79 => shockwave(m, j),
        0x7a => shockwave_follow(m, j),
        0x8c => super_rise(m, j),
        0x8d => super_wait(m, j),
        0x8e => super_fall(m, j),
        0x96 => lob(m, j),
        _ => return None,
    }
    Some(false)
}

/// Le disque est-il dans la boîte de coup du joueur ? (sauf si le disque
/// ignore les coups, `field_5f`)
fn strikes_disc(m: &Match, j: usize, z_range: f32) -> bool {
    let p = &m.players[j];
    !m.disc.field_5f && collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, z_range)
}

/// La sorte 3 ralentit en préparant son tir : elle saute une image
/// sur `every` ([`Flaw::FrozenPlayer`]).
fn slow_down(m: &mut Match, j: usize, every: i32) {
    if m.players[j].substate % every == 0 {
        let slowed = if m.has(Flaw::FrozenPlayer) { 0 } else { j };
        m.hitstop[slowed] += 1;
    }
}

/// État 100, le tir rasant (C en tenue) : elle ralentit, puis lâche le
/// disque à sa onzième image, droit (`0x76`) ou en biais de 50° vers le haut
/// ou le bas (`0x75`), à 35 ; à la dix-huitième, elle tient la pose jusqu'à
/// ce que l'échelle atteigne 2, puis se relève.
fn skim_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 10);
    if m.players[j].substate == 5 {
        shout(m, 0x6f, [0x7a, 0x7b]);
    }
    slow_down(m, j, 2);
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        skim_release(m, j);
    }
    let p = &mut m.players[j];
    if p.substate == 0x12 && 0.0 < 20.0 - p.facing_scale * 10.0 {
        p.substate -= 1;
        p.facing_scale += 0.1;
    }
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 0;
        p.substate = 0;
    }
    get_hit(m, j);
}

fn skim_release(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let turn = if j == 0 { 0.0 } else { 180.0 };
    release_trail(m);
    m.disc.x = x + 90.0 * s;
    m.disc.y = y;
    fx(m, j, 0x12, 0, turn, x, y, z, 0.0, 1.0, 0.7, 0.4);
    fx(m, j, 0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    // Le joueur 1 ne remet pas le compteur du disque à zéro.
    if j == 0 {
        m.disc.settle_timer = 0;
    }
    let aim = tilt(m, j);
    let angle = match aim {
        Tilt::Straight => 0.0,
        Tilt::Down => 50.0,
        Tilt::Up => -50.0,
    };
    let (vx, vy) = polar(angle, 35.0);
    let (mx, my) = polar(angle, 12.0);
    let d = &mut m.disc;
    d.state = if aim == Tilt::Straight { 0x76 } else { 0x75 };
    d.z = -10.0;
    d.vx = s * vx;
    d.vy = vy;
    d.momentum = [s * mx, my, 14.0];
    // Le sillage du tir : son angle suit la direction du disque tout droit,
    // et reste celui du biais sinon.
    let wake = match aim {
        Tilt::Straight if 0.0 > d.vx => 180.0,
        _ => angle,
    };
    let (dx, dy) = (d.x, d.y);
    m.fx_spawn(5, 0, wake, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    match aim {
        Tilt::Straight => fx(
            m,
            j,
            0xd,
            0,
            turn,
            x - 20.0 * s,
            y + 10.0,
            0.0,
            0.0,
            0.2,
            0.4,
            1.0,
        ),
        Tilt::Down => {
            let angle = if j == 0 { 70.0 } else { 110.0 };
            fx(m, j, 0xd, 0, angle, x, y + 10.0, 0.0, 0.0, 0.2, 0.4, 1.0);
        }
        Tilt::Up => {
            let angle = if j == 0 { -70.0 } else { 250.0 };
            fx(
                m,
                j,
                0xd,
                0,
                angle,
                x + 60.0 * s,
                y + 10.0,
                0.0,
                0.0,
                0.2,
                0.4,
                1.0,
            );
            // Le joueur 1 passe 180 en hauteur, sans doute pour l'angle.
            let z = if j == 0 { 0.0 } else { 180.0 };
            fx(
                m,
                j,
                3,
                1,
                0.0,
                x + 100.0 * s,
                y - 10.0,
                z,
                0.0,
                0.0,
                0.0,
                0.0,
            );
        }
    }
    burst(m, [x, y, 0.0], [0.2, 0.4, 1.0], 50, 3);
    m.players[j].facing_scale = 1.4;
}

/// État `0x65`, la relance C au rattrapage : elle ralentit, puis lâche à sa
/// onzième image, d'un nouvel élan de 5, le disque qui pique vers le sol
/// (`0x77`, sans pesanteur), droit ou en biais de 20°.
fn dive_relaunch(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 10);
    if m.players[j].substate == 5 {
        shout(m, 0x6f, [0x7a, 0x7b]);
    }
    if m.players[j].substate < 0xc {
        slow_down(m, j, 4);
    }
    if m.players[j].substate == 0xb {
        dive_release(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 0xb;
        p.substate = 0xd;
    }
    get_hit(m, j);
}

fn dive_release(m: &mut Match, j: usize) {
    let s = side(j);
    m.players[j].speed = 5.0;
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    release_trail(m);
    let d = &mut m.disc;
    d.x = x + 80.0 * s;
    d.y = y;
    d.z = z;
    // Le joueur 1 ne remet pas le compteur du disque à zéro.
    if j == 0 {
        d.settle_timer = 0;
    }
    d.state = 0x77;
    let angle = match tilt(m, j) {
        Tilt::Straight => 0.0,
        Tilt::Down => 20.0,
        Tilt::Up => -20.0,
    };
    let (vx, vy) = polar(angle, 24.0);
    let (mx, my) = polar(angle, 12.0);
    let d = &mut m.disc;
    d.vx = s * vx;
    d.vy = vy;
    d.vz = -7.0;
    d.gravity = 0.0;
    d.momentum = [s * mx, my, 16.0];
    let tag = if j == 0 { 1 } else { 0 };
    fx(
        m,
        j,
        3,
        tag,
        0.0,
        x + 100.0 * s,
        y - 10.0,
        z,
        0.0,
        0.0,
        0.0,
        0.0,
    );
    let dz = m.disc.z;
    burst(m, [x, y, dz], [0.2, 0.4, 1.0], 1, 8);
    let angle = if j == 0 { 35.0 } else { 145.0 };
    fx(
        m,
        j,
        0xd,
        0,
        angle,
        x - (20.0 + dz) * s,
        y - 40.0,
        dz,
        0.0,
        0.2,
        0.4,
        1.0,
    );
}

/// État `0x6e`, la frappe (C à l'état prêt) : de la 16e à la 20e image, une
/// boîte devant elle frappe le disque au vol, qui repart à 16 vers
/// l'adversaire (`0x78`) ; elle passe en `0x6f`. Touchable après sa 20e
/// image ; la physique l'avance de 20 à sa 15e.
fn strike(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 6);
    let s = side(j);
    if 0x13 < m.players[j].substate {
        get_hit(m, j);
    }
    let p = &mut m.players[j];
    let (x, y, z, substate) = (p.x, p.y, p.z, p.substate);
    if 0xe < substate && substate < 0x14 {
        let (xi, yi) = (x as i32, y as i32);
        p.catch_box = if j == 0 {
            [xi - 0x32, yi - 0x28, xi + 0x50, yi + 0x28]
        } else {
            [xi - 0x50, yi - 0x28, xi + 0x32, yi + 0x28]
        };
    }
    if substate == 6 {
        shout(m, 0x6e, [0x78, 0x79]);
    }
    if substate == 0xc {
        strike_swing_fx(m, j, x, y, z);
    }
    if substate == 0xe {
        m.shake_b = 0x1e;
        m.shake_on = true;
        m.shake_a = 6;
    }
    if strikes_disc(m, j, 60.0) {
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        impact_burst(m, m.effects_owner(j), dx, dy, dz);
        m.sounds.push(0xe);
        m.players[j].state = 0x6f;
        m.freeze += 0x14;
        m.shake_b = 0x28;
        m.shake_on = true;
        m.shake_a = 10;
        m.reset_disc_trail();
        m.disc_trail_length = 100;
        m.disc_trail_step = 3;
        burst(m, [dx, dy, 0.0], [1.0, 0.4, 0.1], 80, 8);
        let turn = if j == 0 { 0.0 } else { 180.0 };
        m.fx_spawn(0x25, 0, turn, dx, dy, dz, 0.0, 0.4, 1.0, 1.0);
        if !stops_slow_super(m, j) {
            let d = &mut m.disc;
            d.vx = 16.0 * s;
            d.vy = 0.0;
            // Le joueur 1 ne pose pas le compteur du disque.
            if j == 0 {
                d.settle_timer = 10;
            }
            d.z = -10.0;
            d.momentum = [26.0 * s, 0.0, 20.0];
            d.state = 0x78;
        }
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x2b < p.substate {
        p.substate = 0;
        p.state = 10;
    }
}

/// Les effets de l'élan de la frappe (12e image).
fn strike_swing_fx(m: &mut Match, j: usize, x: f32, y: f32, z: f32) {
    let s = side(j);
    let turn = if j == 0 { 0.0 } else { 180.0 };
    for k in 0..2 {
        let k = k as f32;
        fx(
            m,
            j,
            10,
            0,
            turn,
            x + 80.0 * s,
            y - 30.0,
            z,
            0.0,
            1.0,
            0.2,
            0.1,
        );
        fx(
            m,
            j,
            0xb,
            0,
            turn,
            x + 180.0 * s,
            y - 30.0,
            0.0,
            0.0,
            1.0,
            0.6,
            0.2,
        );
        let angle = s * (k * 10.0 + 10.0);
        let sy = (y - 50.0) - k * 30.0;
        fx(m, j, 0xd, 0, angle, x, sy, 0.0, 0.0, 0.2, 0.4, 1.0);
    }
    fx(m, j, 0x12, 0, turn, x, y, z, 0.0, 1.0, 0.7, 0.4);
    fx(m, j, 0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    fx(m, j, 7, 0, turn, x, y - 30.0, 0.0, 0.0, 0.0, 0.0, 0.0);
}

/// État `0x6f`, après la frappe : jusqu'à sa 44e image, intouchable.
fn strike_follow(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 6);
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x2b < p.substate {
        p.substate = 0;
        p.state = 10;
    }
}

/// État `0x78`, le piqué (C en saut) : elle crie à sa deuxième image ; la
/// physique la fait tomber, puis passe en `0x79` à l'atterrissage.
fn plunge(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    if m.players[j].substate == 1 {
        let voice = if m.rand_mod(2) == 0 { 0x7c } else { 0x7d };
        m.sounds.push(voice);
    }
    m.players[j].substate += 1;
}

/// État `0x79`, l'onde du piqué : ses sept premières images, une boîte de
/// ±120 autour d'elle renvoie le disque en cloche vers elle (le disque `0x15`,
/// au centième de l'écart) ; elle passe en `0x7a`. Touchable ensuite.
fn shockwave(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let p = &mut m.players[j];
    if (0..=6).contains(&p.substate) {
        let (xi, yi) = (p.x as i32, p.y as i32);
        p.catch_box = [xi - 0x78, yi - 0x78, xi + 0x78, yi + 0x78];
    } else {
        get_hit(m, j);
    }
    if strikes_disc(m, j, 100.0) {
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        impact_burst(m, m.effects_owner(j), dx, dy, dz);
        m.sounds.push(8);
        m.sounds.push(0xe);
        m.freeze += 10;
        release_trail(m);
        burst(m, [dx, dy, 0.0], [1.0, 0.4, 0.1], 80, 8);
        let stopped = stops_slow_super(m, j);
        m.players[j].state = 0x7a;
        if !stopped {
            let (x, y) = (m.players[j].x, m.players[j].y);
            let d = &mut m.disc;
            d.vx = -(d.x - x) * 0.01;
            d.vy = -(d.y - y) * 0.01;
            d.vz = 8.0;
            d.momentum = [0.0, 0.0, 10.0];
            d.state = 0x15;
        }
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x13 < p.substate {
        p.substate = 0;
        p.state = 10;
    }
}

/// État `0x7a`, après l'onde : vingt images en tout.
fn shockwave_follow(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x13 < p.substate {
        p.substate = 0;
        p.state = 10;
    }
    get_hit(m, j);
}

/// État `0x8c`, le super : la partie se fige 40 images ; à sa 22e image, le
/// disque part droit vers le ciel (`0x79`) depuis 50 au-dessus d'elle ; elle
/// passe en `0x8d` après sa 30e.
fn super_rise(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let substate = m.players[j].substate;
    if substate == 1 {
        m.sounds.push(9);
        overlays::banner(m, j);
        m.freeze += 0x28;
    }
    if substate == 0x10 {
        m.sounds.push(0x6f);
        m.sounds.push(0x7e);
    }
    if substate == 0x15 {
        super_launch(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x1d < p.substate {
        p.substate = 0;
        p.state = 0x8d;
    }
}

fn super_launch(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    release_trail(m);
    let sx = x - 20.0 * s;
    for _ in 0..2 {
        fx(m, j, 10, 0, 270.0, sx, y - 70.0, z, 0.0, 1.0, 0.2, 0.1);
        fx(m, j, 0xb, 0, 270.0, sx, y - 180.0, 0.0, 0.0, 1.0, 0.6, 0.2);
        fx(m, j, 0xd, 0, 270.0, sx, y - 30.0, 0.0, 0.0, 0.2, 0.4, 1.0);
        for k in 0..4 {
            fx(m, j, 0x12, 0, (k * 90) as f32, x, y, z, 0.0, 1.0, 0.7, 0.4);
        }
    }
    let d = &mut m.disc;
    d.x = x;
    d.y = y;
    d.z = -50.0;
    d.state = 0x79;
    d.vx = 0.0;
    d.vy = 0.0;
    d.vz = 40.0;
    // Le joueur 1 lance un disque plus lourd.
    d.momentum = [0.0, 0.0, if j == 0 { 14.0 } else { 20.0 }];
}

/// État `0x8d`, l'attente du super : le disque reste hors de vue (à 1000
/// de haut, pesanteur 0,7) ; des étincelles l'entourent ; elle passe en
/// `0x8e` après sa centième image.
fn super_wait(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let d = &mut m.disc;
    d.z = -1000.0;
    d.vz = 0.0;
    d.gravity = 0.7;
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let angle = m.rand_mod(360) as f32;
    let speed = m.rand_mod(14) as f32;
    m.fx_emit_b(x, y, z, [1.0, 0.2, 0.6], speed, angle);
    if m.rand_mod(6) == 0 {
        let angle = flare_angle(m, j);
        fx(m, j, 0xc, 0, angle, x, y, z, 0.0, 1.0, 0.1, 0.1);
    }
    if m.rand_mod(2) == 0 {
        let blue = m.rand_mod(8) as f32 * 0.1;
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 0x24, 0, angle, x, y, z, 0.0, 0.4, 1.0, blue);
    }
    if m.players[j].substate == 0x28 {
        m.sounds.push(0x74);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 99 < p.substate {
        p.substate = 0;
        p.state = 0x8e;
    }
}

/// L'angle d'une flamme `0xc` du super : tiré sur 180°, vers le haut de
/// l'écran pour le joueur 0, vers le bas pour le joueur 1.
fn flare_angle(m: &mut Match, j: usize) -> f32 {
    let a = m.rand_mod(180) as f32;
    if j == 0 { a - 90.0 } else { a + 90.0 }
}

/// État `0x8e`, la chute du super : à sa 7e image, le disque retombe du ciel
/// (`0x79`, à 40) là où elle vise dans le camp adverse ; à sa 26e, l'impact
/// secoue l'écran. Elle se relève après sa 66e.
fn super_fall(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let substate = m.players[j].substate;
    if substate == 0x19 {
        m.sounds.push(0x7f);
        m.sounds.push(0x73);
        m.shake_b = 0x1e;
        m.shake_on = true;
        m.shake_a = 0x14;
        for k in 0..2 {
            let angle = (k * 60 + 50) as f32;
            let k = k as f32;
            fx(
                m,
                j,
                0xf,
                0,
                angle,
                x,
                y,
                z,
                0.0,
                1.0,
                0.8 - k * 0.2,
                0.6 - k * 0.2,
            );
        }
        for _ in 0..2 {
            let angle = flare_angle(m, j);
            fx(m, j, 0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
        }
        for _ in 0..3 {
            fx(m, j, 0x26, 0, 90.0, x, y, z, 0.0, 1.0, 0.3, 0.1);
        }
    }
    if substate == 6 {
        let (tx, ty) = super_target(m, j);
        let d = &mut m.disc;
        d.x = tx;
        d.y = ty;
        d.z = -1000.0;
        d.state = 0x79;
        d.vx = 0.0;
        d.vy = 0.0;
        d.vz = -40.0;
        d.momentum = [0.0, 0.0, 30.0];
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x41 < p.substate {
        p.substate = 0;
        p.state = 10;
    }
}

/// Où retombe le super, dans le camp adverse, à 10 de ses bords : le coin,
/// le bord ou le milieu que visent les directions tenues (les diagonales
/// d'abord), au centre sans direction. L'ordinateur le lit dans sa variante :
/// 1 à 4 les coins (haut gauche, haut droit, bas gauche, bas droit), 5 et 6
/// le haut et le bas, 7 et 8 la gauche et la droite.
fn super_target(m: &Match, j: usize) -> (f32, f32) {
    let (left, right) = if j == 0 {
        (m.net_right, m.court_right)
    } else {
        (m.court_left, m.net_left)
    };
    let (top, bottom) = (m.court_top, m.court_bottom);
    let middle_x = (right - left) * 0.5 + left;
    let middle_y = (bottom - top) * 0.5 + top;
    let (west, east, north, south) = (left + 10.0, right - 10.0, top + 10.0, bottom - 10.0);
    let choice = match cpu_move(m, j) {
        Some(c) => c,
        None => {
            let i = &m.input[j];
            match (i.up, i.down, i.left, i.right) {
                (true, _, true, _) => 1,
                (true, _, _, true) => 2,
                (_, true, true, _) => 3,
                (_, true, _, true) => 4,
                (true, ..) => 5,
                (_, true, ..) => 6,
                (_, _, true, _) => 7,
                (_, _, _, true) => 8,
                _ => 0,
            }
        }
    };
    match choice {
        1 => (west, north),
        2 => (east, north),
        3 => (west, south),
        4 => (east, south),
        5 => (middle_x, north),
        6 => (middle_x, south),
        7 => (west, middle_y),
        8 => (east, middle_y),
        _ => (middle_x, middle_y),
    }
}

/// État `0x96`, le lob (coup spécial du rattrapage) : la partie se fige 35
/// images, et l'adversaire 15 de plus ; à sa 11e image, elle repart d'un
/// élan de 8 et lance le disque (`0x7b`) vers le camp adverse, qu'il atteint
/// en dix images, aux deux cinquièmes du filet au fond pour le joueur 0 et
/// aux trois cinquièmes du fond au filet pour le joueur 1. Son compteur
/// avance de deux par image.
fn lob(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let substate = m.players[j].substate;
    if substate == 0 {
        m.sounds.push(9);
        overlays::banner(m, j);
        m.freeze += 0x23;
        m.hitstop[1 - j] += 0xf;
        m.sounds.push(0x80);
    }
    if substate == 2 {
        m.sounds.push(0x6f);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if p.substate < 0xb {
        p.speed = 0.0;
    }
    if p.substate == 0xb {
        lob_release(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 0xb;
        p.substate = 0xd;
    }
    get_hit(m, j);
}

fn lob_release(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let dz = m.disc.z;
    burst(m, [x, y, dz], [0.2, 0.4, 1.0], 50, 8);
    // Les effets se décalent de la hauteur du disque, vers l'arrière.
    let back = |dx: f32| x + (dx - dz) * s;
    let (low, high) = if j == 0 { (35.0, 60.0) } else { (145.0, 120.0) };
    fx(
        m,
        j,
        0xd,
        0,
        low,
        back(-20.0),
        y - 40.0,
        dz,
        0.0,
        0.2,
        0.4,
        1.0,
    );
    fx(
        m,
        j,
        0xd,
        0,
        high,
        back(20.0),
        y - 80.0,
        dz,
        0.0,
        0.2,
        0.4,
        1.0,
    );
    fx(
        m,
        j,
        0xb,
        0,
        low,
        back(80.0),
        y - 40.0,
        dz,
        0.0,
        1.0,
        0.6,
        0.2,
    );
    fx(
        m,
        j,
        10,
        0,
        low,
        back(40.0),
        y - 60.0,
        z,
        0.0,
        1.0,
        0.2,
        0.1,
    );
    let tag = if j == 0 { 0 } else { 1 };
    fx(
        m,
        j,
        1,
        tag,
        0.0,
        x + 30.0 * s,
        y,
        z - 50.0,
        0.0,
        0.0,
        0.0,
        0.0,
    );
    m.players[j].speed = 8.0;
    release_trail(m);
    let target_x = if j == 0 {
        (m.court_right - m.net_right) * 0.4 + m.net_right
    } else {
        (m.net_left - m.court_left) * 0.6 + m.court_left
    };
    let target_y = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
    let d = &mut m.disc;
    d.x = x + 80.0 * s;
    d.y = y;
    d.z = z;
    d.state = 0x7b;
    d.vx = (target_x - x) / 10.0;
    d.vy = (target_y - y) / 10.0;
    d.vz = z / 9.0;
    d.momentum = [10.0 * s, 0.0, 14.0];
    // Rôle non établi : le joueur 1 pose 1, le joueur 0 zéro.
    d.field_58 = if j == 0 { 0.0 } else { 1.0 };
}
