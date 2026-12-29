//! Les coups de jet (états `100..0x97`, hors du moteur commun).
//!
//! Les coups frappent le disque au vol dans une boîte devant le joueur, et
//! le renvoient plus fort. Les coups spéciaux (`↓↑C` → `0x8c`, arrière,
//! avant, C en saut → `0x96`) gèlent la partie et le chrono.
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent. Certains états rendent vrai quand le
//! cerveau ordinateur s'arrête là, sans sa fin
//! ([`crate::engine::fighter::brain::control`]).

use crate::engine::flaws::Flaw;
use crate::engine::effects::{Effect, SPARKS};
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::moves::{shout, spray};
use crate::engine::fighter::{Tilt, cpu_move, decide, fx, side, tilt};
use crate::engine::math::{self, polar};
use crate::engine::{Match, collide_box, overlays};

/// Les états de coup de jet dans le cerveau ; `None` pour un état commun,
/// sinon vrai si le cerveau ordinateur s'arrête là.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    Some(match m.players[j].state {
        0x8c => special(m, j, true),
        0x8d => rising_charge(m, j),
        0x8e => rising_strike(m, j),
        0x8f => rising_windup(m, j),
        0x96 => special(m, j, false),
        0x97 => sweeping_follow(m, j),
        _ => {
            match m.players[j].state {
                100 => smash(m, j),
                0x65 => smash_follow(m, j),
                0x6e => jumping_smash(m, j),
                0x6f => jumping_smash_follow(m, j),
                0x82 => triple_throw(m, j),
                _ => return None,
            }
            false
        }
    })
}

/// Le disque est-il dans la boîte de coup du joueur ? (sauf si le disque
/// ignore les coups, `field_5f`)
fn strikes_disc(m: &Match, j: usize, z_range: f32) -> bool {
    let p = &m.players[j];
    !m.disc.field_5f && collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, z_range)
}

/// L'effet `0x13` ou `0x14`, tiré au hasard.
fn spark_kind(m: &mut Match) -> u8 {
    if m.rand_mod(2) == 0 { 0x13 } else { 0x14 }
}

/// Le super de la sorte 5 (`0x85`/`0x86`) frappé : le disque s'immobilise
/// devant le joueur. Rend vrai s'il l'était.
pub(crate) fn stops_slow_super(m: &mut Match, j: usize) -> bool {
    if !(m.disc.state == 0x85 || (m.disc.state == 0x86 && m.disc.spin_speed <= 100.0)) {
        return false;
    }
    let d = &mut m.disc;
    d.state = 0x86;
    d.settle_timer = 0;
    d.vx = 0.0;
    d.vy = 0.0;
    d.z = -10.0;
    d.spin_angle = if j == 0 { -10.0 } else { 10.0 };
    true
}

/// État 100, la frappe (C à l'état prêt) : de la 8e à la 12e image, une
/// boîte de 100 × 80 frappe le disque au vol, qui repart deux fois plus vite
/// vers l'adversaire (`état 0x96`) ; le joueur passe en `0x65`. Le joueur 0
/// peut être touché après sa 13e image, en fin d'image ; le joueur 1 dès le
/// début de l'image, avant ses effets.
pub fn smash(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    if j == 1 && 0xc < m.players[j].substate {
        get_hit(m, j);
    }
    let p = &mut m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    if 7 < p.substate && p.substate < 0xd {
        let (xi, yi) = (x as i32, y as i32);
        p.catch_box = [xi - 0x32, yi - 0x28, xi + 0x32, yi + 0x28];
    }
    let substate = p.substate;
    if substate == 2 {
        shout(m, 0x33, [0x3e, 0x3f]);
    }
    if substate == 8 {
        m.shake_b = 0x14;
        m.shake_on = true;
        m.shake_a = 4;
    }
    if substate == 4 {
        smash_windup_fx(m, j, x, y, z);
    }
    if substate == 8 {
        smash_swing_fx(m, j, x, y, z);
    }
    if strikes_disc(m, j, 10.0) {
        smash_hit(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x39 < p.substate {
        p.state = 0;
        p.substate = 0;
    }
    if j == 0 && 0xc < m.players[j].substate {
        get_hit(m, j);
    }
}

/// Les effets de l'élan de la frappe (4e image). Le joueur 1 tire en plus
/// la sorte de son éclat.
fn smash_windup_fx(m: &mut Match, j: usize, x: f32, y: f32, z: f32) {
    if j == 0 {
        fx(m, j, 0x12, 0, 0.0, x, y, z, 0.0, 1.0, 0.7, 0.4);
        fx(m, j, 0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
        fx(m, j, 0xd, 0, 0.0, x, y - 20.0, 0.0, 0.0, 0.2, 0.4, 1.0);
        fx(
            m,
            j,
            0x13,
            0,
            -60.0,
            x - 20.0,
            y - 50.0,
            0.0,
            0.0,
            0.2,
            0.4,
            1.0,
        );
    } else {
        fx(m, j, 0x12, 0, 180.0, x, y, z, 0.0, 1.0, 0.7, 0.4);
        fx(m, j, 0xd, 0, 180.0, x, y - 20.0, 0.0, 0.0, 0.2, 0.4, 1.0);
        let kind = spark_kind(m);
        fx(
            m,
            j,
            kind,
            0,
            -120.0,
            x + 20.0,
            y - 50.0,
            0.0,
            0.0,
            0.2,
            0.4,
            1.0,
        );
    }
    let base = if j == 0 { 165.0 } else { -45.0 };
    for _ in 0..10 {
        let angle = m.rand_mod(60) as f32 + base;
        let speed = m.rand_mod(10) as f32 + 2.0;
        let sx = (m.rand_mod(60) as f32 + x) - 30.0;
        m.fx_emit_b(sx, y, z, [0.8, 0.4, 0.2], speed, angle);
    }
}

/// Les effets du coup de la frappe (8e image).
fn smash_swing_fx(m: &mut Match, j: usize, x: f32, y: f32, z: f32) {
    let (turn, s, tag) = if j == 0 {
        (0.0, 1.0, 1)
    } else {
        (180.0, -1.0, 0)
    };
    fx(m, j, 6, 0, turn, x, y - 20.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    fx(m, j, 6, 0, turn, x, y - 20.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    fx(
        m,
        j,
        10,
        0,
        turn,
        x + 10.0 * s,
        y - 20.0,
        0.0,
        0.0,
        0.6,
        0.1,
        0.0,
    );
    fx(
        m,
        j,
        2,
        tag,
        0.0,
        x - 50.0 * s,
        y - 20.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
    );
    fx(m, j, 0xf, 0, 100.0, x, y, z, 0.0, 0.6, 0.6, 0.6);
}

fn smash_hit(m: &mut Match, j: usize) {
    let s = side(j);
    m.sounds.push(0xe);
    m.sounds.push(0x36);
    m.sounds.push(0x36);
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    impact_burst(m, j, dx, dy, dz);
    m.players[j].state = 0x65;
    m.freeze += 4;
    m.reset_disc_trail();
    m.disc_trail_length = 0x1e;
    m.disc_trail_step = 1;
    m.shake_b = 0x28;
    m.shake_on = true;
    m.shake_a = 4;
    for _ in 0..80 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(dx, dy, 0.0, [1.0, 0.4, 0.1], s * speed, vz, angle);
    }
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let base = if j == 0 { -45 } else { 135 };
    for _ in 0..6 {
        let angle = (m.rand_mod(90) + base) as f32;
        fx(m, j, 9, 0, angle, dx, dy, z, 0.0, 1.0, 0.4, 0.2);
    }
    for _ in 0..3 {
        let angle = if j == 0 { 180.0 } else { 0.0 };
        fx(m, j, 7, 0, angle, x + 40.0 * s, y - 20.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
    m.fx_spawn(5, 0, 0.0, dx, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    if stops_slow_super(m, j) {
        return;
    }
    // Le disque repart dans sa direction, deux fois plus vite, et toujours
    // vers l'adversaire ; il pèse 1,6 fois plus.
    let d = &mut m.disc;
    d.z = -10.0;
    let (ax, ay) = (d.x + d.vx, d.y + d.vy);
    let heading = math::angle_to(d.x, d.y, ax, ay);
    let run = math::distance(d.x, d.y, ax, ay);
    let rad = heading * math::DEG2RAD;
    d.vx = s * ((math::cos(rad) * f64::from(run + run)) as f32).abs();
    d.vy = (math::sin(rad) * f64::from(run + run)) as f32;
    d.vz = 0.0;
    let weight = math::distance(d.x, d.y, d.x + d.momentum[0], d.y + d.momentum[1]);
    d.momentum[0] = s * (((math::cos(rad) * f64::from(weight)) as f32) * 1.6).abs();
    d.momentum[1] = ((math::sin(rad) * f64::from(weight)) as f32) * 1.6;
    d.momentum[2] *= 1.4;
    d.state = 0x96;
    d.settle_timer = 0;
}

/// État `0x65`, après la frappe : 58 images en tout, touchable après la
/// 20e.
pub fn smash_follow(m: &mut Match, j: usize) {
    m.players[j].substate += 1;
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let p = &mut m.players[j];
    if 0x39 < p.substate {
        p.state = 0;
        p.substate = 0;
    }
    if 0x13 < p.substate {
        get_hit(m, j);
    }
}

/// État `0x6e`, la frappe en saut (C pendant un saut) : de la 7e à la 15e
/// image, une boîte devant le joueur renvoie le disque en cloche
/// (`état 100`), un peu vers le haut ou le bas selon la direction tenue. Le
/// joueur 0 replace le disque devant lui ; le joueur 1 le renvoie d'où il est.
pub fn jumping_smash(m: &mut Match, j: usize) {
    if m.players[j].substate == 2 {
        shout(m, 0x34, [0x40, 0x41]);
    }
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let s = side(j);
    let p = &mut m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    if 6 < p.substate && p.substate < 0x10 {
        let (xi, yi) = (x as i32, y as i32);
        p.catch_box = if j == 0 {
            [xi, yi - 0x1e, xi + 0x50, yi + 0x1e]
        } else {
            [xi - 0x50, yi - 0x1e, xi, yi + 0x1e]
        };
    }
    if p.substate == 7 {
        let tag = if j == 0 { 1 } else { 0 };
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
        if j == 0 {
            let (sx, sy) = ((x + 40.0) - z * 0.4, (y - 20.0) - z * 0.2);
            fx(m, j, 0xd, 0, -45.0, sx, sy, z, 0.0, 0.2, 0.4, 1.0);
            fx(m, j, 0x13, 0, -45.0, sx, sy, z, 0.0, 0.2, 0.4, 1.0);
        } else {
            fx(
                m,
                j,
                0xd,
                0,
                -135.0,
                z * 0.4 + (x - 40.0),
                (y - 20.0) - z * 0.2,
                z,
                0.0,
                0.2,
                0.4,
                1.0,
            );
            let kind = spark_kind(m);
            fx(
                m,
                j,
                kind,
                0,
                -135.0,
                z * 0.4 + x,
                y - z * 0.2,
                z,
                0.0,
                0.2,
                0.4,
                1.0,
            );
        }
    }
    if strikes_disc(m, j, 30.0) {
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        impact_burst(m, j, dx, dy, dz);
        m.sounds.push(0xe);
        m.freeze += 10;
        m.shake_b = 0xf;
        m.shake_on = true;
        m.shake_a = 6;
        m.reset_disc_trail();
        m.disc_trail_length = 0x1e;
        m.disc_trail_step = 1;
        if j == 0 {
            let d = &mut m.disc;
            d.x = x + 70.0;
            d.y = y;
            d.z = z;
        }
        let aim = tilt(m, j);
        let d = &mut m.disc;
        d.spin_angle = match aim {
            Tilt::Up => -10.0,
            Tilt::Down => 10.0,
            Tilt::Straight => 0.0,
        };
        d.state = 100;
        d.settle_timer = 0;
        (d.vx, d.vy) = polar(d.spin_angle, 15.0);
        d.vx *= s;
        d.vz = 12.0;
        d.gravity = 1.6;
        d.momentum = [s * polar(0.0, 3.0).0, 0.0, 13.0];
        m.players[j].state = 0x6f;
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        spray(m, dx, dy, dz, [0.0, 0.4, 1.0], j == 1);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x1b < p.substate {
        p.state = 0xb;
        p.substate = 0x10;
    }
    if 0xf < p.substate {
        get_hit(m, j);
    }
}

/// État `0x6f`, après la frappe en saut : jusqu'à la 28e image, puis la
/// fin du saut. Seul le joueur 0 y peut être touché.
pub fn jumping_smash_follow(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x1b < p.substate {
        p.state = 0xb;
        p.substate = 0x10;
    }
    if j == 0 {
        get_hit(m, j);
    }
}

/// État `0x82`, le lancer triple (C en tenue, charge entamée) : le disque
/// et deux disques volants partent en éventail à la 11e image ; C tenu
/// pendant la préparation ouvre l'éventail (2 degrés par image). Le joueur 1
/// crie avant de lire ses entrées, le joueur 0 après.
pub fn triple_throw(m: &mut Match, j: usize) {
    let substate = m.players[j].substate;
    if j == 1 && substate == 6 {
        shout(m, 0x32, [0x3c, 0x3d]);
    }
    decide(m, 99999, j);
    m.mark_trail(j, 10);
    if j == 0 && substate == 6 {
        shout(m, 0x32, [0x3c, 0x3d]);
    }
    let (x, y) = (m.players[j].x, m.players[j].y);
    let s = side(j);
    if substate == 10 {
        spray(m, x, y, 0.0, [0.2, 0.4, 1.0], j == 1);
        let (tag, turn) = if j == 0 { (1, 0.0) } else { (0, 180.0) };
        fx(
            m,
            j,
            3,
            tag,
            0.0,
            x + 70.0 * s,
            y - 20.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        );
        fx(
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
        );
        fx(m, j, 0x12, 0, turn, x, y, 0.0, 0.0, 1.0, 0.7, 0.4);
        m.reset_disc_trail();
        m.disc_trail_length = 0x1e;
        m.disc_trail_step = 2;
    }
    if substate == 0xc {
        fx(
            m,
            j,
            0xd,
            0,
            0.0,
            x + 40.0 * s,
            y + 20.0,
            0.0,
            0.0,
            0.2,
            0.4,
            1.0,
        );
    }
    let p = &mut m.players[j];
    if p.substate < 0xb && p.held[2] {
        p.facing_scale += 2.0;
    }
    p.substate += 1;
    if p.substate == 0xb {
        release_triple(m, j);
    }
    let p = &mut m.players[j];
    if p.substate == 0xf && 0.0 < 20.0 - p.facing_scale * 10.0 {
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

/// Le lâcher du lancer triple. Sans direction tenue, le disque part droit
/// devant entre les deux volants ; haut ou bas tenu, un volant part droit et
/// le disque du côté tenu. L'ordinateur retire sa variante au lâcher
/// (0 : droit, 1 : haut, 2 : bas).
fn release_triple(m: &mut Match, j: usize) {
    let (x, y, spread) = (m.players[j].x, m.players[j].y, m.players[j].facing_scale);
    let s = side(j);
    let start = x + 45.0 * s;
    m.disc.x = start;
    m.disc.y = y;
    let aim = if cpu_move(m, j).is_some() {
        m.ai_move = m.rand_mod(3);
        match m.ai_move {
            1 => Tilt::Up,
            2 => Tilt::Down,
            _ => Tilt::Straight,
        }
    } else {
        tilt(m, j)
    };
    // L'éventail : 20 degrés plus la charge, de part et d'autre de l'axe.
    let rad = (20.0 + spread) * math::DEG2RAD;
    let (c, sn) = (math::cos(rad), math::sin(rad));
    let (fan_vx, fan_vy) = (s * (c * 9.0) as f32, (sn * 9.0) as f32);
    let (fan_mx, fan_my) = (s * (c * 6.5) as f32, (sn * 6.5) as f32);
    let straight = s * polar(0.0, 9.0).0;
    let launch = |f: &mut crate::engine::Flying, vx: f32, vy: f32| {
        f.active = true;
        f.state = 1;
        f.timer = 0;
        f.x = start;
        f.y = y;
        f.z = -10.0;
        f.vx = vx;
        f.vy = vy;
        f.vz = 0.0;
    };
    let d = &mut m.disc;
    if aim == Tilt::Straight {
        d.state = 0x94;
        d.z = -10.0;
        d.vx = straight;
        d.vy = 0.0;
        d.momentum = [s * polar(0.0, 6.5).0, 0.0, 10.0];
        launch(&mut m.flying[0], fan_vx, -fan_vy);
        launch(&mut m.flying[1], fan_vx, fan_vy);
    } else {
        let toward = if aim == Tilt::Up { -1.0 } else { 1.0 };
        launch(&mut m.flying[0], straight, 0.0);
        d.state = 0x94;
        d.settle_timer = 0;
        d.z = -10.0;
        d.vx = fan_vx;
        d.vy = toward * fan_vy;
        d.vz = 0.0;
        d.momentum = [fan_mx, toward * fan_my, 10.0];
        launch(&mut m.flying[1], fan_vx, -toward * fan_vy);
    }
    m.players[j].facing_scale = 0.0;
}

/// États `0x8c` (↓↑C) et `0x96` (arrière, avant, C en saut), les coups
/// spéciaux : la partie se fige (35 / 30 images), l'adversaire plus
/// longtemps ([`Flaw::FrozenPlayer`]), le chrono recule ; puis une boîte
/// devant le joueur frappe le disque. Rend vrai à la dernière image, où le
/// cerveau ordinateur s'arrête.
pub fn special(m: &mut Match, j: usize, rising: bool) -> bool {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z, substate) = (p.x, p.y, p.z, p.substate);
    if substate == 1 {
        m.sounds.push(9);
        m.sounds.push(if rising { 0x42 } else { 0x44 });
        overlays::banner(m, j);
        let (freeze, stop, clock) = if rising {
            (0x23, 10, 10)
        } else {
            (0x1e, 0xf, 0x14)
        };
        m.freeze += freeze;
        let frozen = if m.has(Flaw::FrozenPlayer) { 1 } else { 1 - j };
        m.hitstop[frozen] += stop;
        m.timer += clock;
    }
    if rising {
        rising_effects(m, j, substate);
    } else {
        sweeping_effects(m, j, substate);
    }
    let reach = if rising { (9, 0x15) } else { (0xe, 0x15) };
    let cpu = cpu_move(m, j).is_some();
    let p = &mut m.players[j];
    if reach.0 < p.substate && p.substate < reach.1 {
        let (xi, yi) = (x as i32, y as i32);
        p.catch_box = match (rising, j) {
            (true, 0) => [xi - 0x1e, yi - 0x28, xi + 0x32, yi + 0x28],
            (true, _) => [xi - 0x32, yi - 0x28, xi + 0x1e, yi + 0x28],
            (false, 0) => [xi - 0x1e, yi - 0x32, xi + 0x46, yi + 0x32],
            // L'ordinateur porte son balayage plus loin que le second joueur.
            (false, _) => [
                xi - if cpu { 0x50 } else { 0x46 },
                yi - 0x32,
                xi + 0x1e,
                yi + 0x32,
            ],
        };
    }
    if rising {
        if strikes_disc(m, j, 30.0) {
            rising_hit(m, j);
        }
        if 0x13 < m.players[j].substate {
            get_hit(m, j);
        }
        let p = &mut m.players[j];
        p.substate += 1;
        if 0x2d < p.substate {
            p.state = 10;
            p.substate = 0;
            return true;
        }
    } else {
        let z_range = if j == 0 { 50.0 } else { 40.0 };
        if strikes_disc(m, j, z_range) {
            let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
            impact_burst(m, j, dx, dy, dz);
            m.special_flash(dx, dy, dz, 50.0);
            m.freeze += 0x14;
            m.players[j].state = 0x97;
            m.sounds.push(0x45);
            let d = &mut m.disc;
            d.x = x + 80.0 * s;
            d.y = y;
            d.z = z;
            d.state = if j == 0 { 0x66 } else { 0x68 };
            let c = math::cos(0.0);
            d.vx = s * ((c * 14.5) as f32) + s * ((c * 14.5) as f32);
            d.vy = 0.0;
            d.vz = 0.0;
            d.momentum = [s * ((c * 2.5) as f32) + s * ((c * 2.5) as f32), 0.0, 7.0];
        }
        let p = &mut m.players[j];
        p.substate += 1;
        if 0x19 < p.substate {
            p.state = 0xb;
            p.substate = 10;
            return true;
        }
    }
    false
}

fn rising_effects(m: &mut Match, j: usize, substate: i32) {
    if substate != 8 {
        return;
    }
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    m.sounds.push(0x35);
    for _ in 0..100 {
        let angle = m.rand_mod(280) as f32 - 140.0;
        let vz = -((m.rand_mod(20) + 1) as f32);
        let speed = m.rand_mod(300) as f32 * 0.01;
        m.fx_emit_a(x + 60.0, y, 0.0, [1.0, 1.0, 0.4], speed, vz, angle);
    }
    if j == 0 {
        for i in 0..3 {
            fx(
                m,
                j,
                0xd,
                0,
                270.0,
                x + 40.0 + (i * 5) as f32,
                y - (i * 40) as f32,
                0.0,
                0.0,
                1.0,
                0.4,
                0.1,
            );
        }
        fx(
            m,
            j,
            0x13,
            0,
            210.0,
            x + 60.0,
            y - 50.0,
            0.0,
            0.0,
            1.0,
            0.6,
            0.2,
        );
        fx(
            m,
            j,
            0x13,
            0,
            250.0,
            x + 100.0,
            y - 30.0,
            0.0,
            0.0,
            1.0,
            0.2,
            0.1,
        );
        fx(m, j, 0xf, 0, 50.0, x, y, z, 0.0, 0.8, 0.4, 0.2);
    } else {
        for i in 0..3 {
            fx(
                m,
                j,
                0xd,
                0,
                270.0,
                (x - 40.0) - (i * 5) as f32,
                y - (i * 40) as f32,
                0.0,
                0.0,
                1.0,
                0.4,
                0.1,
            );
        }
        fx(
            m,
            j,
            0x13,
            0,
            150.0,
            x - 60.0,
            y - 50.0,
            0.0,
            0.0,
            1.0,
            0.6,
            0.2,
        );
        fx(
            m,
            j,
            0x13,
            0,
            110.0,
            x - 100.0,
            y - 30.0,
            0.0,
            0.0,
            1.0,
            0.2,
            0.1,
        );
        fx(m, j, 0xf, 0, 130.0, x - 60.0, y, z, 0.0, 0.8, 0.4, 0.2);
    }
    for _ in 0..20 {
        let angle = m.rand_mod(40) as f32 + 250.0;
        let speed = m.rand_mod(10) as f32 + 2.0;
        let r = m.rand_mod(80) as f32;
        let sy = if j == 0 { r + y } else { y - r };
        let sx = m.rand_mod(100) as f32 + x + 20.0;
        m.fx_emit_b(sx, sy, z, [0.4, 0.2, 0.6], speed, angle);
    }
}

fn sweeping_effects(m: &mut Match, j: usize, substate: i32) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    if substate == 10 {
        m.sounds.push(0x35);
    }
    if substate == 0xe {
        if j == 0 {
            fx(
                m,
                j,
                0xd,
                0,
                60.0,
                (x + 40.0) - z * 0.5,
                y - 100.0,
                z,
                0.0,
                1.0,
                0.4,
                0.2,
            );
            fx(
                m,
                j,
                0xd,
                0,
                60.0,
                (x + 10.0) - z * 0.5,
                y - 160.0,
                z,
                0.0,
                1.0,
                0.2,
                0.05,
            );
            fx(m, j, 1, 1, 0.0, x, y, z - 20.0, 0.0, 0.0, 0.0, 0.0);
            let kind = spark_kind(m);
            fx(
                m,
                j,
                kind,
                0,
                240.0,
                (x + 60.0) - z * 0.5,
                y + 10.0,
                z - 100.0,
                0.0,
                1.0,
                0.4,
                0.2,
            );
        } else {
            fx(
                m,
                j,
                0xd,
                0,
                0.0,
                z * 0.5 + (x - 40.0),
                y - 100.0,
                z,
                0.0,
                1.0,
                0.4,
                0.2,
            );
            fx(
                m,
                j,
                0xd,
                0,
                120.0,
                z * 0.5 + (x - 10.0),
                y - 160.0,
                z,
                0.0,
                1.0,
                0.2,
                0.05,
            );
            fx(m, j, 1, 0, 0.0, x, y, z - 20.0, 0.0, 0.0, 0.0, 0.0);
            let kind = spark_kind(m);
            fx(
                m,
                j,
                kind,
                0,
                300.0,
                z * 0.5 + (x - 60.0),
                y,
                z - 100.0,
                0.0,
                1.0,
                0.4,
                0.2,
            );
        }
        let p = &mut m.players[j];
        p.vx *= 0.5;
        p.vy *= 0.5;
    }
}

/// Le disque frappé par `↓↑C` : renvoyé droit vers le ciel (`état 0x15`,
/// `vz = 13`) au-dessus du joueur, qui passe en `0x8f` puis `0x8d`. Seul le
/// joueur 0 marque l'impact d'un éclat ; l'ordinateur tire sa charge au
/// hasard au lieu de la remettre à zéro.
fn rising_hit(m: &mut Match, j: usize) {
    if j == 0 {
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        let angle = m.rand_mod(360) as f32;
        m.overlay(0x77, dx, dy + dz, 0.0, angle, [0.0; 3]);
    }
    m.sounds.push(8);
    let (x, y) = (m.players[j].x, m.players[j].y);
    let d = &mut m.disc;
    d.x = x + 30.0 * side(j);
    d.y = y - 20.0;
    d.z = -10.0;
    d.state = 0x15;
    d.vx = 0.0;
    d.vy = 0.0;
    d.vz = 13.0;
    m.freeze += 0x14;
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    impact_burst(m, j, dx, dy, dz);
    m.special_flash(dx, dy, dz, 100.0);
    m.players[j].state = 0x8f;
    m.players[j].facing_scale = if cpu_move(m, j).is_some() {
        m.rand_mod(30) as f32
    } else {
        0.0
    };
    m.shake_b = 0x1e;
    m.shake_on = true;
    m.shake_a = 0xc;
}

/// État `0x8f`, l'élan du `↓↑C` : 36 images, puis `0x8d`.
pub fn rising_windup(m: &mut Match, j: usize) -> bool {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x23 < p.substate {
        p.state = 0x8d;
        p.substate = 0;
        return true;
    }
    false
}

/// État `0x8d`, la charge du `↓↑C` : chaque nouvel appui sur A ajoute 3 à
/// la force (l'ordinateur n'en ajoute pas), pendant que le disque monte puis
/// retombe ; quand il redescend sous `z = −120`, le joueur frappe (`0x8e`).
/// L'adversaire est gelé quatre images toutes les cinq.
pub fn rising_charge(m: &mut Match, j: usize) -> bool {
    let p = &m.players[j];
    if cpu_move(m, j).is_none() && !p.held[0] && m.input[j].a {
        m.players[j].facing_scale += 3.0;
    }
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let p = &m.players[j];
    let (x, y, z, substate) = (p.x, p.y, p.z, p.substate);
    for _ in 0..2 {
        let angle = m.rand_mod(40) as f32 + 250.0;
        let speed = m.rand_mod(18) as f32 + 2.0;
        let sy = (m.rand_mod(100) as f32 + y) - 50.0;
        let sx = (m.rand_mod(100) as f32 + x) - 50.0;
        m.fx_emit_b(sx, sy, z, [1.0, 0.4, 0.1], speed, angle);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(10) as f32 + 2.0;
        m.fx_emit_b(x, y, z, [0.1, 0.2, 0.8], speed, angle);
    }
    if substate % 4 == 0 {
        // Une étincelle posée directement à une place tirée parmi les 30 du
        // joueur dans la réserve des effets `0x13`/`0x14` (les 30 suivantes
        // pour le joueur 1), si elle est libre ; son angle n'est tiré qu'alors.
        let slot = m.rand_mod(30) as usize + 30 * j;
        if !m.fx.used(SPARKS, slot) {
            let angle = m.rand_mod(0x167) as f32;
            let spark = Effect {
                angle,
                x,
                y: y - 40.0,
                z: 0.0,
                timer: 0,
                color: [0.6, 0.6, 0.8],
                tag: 0,
            };
            m.fx.place(SPARKS, slot, spark);
        }
        let angle = m.rand_mod(180) as f32 - 90.0;
        fx(m, j, 0xc, 0, angle, x, y, 0.0, 0.0, 0.8, 0.4, 0.2);
    }
    m.shake_b = 4;
    m.shake_on = true;
    m.shake_a += 1;
    let p = &mut m.players[j];
    if p.substate % 5 == 0 {
        m.hitstop[1 - j] += 4;
    }
    p.substate += 1;
    if -120.0 <= m.disc.z {
        p.state = 0x8e;
        p.substate = 0;
        m.sounds.push(0xe);
        m.sounds.push(6);
        m.sounds.push(0x43);
        return true;
    }
    false
}

/// État `0x8e`, la frappe du `↓↑C` : des effets, puis la reprise après 50
/// images. (Le renvoi du disque est fait par le cerveau du disque.)
pub fn rising_strike(m: &mut Match, j: usize) -> bool {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z, substate) = (p.x, p.y, p.z, p.substate);
    if substate == 5 {
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        impact_burst(m, j, dx, dy, dz);
        if j == 0 {
            fx(m, j, 10, 0, 55.0, x, y - 40.0, 0.0, 0.0, 1.0, 0.2, 0.0);
            fx(m, j, 10, 0, -35.0, x, y - 30.0, 0.0, 0.0, 1.0, 0.2, 0.0);
            fx(m, j, 0xf, 0, 50.0, x, y, z, 0.0, 1.0, 0.7, 0.4);
        } else {
            fx(m, j, 10, 0, 125.0, dx, dy - 40.0, 0.0, 0.0, 1.0, 0.2, 0.0);
            fx(m, j, 10, 0, -145.0, dx, dy - 30.0, 0.0, 0.0, 1.0, 0.2, 0.0);
            fx(m, j, 0xf, 0, 130.0, x, y, z, 0.0, 1.0, 0.7, 0.4);
        }
    }
    if substate == 6 {
        m.sounds.push(0x36);
        m.sounds.push(0x36);
    }
    if substate == 10 {
        let angle = if j == 0 { 10.0 } else { 170.0 };
        fx(
            m,
            j,
            0xd,
            0,
            angle,
            x - 40.0 * s,
            y - 65.0,
            0.0,
            0.0,
            0.2,
            0.4,
            1.0,
        );
        let kind = spark_kind(m);
        fx(
            m,
            j,
            kind,
            0,
            angle,
            x + 80.0 * s,
            y - 35.0,
            0.0,
            0.0,
            1.0,
            0.4,
            0.1,
        );
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        for _ in 0..40 {
            let angle = m.rand_mod(360) as f32;
            let speed = m.rand_mod(30) as f32 + 2.0;
            m.fx_emit_b(dx, dy, dz, [1.0, 0.4, 0.2], speed, angle);
        }
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x31 < p.substate {
        p.state = 10;
        p.substate = 0;
        return true;
    }
    false
}

/// État `0x97`, après la frappe du balayage : 26 images, puis la fin du
/// saut. Le joueur 1 pousse son cri avant de lire ses entrées.
pub fn sweeping_follow(m: &mut Match, j: usize) -> bool {
    if j == 0 {
        decide(m, 99999, j);
        m.mark_trail(j, 0xf);
    }
    if !m.shouted[j] {
        m.sounds.push(0x36);
        m.shouted[j] = true;
    }
    if j == 1 {
        decide(m, 99999, j);
        m.mark_trail(j, 0xf);
    }
    if m.players[j].substate == 0x14 {
        let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
        for _ in 0..40 {
            let angle = m.rand_mod(360) as f32;
            let speed = m.rand_mod(30) as f32 + 2.0;
            m.fx_emit_b(dx, dy, dz, [1.0, 0.4, 0.2], speed, angle);
        }
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x19 < p.substate {
        p.state = 0xb;
        p.substate = 10;
        return true;
    }
    false
}

/// La gerbe d'un impact (éclats, étincelles, onde), purement visuelle mais
/// qui tire au hasard : `FUN_0054c7c0(x, y, z)` pour le joueur 0,
/// `FUN_00564230` (la même, avec les effets du joueur 1) pour le joueur 1.
pub fn impact_burst(m: &mut Match, j: usize, x: f32, y: f32, z: f32) {
    for _ in 0..3 {
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
    let angle = m.rand_mod(180) as f32 - 90.0;
    fx(m, j, 0xc, 0, angle, x, y, z, 0.0, 0.8, 0.4, 0.2);
    for _ in 0..6 {
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 9, 0, angle, x, y, z, 0.0, 0.4, 1.0, 0.1);
    }
    fx(m, j, 0x16, 0, 40.0, x, y, z, 0.0, 1.0, 0.0, 0.0);
    for _ in 0..40 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(30) as f32 + 2.0;
        m.fx_emit_b(x, y, z, [1.0, 0.4, 0.2], speed, angle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::flaws::Flaws;
    use crate::engine::fighter::brain::control;
    use crate::engine::jet::players;

    fn arena() -> Match {
        let mut m = Match::new(players(), crate::rng::Rng::new(1));
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.players[0].x = 100.0;
        m.players[0].y = 250.0;
        m.players[1].x = 540.0;
        m.players[1].y = 250.0;
        m
    }

    #[test]
    fn la_frappe_renvoie_le_disque_deux_fois_plus_vite() {
        let mut m = arena();
        m.players[0].state = 100;
        m.players[0].substate = 8;
        m.disc.x = 140.0;
        m.disc.y = 250.0;
        m.disc.z = -5.0;
        m.disc.vx = -6.0;
        m.disc.vy = 0.0;
        m.disc.hitbox = [122, 232, 158, 268];
        m.disc.momentum = [-4.0, 0.0, 10.0];
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 0x65);
        let d = &m.disc;
        assert_eq!(d.state, 0x96);
        assert!(
            (d.vx - 12.0).abs() < 1e-3,
            "renvoyé vers l'adversaire : {}",
            d.vx
        );
        assert!((d.momentum[0] - 6.4).abs() < 1e-3);
        assert!((d.momentum[2] - 14.0).abs() < 1e-4);
    }

    #[test]
    fn la_frappe_du_joueur_1_renvoie_vers_la_gauche() {
        let mut m = arena();
        m.players[1].state = 100;
        m.players[1].substate = 8;
        m.disc.x = 500.0;
        m.disc.y = 250.0;
        m.disc.z = -5.0;
        m.disc.vx = 6.0;
        m.disc.hitbox = [482, 232, 518, 268];
        m.disc.momentum = [4.0, 0.0, 10.0];
        control(&mut m, 1);
        assert_eq!(m.players[1].state, 0x65);
        assert!((m.disc.vx + 12.0).abs() < 1e-3, "{}", m.disc.vx);
        assert!((m.disc.momentum[0] + 6.4).abs() < 1e-3);
    }

    #[test]
    fn le_lancer_triple_ouvre_un_eventail() {
        let mut m = arena();
        m.players[0].state = 0x82;
        m.players[0].facing_scale = 1.0;
        for _ in 0..11 {
            control(&mut m, 0);
        }
        assert_eq!(m.disc.state, 0x94);
        let (a, b) = (&m.flying[0], &m.flying[1]);
        assert!(a.active && b.active);
        assert!(a.vy < 0.0 && b.vy > 0.0, "de part et d'autre");
        assert_eq!(m.disc.vy, 0.0, "le disque droit devant");
    }

    #[test]
    fn le_coup_special_fige_la_partie_et_l_adversaire() {
        let mut m = arena();
        m.players[0].state = 0x8c;
        m.players[0].substate = 1;
        control(&mut m, 0);
        assert_eq!((m.freeze, m.hitstop[1], m.timer), (0x23, 10, 10));
        assert!(m.banners[0].is_some());
        for (flaws, hitstop) in [(Flaws::NONE, [10, 0]), (Flaws::ALL, [0, 10])] {
            let mut m = arena();
            m.flaws = flaws;
            m.players[1].state = 0x8c;
            m.players[1].substate = 1;
            control(&mut m, 1);
            assert_eq!(m.hitstop, hitstop);
            assert!(m.banners[1].is_some());
        }
    }
}
