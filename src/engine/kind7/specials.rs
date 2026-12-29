//! Les coups de la sorte 7 dans le cerveau (états `100..0x96`, hors du
//! moteur commun), d'après `FUN_0071b310` (joueur 0), `FUN_00732950`
//! (joueur 1) et `FUN_00749420` (ordinateur). L'ordinateur ne charge aucun
//! coup.
//!
//! - C avec une direction, à l'état prêt (`0x6e..0x75`) : la ruée, qui frappe
//!   le disque et l'envoie rebondir.
//! - C en tenue (100) : le zigzag, qui avance en oscillant (le disque
//!   `0x89`) ; tenir C élargit ses vagues et le ralentit.
//! - C au rattrapage (`0x78`) : le tir en l'air, en biais, qui rebondit d'un
//!   mur à l'autre (`0x8a`) ; tenir C l'accélère et le redresse.
//! - ←→C en tenue (`0x8c`) : le super, des bonds de foudre en dents de scie
//!   (`0x9c`), de plus en plus larges et de plus en plus pressés.
//! - ←→C au rattrapage (`0x96`) : la comète, qui tombe au milieu du camp
//!   adverse (`0x9e`) et y laisse une zone où personne n'entre.
//!
//! Le joueur 1 frappe en miroir, sauf quelques éclats que le jeu lui laisse
//! dans le sens du joueur 0.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::brain::dive_trail_as;
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::strikes::{BLUE, announce, burst, charging, cry, glide_after, ground_streak, release_trail, stand_after, trail};
use crate::engine::fighter::throws::{linger, wake};
use crate::engine::fighter::{Tilt, cpu_move, decide, fx, side, tilt, tilts_up};
use crate::engine::jet::specials::impact_burst;
use crate::engine::math::{self, polar};
use crate::engine::{Match, collide_box};

/// Les états de coup de la sorte 7 dans le cerveau ; `None` pour un état
/// commun.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    match m.players[j].state {
        100 => zigzag_throw(m, j),
        0x6e..=0x75 => return Some(rush(m, j)),
        0x78 => air_shot(m, j),
        0x8c => super_throw(m, j),
        0x96 => comet(m, j),
        _ => return None,
    }
    Some(false)
}

/// L'angle d'un éclat tourné vers l'adversaire.
fn ahead(j: usize) -> f32 {
    if j == 0 { 0.0 } else { 180.0 }
}

/// Le souffle (3) et l'éclat `0x12` d'un lâcher, à la hauteur `z`, le souffle
/// à `(dx, dy)` devant elle.
fn release_puff(m: &mut Match, j: usize, dx: f32, dy: f32, z: f32) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    let tag = if j == 0 { 1 } else { 0 };
    fx(m, j, 3, tag, 0.0, x + dx * side(j), y - dy, z, 0.0, 0.0, 0.0, 0.0);
}

fn release_star(m: &mut Match, j: usize, z: f32) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    fx(m, j, 0x12, 0, ahead(j), x, y, z, 0.0, 1.0, 0.7, 0.4);
}

/// Les éclats d'un lâcher au sol : le souffle, l'éclair derrière elle et
/// l'étoile.
fn ground_flash(m: &mut Match, j: usize) {
    release_puff(m, j, 70.0, 20.0, 0.0);
    ground_streak(m, j);
    release_star(m, j, 0.0);
}

/// Les éclats d'un lâcher en l'air : le souffle, qui recule avec la hauteur,
/// l'étoile et l'anneau.
fn air_flash(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    release_puff(m, j, -z, 30.0, z);
    release_star(m, j, z);
    fx(m, j, 0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
}

/// La gerbe d'un lâcher en l'air, à la hauteur du disque, et son éclair vers
/// le bas.
fn air_burst(m: &mut Match, j: usize) {
    let (x, y, dz) = (m.players[j].x, m.players[j].y, m.disc.z);
    burst(m, [x, y, dz], BLUE, 50, 8);
    let s = side(j);
    let angle = if j == 0 { 35.0 } else { 145.0 };
    wake(m, j, angle, (x - 20.0 * s) - dz * s, y - 40.0, dz);
}

/// La traînée de lancer posée 400 à gauche du disque, à la hauteur `z`,
/// tournée comme il file.
fn throw_trail(m: &mut Match, z: f32) {
    let angle = if 0.0 <= m.disc.vx { 0.0 } else { 180.0 };
    let (x, y) = (m.disc.x, m.disc.y);
    m.fx_spawn(5, 0, angle, x - 400.0, y, z, 0.0, 0.0, 0.0, 0.0);
}

/// État 100, le zigzag (C en tenue) : elle compte deux par deux jusqu'à sa
/// dixième image (ses cris partent à la troisième, [`Flaw::LostCry`]) ; tenir C le charge, et il part à la quinzième.
fn zigzag_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    if m.players[j].substate < 10 {
        m.players[j].substate += 1;
    }
    if m.players[j].substate == if m.has(Flaw::LostCry) { 2 } else { 3 } {
        m.sounds.push(500);
        cry(m, [0x1fd, 0x1fc], 2);
    }
    // L'ordinateur ne lit pas C, mais peut l'avoir gardé tenu d'un coup
    // d'avant : il charge alors plus vite.
    let step = if cpu_move(m, j).is_some() { 1.0 } else { 0.6 };
    let p = &mut m.players[j];
    if p.substate < 0xf && p.held[2] {
        p.facing_scale += step;
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xf {
        zigzag_release(m, j);
    }
    linger(m, j, 0x13, 20.0);
    stand_after(m, j, 0x17);
}

/// Le lâcher du zigzag (quinzième image de [`zigzag_throw`]) : le disque
/// avance droit (`0x89`), et sa hauteur à l'écran oscille ; la direction
/// tenue dit de quel côté il part.
fn zigzag_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, charge) = (p.x, p.y, p.facing_scale);
    trail(m, 0x1e, 2);
    // L'ordinateur part au hasard.
    let aim = if cpu_move(m, j).is_some() { Tilt::Straight } else { tilt(m, j) };
    let up = match aim {
        Tilt::Up => true,
        Tilt::Down => false,
        Tilt::Straight => m.rand_mod(2) == 0,
    };
    let d = &mut m.disc;
    d.x = x + 60.0 * s;
    d.y = y;
    d.z = -10.0;
    d.settle_timer = 0;
    d.state = 0x89;
    d.spin_rate = -10.0 - 0.2 * charge;
    d.spin_speed = 1.5 * charge + 11.0;
    d.spin_angle = 6.0 * charge + if up { 240.0 } else { 60.0 };
    d.vx = (15.0 - 0.7 * charge) * s;
    d.vy = polar(d.spin_angle, d.spin_speed).1;
    d.vz = 0.0;
    d.momentum = [10.0 * s, 0.0, 14.0];
    let (dx, dy, dz) = (d.x, d.y, d.z);
    ground_flash(m, j);
    m.fx_spawn(0x21, 0, ahead(j), dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
    throw_trail(m, 0.0);
    wake(m, j, m.flair_angle(j, 0.0), x - 20.0 * m.flair_side(j), y + 10.0, 0.0);
    m.players[j].facing_scale = -0.4;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// Le cap de chaque ruée, puis le plongeon dont elle reprend la traînée :
/// les deux ruées en biais vers le bas à gauche et vers le haut à droite
/// portent chacune celle de l'autre.
fn rush_heading(state: i32) -> (f32, i32) {
    match state {
        0x6e => (180.0, 0x15),
        0x6f => (0.0, 0x16),
        0x70 => (270.0, 0x17),
        0x71 => (90.0, 0x18),
        0x72 => (225.0, 0x19),
        0x73 => (135.0, 0x1a),
        0x74 => (315.0, 0x1b),
        _ => (45.0, 0x1c),
    }
}

/// États `0x6e..0x75`, la ruée (C et une direction à l'état prêt) : pendant
/// quinze images, sa boîte de 50 en tous sens frappe le disque ; puis elle
/// peut être touchée, jusqu'à la reprise `10`, où le cerveau s'arrête.
fn rush(m: &mut Match, j: usize) -> bool {
    decide(m, 99999, j);
    m.mark_trail(j, 0x14);
    let (heading, dive) = rush_heading(m.players[j].state);
    rush_dust(m, j, heading);
    m.players[j].substate += 1;
    let substate = m.players[j].substate;
    if 0x14 <= substate {
        m.players[j].state = 10;
        m.players[j].substate = 0;
        return true;
    }
    if substate < 0x10 {
        let p = &mut m.players[j];
        let (x, y) = (p.x as i32, p.y as i32);
        p.catch_box = [x - 0x32, y - 0x32, x + 0x32, y + 0x32];
    } else {
        get_hit(m, j);
    }
    // Renversé dans l'image, son compte est reparti de zéro.
    let substate = m.players[j].substate;
    if substate < 7 {
        rush_flames(m, j, heading);
    }
    dive_trail_as(m, j, dive, substate, 40.0);
    let p = &m.players[j];
    if !m.disc.uncatchable && collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, 20.0) {
        rush_strike(m, j, heading);
    }
    false
}

/// Le cri, la secousse et les étincelles d'une ruée, avant son compte de
/// l'image.
fn rush_dust(m: &mut Match, j: usize, heading: f32) {
    let p = &m.players[j];
    let (x, y, z, substate) = (p.x, p.y, p.z, p.substate);
    if substate == 1 {
        m.sounds.push(0x1f5);
        cry(m, [0x1ff, 0x1fe], 2);
        m.shake_b = 10;
        m.shake_on = true;
        m.shake_a = 5;
        for _ in 0..0x14 {
            let speed = m.rand_mod(30) as f32 + 5.0;
            let ty = (m.rand_mod(60) as f32 + y) - 30.0;
            let tx = (m.rand_mod(60) as f32 + x) - 30.0;
            m.fx_emit_b(tx, ty, 0.0, [1.0, 0.4, 0.1], speed, heading + 180.0);
        }
    }
    let speed = m.rand_mod(30) as f32 + 5.0;
    let (_, sy) = polar((m.rand_mod(40) as f32 + heading) - 20.0, 80.0);
    let (sx, _) = polar((m.rand_mod(40) as f32 + heading) - 20.0, 80.0);
    m.fx_emit_b(x + sx, y + sy, -20.0, [0.4, 0.2, 0.8], speed, heading + 180.0);
    if substate == 4 {
        for kind in [0x13, 0x2a] {
            fx(m, j, kind, 0, heading, x, y, z, 0.0, 1.0, 0.4, 0.2);
        }
    }
}

/// Les trois flammes de la ruée : deux à 30 de part et d'autre du cap, une à
/// 60 devant.
fn rush_flames(m: &mut Match, j: usize, heading: f32) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    for (angle, toward, reach) in [
        (heading + 20.0, heading + 340.0, 30.0),
        (heading + 340.0, heading + 40.0, 30.0),
        (heading, heading, 60.0),
    ] {
        let (dx, dy) = polar(toward, reach);
        fx(m, j, 0x2b, 0, angle, x + dx, y + dy, z, 0.0, 1.0, 0.6, 0.0);
    }
}

/// La ruée frappe le disque : elle perd la moitié de sa vitesse, et le
/// disque part en cloche (`0x15`) dans sa propre direction, poussé de 4 dans
/// celle de la ruée.
fn rush_strike(m: &mut Match, j: usize, heading: f32) {
    m.sounds.push(8);
    m.disc.hitbox = [0; 4];
    let (x, y) = (m.players[j].x, m.players[j].y);
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    impact_burst(m, m.effects_owner(j), dx, dy, dz);
    strike_flash(m, j, x, y, dz);
    let p = &mut m.players[j];
    p.vx *= 0.5;
    p.vy *= 0.5;
    (p.knock_x, p.knock_y) = polar(heading, 4.0);
    let d = &mut m.disc;
    d.spin_angle = math::angle_to(d.x, d.y, d.x + d.vx, d.y + d.vy);
    d.spin_speed = math::distance(d.x, d.y, d.x + d.momentum[0], d.y + d.momentum[1]) * 0.5;
    let (vx, vy) = polar(d.spin_angle, d.spin_speed);
    d.state = 0x15;
    d.vx = vx + p.knock_x;
    d.vy = vy + p.knock_y;
    d.vz = d.spin_speed * 0.3 + 6.0;
    d.momentum = [0.0, 0.0, 20.0];
    d.z = -21.0;
    m.freeze += 10;
}

/// Les éclats de la frappe d'une ruée, ceux d'un rattrapage.
fn strike_flash(m: &mut Match, j: usize, x: f32, y: f32, dz: f32) {
    let s = m.flair_side(j);
    let front = x + 40.0 * s;
    fx(m, j, 0xb, 0, m.flair_angle(j, 0.0), front, y - 10.0, 0.0, 0.0, 0.2, 0.2, 1.0);
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 8, 0, angle, x + 10.0 * s, y - 25.0, 0.0, 0.0, 0.5, 1.0, 0.3);
    }
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -(m.rand_mod(5) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(front, y - 10.0, dz, BLUE, speed, vz, angle);
    }
    for _ in 0..8 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(6) as f32 + 2.0;
        m.fx_emit_b(front, y - 10.0, dz, [0.0, 0.3, 0.3], speed, angle);
    }
}

/// État `0x78`, le tir en l'air (C au rattrapage) : tenir C le charge, et il
/// part à la onzième image ; puis elle plane.
fn air_shot(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    if m.players[j].substate == 2 {
        m.sounds.push(2);
        cry(m, [0x201, 0x200], 2);
    }
    if m.players[j].substate < 0xb && charging(m, j) {
        m.players[j].facing_scale += 1.0;
    }
    if m.players[j].substate == 0xb {
        air_shot_release(m, j);
    }
    m.players[j].substate += 1;
    glide_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher du tir en l'air (onzième image de [`air_shot`]) : le disque part
/// en biais (`0x8a`), à `30 + 3,5 × charge` degrés, vers le haut ou le bas.
fn air_shot_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z, charge) = (p.x, p.y, p.z, p.facing_scale);
    air_flash(m, j);
    // Ces éclats partent d'où le disque est tenu.
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x21, 0, 0.0, dx, dy, dz, 0.0, 1.0, 0.8, 0.6);
    throw_trail(m, dz);
    ground_streak(m, j);
    release_trail(m);
    let aimed = cpu_move(m, j).is_some() || tilt(m, j) == Tilt::Up;
    let up = tilts_up(m, j);
    let way = if up { -1.0 } else { 1.0 };
    // Visé vers le haut, l'angle de la vitesse tronque la charge.
    let slant = if up && aimed { charge.trunc() } else { charge };
    let (vx, vy) = polar(slant * 3.5 + 30.0, charge + 7.0);
    let (mx, my) = polar(charge * 3.5 + 30.0, 8.0);
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 60.0 * s, y, z);
    (d.vx, d.vy, d.vz) = (vx * s, vy * way, 0.0);
    d.momentum = [mx * s, my * way, 8.0];
    d.state = 0x8a;
    air_burst(m, j);
}

/// État `0x8c`, le super (←→C en tenue) : la partie se fige 40 images ; à sa
/// onzième image, la foudre part (`0x9c`).
fn super_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    if m.players[j].substate == 1 {
        announce(m, j, 0x202);
    }
    if m.players[j].substate == 4 {
        m.sounds.push(500);
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        super_release(m, j);
    }
    linger(m, j, 0x13, 20.0);
    stand_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher du super (onzième image de [`super_throw`]).
fn super_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z, charge) = (p.x, p.y, p.z, p.facing_scale);
    release_trail(m);
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 45.0 * s, y, -10.0);
    (d.vx, d.vy, d.vz) = (22.0 / charge * s, 0.0, 0.0);
    d.state = 0x9c;
    d.settle_timer = 0;
    d.field_58 = 0.0;
    d.field_10 = 0.0;
    d.momentum = [10.0 * s, 0.0, 15.0];
    let (dx, dy, dz) = (d.x, d.y, d.z);
    ground_flash(m, j);
    for _ in 0..10 {
        let spread = m.rand_mod(60) as f32;
        let speed = m.rand_mod(10) as f32 + 2.0;
        let tx = (m.rand_mod(60) as f32 + x) - 30.0;
        let angle = if j == 0 { spread + 165.0 } else { 15.0 - spread };
        m.fx_emit_b(tx, y, z, [0.8, 0.4, 0.2], speed, angle);
    }
    m.fx_spawn(0x29, 0, 0.0, dx, dy, dz, 0.0, 0.3, 1.0, 0.1);
    m.fx_spawn(0x1e, 0, 180.0, dx, dy, dz, 0.0, 1.0, 0.2, 0.0);
    m.players[j].facing_scale = 2.0;
    burst(m, [x, y, 0.0], BLUE, 50, 3);
}

/// État `0x96`, la comète (←→C au rattrapage) : la partie se fige 40 images ;
/// le disque part à sa onzième image, et elle remonte, puis plane.
fn comet(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    if m.players[j].substate == 1 {
        announce(m, j, 0x203);
    }
    if m.players[j].substate == 4 {
        m.sounds.push(500);
    }
    if m.players[j].substate == 0xb {
        comet_release(m, j);
    }
    m.players[j].substate += 1;
    glide_after(m, j, 0x17);
    get_hit(m, j);
}

/// Le lâcher de la comète (onzième image de [`comet`]) : le disque monte, et
/// retombera au milieu du camp adverse (`0x9e`).
fn comet_release(m: &mut Match, j: usize) {
    let s = side(j);
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    air_flash(m, j);
    release_trail(m);
    m.players[j].speed = 5.0;
    let d = &mut m.disc;
    (d.x, d.y, d.z) = (x + 80.0 * s, y, z);
    d.vz = 15.0;
    d.gravity = 1.0;
    m.disc_shadow();
    let target = if j == 0 {
        (m.court_right - m.net_right) * 0.5 + m.net_right
    } else {
        m.net_left - (m.net_left - m.court_left) * 0.5
    };
    let middle = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
    let d = &mut m.disc;
    d.vx = (target - d.x) / m.fall_frames;
    d.vy = (middle - d.y) / m.fall_frames;
    d.momentum = [5.0 * s, 0.0, 10.0];
    d.state = 0x9e;
    m.players[j].facing_scale = -0.4;
    air_burst(m, j);
}
