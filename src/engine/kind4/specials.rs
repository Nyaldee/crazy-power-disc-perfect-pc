//! Les coups de la sorte 4 dans le cerveau (états `100..0x96`, hors du
//! moteur commun), d'après `FUN_005f4b40` (joueur 0), `FUN_0060d9a0`
//! (joueur 1) et `FUN_00625d00` (ordinateur), qui ne diffèrent ici que par le
//! choix des directions : le joueur les tient, l'ordinateur les lit dans
//! [`Match::ai_move`].
//!
//! - C et une direction à l'état prêt (`0x78..0x7f`) : un élan dans l'une des
//!   huit directions, qui attrape le disque au passage ; elle glisse alors
//!   (`0x80`) puis le relance (`0x81`).
//! - C au rattrapage (`0x6e`) : la frappe, qui pousse le disque devant elle
//!   en accélérant (le disque `0x7e`).
//! - C en tenue (100) : le tir en biais de 70°, qui rebondit sur les bords
//!   (`0x7d`).
//! - →←C en tenue (`0x8c`) : le super, le disque porté au-dessus d'elle,
//!   qu'elle déplace de haut en bas avant qu'il ne parte (`0x7f`).
//! - ↓↑C en saut (`0x96`) : la charge, qui la laisse sous tension
//!   ([`power`]) : sa jauge reste pleine tant qu'elle dure.
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::brain::{CatchFx, catch_fx};
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::moves;
use crate::engine::fighter::physics::skid_marks;
use crate::engine::fighter::receive::check_goal_line;
use crate::engine::fighter::strikes::{burst, release_trail};
use crate::engine::fighter::throws::linger;
use crate::engine::fighter::{Skid, Tilt, cpu_move, decide, fx, profile_of, side, tilt, tilts_up};
use crate::engine::math::polar;
use crate::engine::{Match, collide_box, overlays};

/// Le bleu des gerbes de lâcher.
const BLUE: [f32; 3] = [0.2, 0.4, 1.0];
/// Le violet des traînées.
const VIOLET: [f32; 3] = [0.5, 0.2, 0.5];

/// Les états de coup de la sorte 4 dans le cerveau ; `None` pour un état
/// commun.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    match m.players[j].state {
        100 => steep_throw(m, j),
        0x6e => strike(m, j),
        0x78..=0x7f => dash(m, j),
        0x80 => slide(m, j),
        0x81 => slide_throw(m, j),
        0x8c => super_throw(m, j),
        0x96 => charge(m, j),
        // Gagner la manche lui retire sa charge.
        200 => return Some(moves::pose_with(m, j, lose_power)),
        _ => return None,
    }
    Some(false)
}

/// L'une de `voices` au hasard, puis `then`.
fn cry(m: &mut Match, voices: [u32; 2], then: u32) {
    let voice = if m.rand_mod(2) == 0 {
        voices[0]
    } else {
        voices[1]
    };
    m.sounds.push(voice);
    m.sounds.push(then);
}

/// Le retour à l'état prêt.
fn stand(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.facing_scale = 1.0;
    p.state = 0;
    p.substate = 0;
}

/// État 100, le tir en biais (C en tenue) : à sa onzième image (elle compte
/// deux par deux jusque-là, son cri part à la deuxième, [`Flaw::LostCry`]), le disque part à 70° vers le haut ou le bas (`0x7d`), au
/// hasard sans direction ; à la dix-huitième, elle tient la pose jusqu'à ce
/// que l'échelle atteigne 2,6, puis se relève.
fn steep_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 8);
    if m.players[j].substate == if m.has(Flaw::LostCry) { 1 } else { 2 } {
        cry(m, [0x95, 0x96], 0x8c);
    }
    let p = &mut m.players[j];
    if p.substate < 10 {
        p.substate += 1;
    }
    p.substate += 1;
    if p.substate == 0xb {
        steep_release(m, j);
    }
    linger(m, j, 0x12, 26.0);
    if 0x17 < m.players[j].substate {
        stand(m, j);
    }
    get_hit(m, j);
}

/// Le lâcher du tir en biais (onzième image de [`steep_throw`]) : le disque
/// part à 70° (`0x7d`), dans une gerbe d'éclairs.
fn steep_release(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y) = (m.players[j].x, m.players[j].y);
    let turn = if j == 0 { 0.0 } else { 180.0 };
    release_trail(m);
    let d = &mut m.disc;
    d.x = x + 60.0 * s;
    d.y = y;
    // Le joueur 1 garde le compteur, l'élan vertical et la pesanteur du
    // disque.
    if j == 0 {
        d.settle_timer = 0;
        d.vz = 0.0;
        d.gravity = 0.0;
    }
    d.state = 0x7d;
    d.z = -10.0;
    let tag = if j == 0 { 1 } else { 0 };
    fx(m, j, 3, tag, 0.0, x + 50.0 * s, y - 30.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    fx(m, j, 0x12, 0, turn, x, y, 0.0, 0.0, 1.0, 0.7, 0.4);
    let up = tilts_up(m, j);
    let angle = if up { -70.0 } else { 70.0 };
    let (vx, vy) = polar(angle, 19.0);
    let (mx, my) = polar(angle, 10.0);
    let d = &mut m.disc;
    d.vx = vx * s;
    d.vy = vy;
    d.momentum = [mx * s, my, 10.0];
    let (dx, dy, dz) = (d.x, d.y, d.z);
    // L'angle des effets, retourné pour le joueur 1.
    let heading = if j == 0 { angle } else { 180.0 - angle };
    m.fx_spawn(5, 0, heading, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    let flash_x = if up { x + 60.0 * s } else { x };
    fx(m, j, 0xd, 0, heading, flash_x, y + 10.0, 0.0, 0.0, 0.2, 0.4, 1.0);
    m.fx_spawn(0x21, 0, heading, dx, dy, dz, 0.0, 0.7, 0.2, 1.0);
    m.fx_spawn(0x29, 0, heading, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
    m.players[j].facing_scale = 0.0;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0x6e`, la frappe (C au rattrapage) : elle se fige quatre images
/// ([`Flaw::FrozenPlayer`]) ; à sa onzième image,
/// elle recule et pousse devant elle le disque (`0x7e`), qui part lentement
/// et accélère ; elle retombe comme d'un saut.
fn strike(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 8);
    if m.players[j].substate < 10 {
        m.players[j].substate += 1;
    }
    if m.players[j].substate == 1 {
        let frozen = if m.has(Flaw::FrozenPlayer) { 0 } else { j };
        m.hitstop[frozen] += 4;
        cry(m, [0x99, 0x9a], 0x8e);
    }
    if m.players[j].substate == 0xb {
        strike_release(m, j);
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

/// Le lâcher de la frappe (onzième image de [`strike`]) : elle recule et le
/// disque part devant elle (`0x7e`), droit ou en biais.
fn strike_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &mut m.players[j];
    p.vx = -3.0 * s;
    p.vy = 0.0;
    p.speed = 6.0;
    let (x, y, z) = (p.x, p.y, p.z);
    release_trail(m);
    let (straight, _) = polar(0.0, 1.5);
    let (slanted, _) = polar(0.0, 1.0);
    let (vx, vy) = match tilt(m, j) {
        Tilt::Straight => (straight, 0.0),
        Tilt::Down => (slanted, 1.5),
        Tilt::Up => (slanted, -1.5),
    };
    let (push, _) = polar(0.0, 6.0);
    let d = &mut m.disc;
    d.x = x + 60.0 * s;
    d.y = y;
    d.z = z;
    d.state = 0x7e;
    d.vx = vx * s;
    d.vy = vy;
    d.vz = 0.0;
    // Le joueur 1 garde la pesanteur du disque.
    if j == 0 {
        d.gravity = 0.0;
    }
    d.momentum = [push * s, 0.0, 10.0];
    let (dx, dy, dz) = (d.x, d.y, d.z);
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, dz], BLUE, 50, 8);
    let tag = if j == 0 { 1 } else { 0 };
    fx(m, j, 3, tag, 0.0, x - z * s, y + z, z, 0.0, 0.0, 0.0, 0.0);
    let turn = if j == 0 { 0.0 } else { 180.0 };
    m.fx_spawn(5, 0, turn, dx - 400.0, dy, dz, 0.0, 0.0, 0.0, 0.0);
    fx(
        m,
        j,
        0xd,
        0,
        turn,
        x - (40.0 + dz) * s,
        y - 40.0,
        dz,
        0.0,
        0.2,
        0.4,
        1.0,
    );
}

/// La direction de chaque élan (`0x78` à `0x7f`), en degrés : gauche, droite,
/// haut, bas, puis les diagonales haut gauche, haut droite, bas gauche et
/// bas droite.
const DASH_HEADING: [f32; 8] = [180.0, 0.0, -90.0, 90.0, -135.0, -45.0, 135.0, 45.0];

/// Les traces de pas de l'élan, devant et derrière elle.
const DASH_SKID: Skid = Skid {
    front: [25.0, 23.0],
    back: [-20.0, -10.0],
};

/// États `0x78..0x7f`, l'élan : il part à sa deuxième image dans une
/// secousse et file de la 5e ; de la 5e à la 13e image, une boîte de ±45
/// autour d'elle attrape le disque, et elle glisse alors (`0x80`) de l'élan
/// du disque. Elle se relève après sa 28e image.
fn dash(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    if m.players[j].substate == 1 {
        m.sounds.push(0x8d);
    }
    m.players[j].substate += 1;
    let p = &m.players[j];
    let (x, y, z, substate) = (p.x, p.y, p.z, p.substate);
    let heading = DASH_HEADING[(p.state - 0x78) as usize];
    if substate == 2 {
        dash_burst(m, j, heading);
    }
    if substate == 6 {
        fx(m, j, 0x2a, 0, heading, x, y, z, 0.0, 1.0, 0.6, 0.2);
    }
    if 8 < substate {
        skid_marks(m, j, DASH_SKID);
    }
    let p = &mut m.players[j];
    if 0x1b < p.substate {
        p.facing_scale = 1.0;
        p.state = 10;
        p.substate = 0;
    }
    if p.substate < 5 || 0xc < p.substate {
        get_hit(m, j);
    } else {
        let (xi, yi) = (p.x as i32, p.y as i32);
        p.catch_box = [xi - 0x2d, yi - 0x2d, xi + 0x2d, yi + 0x2d];
    }
    let p = &m.players[j];
    if !m.disc.uncatchable && collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, 40.0) {
        dash_catch(m, j);
    }
}

/// Le départ de l'élan : la secousse, la poussière, et des traînées vers
/// l'arrière.
fn dash_burst(m: &mut Match, j: usize, heading: f32) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    m.shake_b = 10;
    m.shake_on = true;
    m.shake_a = 6;
    fx(m, j, 0xf, 0, 30.0, x, y, z, 0.0, 1.0, 1.0, 1.0);
    fx(m, j, 10, 0, heading, x, y, 0.0, 0.0, 1.0, 0.6, 0.2);
    let wake = if heading <= 0.0 {
        heading + 180.0
    } else {
        heading - 180.0
    };
    for _ in 0..0x14 {
        let speed = m.rand_mod(50) as f32;
        let ty = (m.rand_mod(40) as f32 + y) - 20.0;
        let tx = (m.rand_mod(40) as f32 + x) - 20.0;
        m.fx_emit_b(tx, ty, z, VIOLET, speed, wake);
    }
    for _ in 0..0x1e {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        let ty = (m.rand_mod(60) as f32 + y) - 30.0;
        let tx = (m.rand_mod(60) as f32 + x) - 30.0;
        m.fx_emit_a(tx, ty, z, [0.7, 0.2, 0.8], speed, vz, angle);
    }
}

/// Le disque attrapé en élan : elle le tient (`6`) et glisse (`0x80`),
/// poussée de cinq fois son élan.
fn dash_catch(m: &mut Match, j: usize) {
    m.sounds.push(5);
    m.disc.hitbox = [0; 4];
    m.hitstop[j] += 4;
    catch_fx(
        m,
        j,
        CatchFx {
            flash_dx: 0.0,
            flash_dy: -10.0,
            flash_z: 0.0,
            spark_dx: 10.0,
            spark_z: 0.0,
            spray_dx: 0.0,
            spray: 180,
            spray_base: 90.0,
            spray_speed: 10,
        },
    );
    let d = &mut m.disc;
    d.z = -10.0;
    d.state = 6;
    // Le joueur 1 ne pose pas le compteur du disque.
    if j == 0 {
        d.settle_timer = 100;
    }
    let [mx, my, _] = d.momentum;
    let p = &mut m.players[j];
    p.substate = 0;
    p.state = 0x80;
    p.vx += mx * 5.0;
    p.vy += my * 5.0;
}

/// État `0x80`, la glissade : elle laisse des traces et des étincelles
/// jaunes, et relance (`0x81`) quand sa vitesse retombe sous 2. Poussée
/// derrière sa ligne, elle est projetée, sauf ruée.
fn slide(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    m.players[j].substate += 1;
    let skid = profile_of(m, j).physics.slide_skid;
    skid_marks(m, j, skid);
    let (x, y, dz) = (m.players[j].x, m.players[j].y, m.disc.z);
    for _ in 0..6 {
        for (tx, ty) in [(x + 30.0, y + 25.0), (x - 30.0, y)] {
            let angle = m.rand_mod(360) as f32;
            let vz = -(m.rand_mod(8) as f32);
            let speed = m.rand_mod(4) as f32;
            m.fx_emit_a(tx, ty, dz, [1.0, 0.8, 0.0], speed, vz, angle);
        }
    }
    let p = &mut m.players[j];
    if -2.0 < p.vx && p.vx < 2.0 {
        p.facing_scale = 1.0;
        p.substate = 0;
        p.state = 0x81;
    }
    // Le joueur 1 projeté se redresse.
    if check_goal_line(m, j, true) && j == 1 {
        m.players[j].facing_scale = 1.0;
    }
}

/// État `0x81`, la relance de la glissade : le disque reste sur elle
/// jusqu'à sa onzième image, puis part (`1`) droit ou en biais ; à la
/// dix-huitième, elle tient la pose jusqu'à ce que l'échelle atteigne 2.
fn slide_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 8);
    if m.players[j].substate == 6 {
        cry(m, [0x97, 0x98], 0x8c);
    }
    m.players[j].substate += 1;
    let p = &m.players[j];
    if p.substate < 0xb {
        m.disc.x = p.x;
        m.disc.y = p.y;
    } else if p.substate == 0xb {
        slide_release(m, j);
    }
    linger(m, j, 0x12, 20.0);
    if 0x17 < m.players[j].substate {
        stand(m, j);
    }
    get_hit(m, j);
}

/// Les lancers de la relance, par joueur : le biais, la vitesse, l'élan et
/// son poids. Le joueur 1 lance plus fort et plus ouvert.
const SLIDE_SLANT: [f32; 2] = [20.0, 25.0];
const SLIDE_SPEED: [f32; 2] = [15.0, 18.0];
const SLIDE_PUSH: [f32; 2] = [1.0, 3.8];
const SLIDE_WEIGHT: [f32; 2] = [12.0, 10.0];

/// Le lâcher de la relance (onzième image de [`slide_throw`]) : le disque
/// part (`1`) droit ou en biais, dans une gerbe violette.
fn slide_release(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y) = (m.players[j].x, m.players[j].y);
    release_trail(m);
    m.disc.x = x + 90.0 * s;
    m.disc.y = y;
    // Le joueur 1 ne tire pas le compteur du disque au hasard.
    m.disc.settle_timer = if j == 0 { m.rand_mod(6) } else { 0 };
    m.disc.state = 1;
    m.disc.z = -10.0;
    let aim = tilt(m, j);
    let angle = match aim {
        Tilt::Straight => 0.0,
        Tilt::Down => SLIDE_SLANT[j],
        Tilt::Up => -SLIDE_SLANT[j],
    };
    let (vx, vy) = polar(angle, SLIDE_SPEED[j]);
    let (mx, my) = polar(angle, SLIDE_PUSH[j]);
    let d = &mut m.disc;
    d.vx = vx * s;
    d.vy = vy;
    d.momentum = [mx * s, my, SLIDE_WEIGHT[j]];
    let (dx, dy) = (d.x, d.y);
    // Les effets suivent le biais du joueur 0, retourné pour le joueur 1 :
    // son biais bas à 155°, son biais haut à 205°, mais une traînée à 0° vers
    // le haut ; ses étincelles du tir droit sont toujours `0x13`.
    let (wake, flash, sparks, spark_at) = match (aim, j) {
        (Tilt::Straight, 0) => (0.0, 0.0, 0.0, (x + 60.0, y + 10.0)),
        (Tilt::Straight, _) => (180.0, 180.0, 180.0, (x - 60.0, y + 10.0)),
        (Tilt::Down, 0) => (20.0, 20.0, 20.0, (x + 50.0, y + 20.0)),
        (Tilt::Down, _) => (155.0, 155.0, 155.0, (x - 50.0, y + 20.0)),
        (Tilt::Up, 0) => (-20.0, -20.0, -20.0, (x + 50.0, y - 10.0)),
        (Tilt::Up, _) => (0.0, 205.0, 205.0, (x - 50.0, y - 10.0)),
    };
    m.fx_spawn(5, 0, wake, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    let flash_at = match aim {
        Tilt::Straight => (x - 20.0 * s, y + 10.0),
        Tilt::Down => (x, y + 10.0),
        Tilt::Up => (x, y),
    };
    fx(
        m, j, 0xd, 0, flash, flash_at.0, flash_at.1, 0.0, 0.0, 0.2, 0.4, 1.0,
    );
    let kind = if m.rand_mod(2) == 0 || (aim == Tilt::Straight && j == 1) {
        0x13
    } else {
        0x14
    };
    fx(
        m, j, kind, 0, sparks, spark_at.0, spark_at.1, 0.0, 0.0, 0.2, 0.4, 1.0,
    );
    for _ in 0..0x1e {
        let speed = m.rand_mod(50) as f32;
        let (ty, tx, angle) = match aim {
            Tilt::Straight => {
                let ty = m.rand_mod(20) as f32 + y;
                (ty, m.rand_mod(20) as f32 + x, 0.0)
            }
            Tilt::Down => {
                let ty = m.rand_mod(20) as f32 + y + 10.0;
                (ty, m.rand_mod(20) as f32 + x + 10.0, SLIDE_SLANT[j])
            }
            Tilt::Up => {
                let ty = y - m.rand_mod(20) as f32;
                (ty, x - m.rand_mod(20) as f32, -25.0)
            }
        };
        m.fx_emit_b(tx, ty, 0.0, VIOLET, speed, angle);
    }
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0x8c`, le super : la partie se fige 40 images ; à sa 14e image, le
/// disque monte devant elle (`0x7f`), qu'elle mène de haut en bas jusqu'à sa
/// 77e image, puis qui part en tempête ; elle se relève après sa centième.
fn super_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let substate = m.players[j].substate;
    if substate == 1 {
        m.sounds.push(9);
        overlays::banner(m, j);
        m.freeze += 0x28;
    }
    if substate == 9 {
        m.sounds.push(0x9b);
        m.sounds.push(0x8c);
    }
    m.players[j].substate += 1;
    let substate = m.players[j].substate;
    if substate == 0xe {
        super_launch(m, j);
    }
    if substate < 0x4d {
        steer_super(m, j);
    } else {
        super_storm(m, j);
    }
    if 99 < m.players[j].substate {
        stand(m, j);
    }
}

/// Le départ du super (quatorzième image de [`super_throw`]) : le disque
/// monte devant elle (`0x7f`).
fn super_launch(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let ahead = x + 80.0 * s;
    release_trail(m);
    let (push, _) = polar(0.0, 3.8);
    let d = &mut m.disc;
    d.x = ahead;
    d.y = y + 1.0;
    d.state = 0x7f;
    d.z = -10.0;
    d.settle_timer = 0;
    d.vx = -3.0 * s;
    d.vy = 0.0;
    d.vz = 10.0;
    d.gravity = 0.27;
    d.momentum = [push * s, 0.0, 10.0];
    let orange = [1.0, 0.4, 0.2];
    fx(m, j, 0xd, 0, 270.0, ahead, y, 0.0, 0.0, 1.0, 1.0, 0.0);
    fx(m, j, 0xd, 0, 270.0, ahead, y - 100.0, z, 0.0, 1.0, 0.4, 0.2);
    fx(m, j, 0xf, 0, 80.0, ahead, y, z, 0.0, 1.0, 1.0, 1.0);
    for _ in 0..4 {
        // Le joueur 1 n'émet que des étincelles `0x13`.
        let kind = if m.rand_mod(2) == 0 || j == 1 {
            0x13
        } else {
            0x14
        };
        let angle = m.rand_mod(360) as f32;
        let [r, g, b] = orange;
        fx(m, j, kind, 0, angle, ahead, y + 10.0, 0.0, 0.0, r, g, b);
        let angle = m.rand_mod(360) as f32;
        // À droite pour les deux joueurs.
        fx(m, j, 0x1d, 0, angle, x + 80.0, y, 0.0, 0.0, r, g, b);
    }
    for _ in 0..0x1e {
        let speed = m.rand_mod(50) as f32;
        let ty = m.rand_mod(20) as f32 + y;
        let tx = m.rand_mod(20) as f32 + x;
        m.fx_emit_b(tx, ty, z, VIOLET, speed, 0.0);
    }
}

/// Le disque du super mené de 4 par image : vers la direction tenue (le
/// haut puis le bas, les deux s'annulant), ou, pour l'ordinateur, à
/// l'opposé de son adversaire par rapport au milieu du terrain.
fn steer_super(m: &mut Match, j: usize) {
    if cpu_move(m, j).is_some() {
        let middle = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
        m.ai_target[1] = middle;
        m.disc.y += if m.players[0].y < middle { 4.0 } else { -4.0 };
        return;
    }
    let input = &m.input[j];
    let (up, down) = (input.up, input.down);
    if up {
        m.disc.y -= 4.0;
    }
    if down {
        m.disc.y += 4.0;
    }
}

/// La tempête du super : un tourbillon une image sur quatre au milieu de
/// l'écran, et des traînées qui partent du bord de l'écran derrière elle.
fn super_storm(m: &mut Match, j: usize) {
    let (dy, dz) = (m.disc.y, m.disc.z);
    if m.players[j].substate % 4 == 0 {
        let ty = (m.rand_mod(60) as f32 + dy) - 30.0;
        let tx = (m.rand_mod(200) as f32 + 320.0) - 100.0;
        let angle = m.rand_mod(40) as f32;
        m.fx_spawn(0x2f, 0, angle, tx, ty, dz, 0.0, 1.0, 1.0, 0.8);
    }
    let (edge, angle) = if j == 0 { (0.0, 0.0) } else { (640.0, 180.0) };
    for _ in 0..4 {
        let speed = m.rand_mod(100) as f32;
        let red = 1.0 - m.rand_mod(6) as f32 * 0.1;
        let ty = (m.rand_mod(100) as f32 + dy) - 50.0;
        m.fx_emit_b(edge, ty, dz, [red, 0.4, 1.0], speed, angle);
    }
}

/// La durée de la charge, en images.
const POWER_FRAMES: i32 = 1500;

/// État `0x96`, la charge (↓↑C en saut) : la partie se fige 40 images, puis
/// une image sur deux ; elle s'élève dans un éclair à sa 10e image et reste
/// sous tension ([`power`]) 1 500 images. Elle retombe après sa 30e.
fn charge(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    let substate = m.players[j].substate;
    if substate == 1 {
        m.sounds.push(9);
        overlays::banner(m, j);
        m.freeze += 0x28;
        let p = &mut m.players[j];
        p.powered = true;
        p.power_timer = POWER_FRAMES;
    }
    if substate == 9 {
        m.sounds.push(0x9c);
        m.sounds.push(0x8f);
        charge_flash(m, j);
    }
    if 8 < substate && substate < 0x1f {
        charge_sparks(m, j);
    }
    if substate % 2 == 0 {
        m.freeze += 1;
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x1d < p.substate {
        p.facing_scale = 1.0;
        // Le joueur 1 retombe d'un saut avant, le joueur 0 d'un saut sur
        // place.
        p.state = if j == 0 { 9 } else { 0x14 };
        p.substate = 0x14;
    }
}

/// L'aura de la charge (elle porte sa durée), et deux éclairs.
fn charge_flash(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let (x, y, z, timer) = (p.x, p.y, p.z, p.power_timer);
    let tilt = if j == 0 { 0.0 } else { -10.0 };
    fx(
        m,
        j,
        0x2d,
        0,
        tilt,
        x,
        y,
        timer as f32,
        f32::from_bits(timer as u32),
        0.8,
        0.8,
        1.0,
    );
    for k in 0..2 {
        let kind = if m.rand_mod(2) == 0 { 0x15 } else { 0x16 };
        let angle = (k * 40 + 40) as f32;
        fx(m, j, kind, 0, angle, x, y + z, z, 0.0, 1.0, 1.0, 1.0);
    }
}

/// Les éclats de la charge, de sa 9e à sa 31e image.
fn charge_sparks(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    if p.substate % 3 == 0 {
        let green = 1.0 - m.rand_mod(6) as f32 * 0.1;
        let red = 1.0 - m.rand_mod(6) as f32 * 0.1;
        let height = m.rand_mod(4) as f32;
        let ty = (m.rand_mod(300) + 0x5a) as f32;
        let tx = (m.rand_mod(40) as f32 + x) - 20.0;
        let angle = m.rand_mod(4) as f32 - 2.0;
        fx(m, j, 0x2c, 0, angle, tx, ty, height, 0.0, red, green, 1.0);
        let angle = m.rand_mod(180) as f32 - 90.0;
        fx(m, j, 0xc, 0, angle, x, y + z, z, 0.0, 0.6, 1.0, 0.0);
        let ty = (m.rand_mod(200) as f32 + y) - 100.0;
        let tx = (m.rand_mod(200) as f32 + x) - 100.0;
        let angle = m.rand_mod(360) as f32;
        // Le joueur 1 les pâlit.
        let pale = if j == 0 { [0.2, 0.4] } else { [0.6, 0.6] };
        fx(m, j, 0xd, 0, angle, tx, ty, z, 0.0, pale[0], pale[1], 1.0);
    }
    for _ in 0..6 {
        let speed = m.rand_mod(60) as f32 + 10.0;
        let tx = (m.rand_mod(200) as f32 + x) - 100.0;
        m.fx_emit_b(tx, 640.0 - z, z, [1.0, 0.2, 0.6], speed, 270.0);
    }
    if m.rand_mod(10) == 0 {
        let kind = if m.rand_mod(2) == 0 { 0x15 } else { 0x16 };
        fx(m, j, kind, 0, 90.0, x, y + z, z, 0.0, 0.0, 0.0, 1.0);
    }
}

/// La charge perdue : la jauge retombe à zéro et l'aura s'éteint.
fn lose_power(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    if !p.powered {
        return;
    }
    p.power_timer = 0;
    p.powered = false;
    p.anim_phase = 0.0;
    m.fx.clear(0x2d, j);
}

/// Le crochet [`crate::engine::fighter::Moves::after`] de la sorte 4 : sous
/// tension, elle laisse une traînée, des étincelles et des éclairs qui la
/// suivent, et sa jauge reste pleine jusqu'à la fin de la charge.
pub fn power(m: &mut Match, j: usize) {
    if !m.players[j].powered {
        return;
    }
    m.mark_trail_every(j, 0xf, 2);
    m.players[j].power_timer -= 1;
    let (x, y) = (m.players[j].x, m.players[j].y);
    if m.rand_mod(2) == 0 {
        let speed = m.rand_mod(10) as f32;
        let ty = (m.rand_mod(120) as f32 + y) - 60.0;
        let tx = (m.rand_mod(120) as f32 + x) - 60.0;
        m.fx_emit_b(tx, ty, 0.0, [0.6, 0.2, 1.0], speed, 270.0);
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 0x24, 0, angle, x, y, 0.0, 0.0, 0.0, 0.2, 1.0);
    }
    if m.rand_mod(10) == 0 {
        // Le joueur 1 n'a qu'une chance sur deux de son éclair.
        if j == 0 || m.rand_mod(2) == 0 {
            fx(m, j, 0x15, 0, 10.0, x, y, 0.0, 0.0, 1.0, 0.0, 0.4);
        }
        let ty = (m.rand_mod(80) as f32 + y) - 40.0;
        let tx = (m.rand_mod(80) as f32 + x) - 40.0;
        fx(m, j, 9, 0, 270.0, tx, ty, 0.0, 0.0, 0.6, 0.0, 0.3);
    }
    for kind in [0x2d, 0x15, 0x16] {
        for e in m.fx.each_mut(kind, j) {
            e.x = x;
            e.y = y;
        }
    }
    let p = &mut m.players[j];
    p.anim_phase = 99.9;
    if p.power_timer < 0 {
        p.powered = false;
        p.anim_phase = 0.0;
    }
}
