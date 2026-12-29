//! Les états du disque propres à la sorte 5, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! La spirale (`0x81`) s'enroule en dérivant de plus en plus vite. Le
//! créneau (`0x82`) tourne à angle droit à intervalles réguliers. La frappe
//! en saut (`0x83`) et le marteau (`0x84`) rebondissent au sol. Le super
//! (`0x85`) traverse le terrain en spirale serrée ; paré, il repart
//! (`0x86`), puis revient sur celui qui l'a paré.

use crate::engine::Match;
use crate::engine::disc_brain::{bounce_off_walls, fly, goal_line, place_hitbox, spawn_item, step};
use crate::engine::effects::SCENE;
use crate::engine::math::polar;

/// `v` décalé d'un tirage sous `span`, centré.
pub(crate) fn around(m: &mut Match, v: f32, span: i32) -> f32 {
    (m.rand_mod(span) as f32 + v) - (span / 2) as f32
}

/// Une couleur au hasard entre 0,1 et 1.
fn shade(m: &mut Match) -> f32 {
    1.0 - m.rand_mod(10) as f32 * 0.1
}

/// Une secousse de l'écran, de force `strength`, quatre images.
fn shake(m: &mut Match, strength: i32) {
    m.shake_b = strength;
    m.shake_on = true;
    m.shake_a = 4;
}

// ---------------------------------------------------------------------------
// Les transitions.
// ---------------------------------------------------------------------------

/// Le sillage d'une spirale : une particule qui remonte à contre-sens.
fn spiral_spark(m: &mut Match, color: [f32; 3]) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let angle = around(m, m.disc.spin_angle, 20);
    let ty = around(m, y, 40);
    let tx = around(m, x, 40);
    m.fx_emit_a(tx, ty, z, color, -12.0, -6.0, angle);
}

/// L'anneau régulier du disque, toutes les `every` images.
fn ring(m: &mut Match, every: i32) {
    if m.disc.settle_timer % every == 0 {
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        m.fx_spawn(0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    }
}

/// L'étoile `0x1d` qui tourne sur le disque, déjà vieille de huit images.
fn star(m: &mut Match, [r, g, b]: [f32; 3]) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let angle = m.rand_mod(360) as f32;
    m.fx_spawn(0x1d, 0, angle, x, y, z, f32::from_bits(8), r, g, b);
}

/// Le halo `0x1a` du super.
fn halo(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let angle = m.rand_mod(360) as f32;
    m.fx_spawn(0x1a, 0, angle, x, y, z, 0.0, 0.2, 1.0, 0.4);
}

/// État `0x81`, la spirale : son vrombissement, ses étincelles et ses
/// étoiles.
pub fn spiral_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    if m.disc.settle_timer % 8 == 0 {
        m.sounds.push(0xae);
    }
    for _ in 0..2 {
        spiral_spark(m, [0.4, 0.4, 1.0]);
    }
    if m.disc.settle_timer % 2 == 0 {
        star(m, [0.4, 1.0, 0.2]);
    }
    ring(m, 6);
    m.disc.settle_timer += 1;
}

/// État `0x82`, le créneau : le quart de sa période, en images, est dans
/// `field_10`. Il tourne à chaque quart : une fois sur deux il avance, sinon
/// il monte ou descend.
pub fn square_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    m.disc.settle_timer += 1;
    let quarter = m.disc.field_10 as i32;
    let phase = m.disc.settle_timer % (quarter * 4);
    // Le jeu tire ici un nombre dont l'épreuve réussit toujours.
    m.rand_mod(2);
    square_glow(m);
    if phase == quarter - 1 || phase == quarter * 3 - 1 {
        square_forward(m);
    } else if phase == quarter * 2 - 1 || phase == quarter * 4 - 1 {
        square_across(m);
    }
}

/// Les lueurs du créneau, tournées vers où il va.
fn square_glow(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let (vx, vy) = (m.disc.vx, m.disc.vy);
    for (heads, heading) in [
        (0.0 < vx, 0.0),
        (vx < 0.0, 180.0),
        (0.0 < vy, 90.0),
        (vy < 0.0, 270.0),
    ] {
        if !heads {
            continue;
        }
        let angle = around(m, heading, 60);
        m.fx_spawn(0x24, 0, angle, x, y - 10.0, z, 0.0, 0.4, 1.0, 0.8);
        for e in m.fx.each_mut(0x21, SCENE) {
            e.angle = heading;
        }
    }
}

/// Un virage qui le fait avancer, vers le camp qu'il vise.
fn square_forward(m: &mut Match) {
    turn_flash(m);
    let s = if 10.0 <= m.disc.spin_rate { -1.0 } else { 1.0 };
    m.disc.vx = 16.0 * s;
    m.disc.vy = 0.0;
    let heading = if s < 0.0 { 180.0 } else { 0.0 };
    turn_burst(m, heading, 100.0 * s, 0.0, 180.0 - heading);
}

/// Un virage qui le fait monter ou descendre, l'un après l'autre.
fn square_across(m: &mut Match) {
    turn_flash(m);
    m.disc.vx = 0.0;
    match m.disc.spin_rate as i32 % 10 {
        0 => {
            m.disc.spin_rate += 1.0;
            m.disc.vy = -16.0;
            turn_burst(m, 270.0, 0.0, -100.0, 90.0);
        }
        1 => {
            m.disc.spin_rate -= 1.0;
            m.disc.vy = 16.0;
            turn_burst(m, 90.0, 0.0, 100.0, 270.0);
        }
        _ => {}
    }
}

/// Le son, les éclats et la secousse d'un virage du créneau.
fn turn_flash(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.sounds.push(0xac);
    let angle = m.rand_mod(360) as f32;
    m.fx_spawn(0x13, 0, angle, x, y, z, 0.0, 0.8, 1.0, 0.0);
    m.fx_spawn(0x15, 0, 20.0, x, y, z, 0.0, 0.1, 0.2, 1.0);
    shake(m, 4);
}

/// Le souffle d'un virage du créneau, à 100 devant lui, et sa gerbe, à
/// l'opposé.
fn turn_burst(m: &mut Match, heading: f32, dx: f32, dy: f32, back: f32) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x2a, 0, heading, x + dx, y + dy, z, 0.0, 0.8, 1.0, 0.0);
    for _ in 0..100 {
        let angle = m.rand_mod(100) as f32 + back - 50.0;
        let vz = -((m.rand_mod(10) + 4) as f32);
        let speed = m.rand_mod(40) as f32;
        m.fx_emit_a(x, y, 0.0, [1.0, 0.0, 0.0], speed, vz, angle);
    }
}

/// La fumée `0x17` d'un disque frappé, qui vit `life` images, une image sur
/// `every`.
fn smoke(m: &mut Match, every: i32, life: u32) {
    if m.disc.settle_timer % every == 0 {
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        m.fx_spawn(0x17, 0, 2.0, x, y, z, f32::from_bits(life), 0.0, 0.4, 0.8);
    }
}

/// État `0x83`, le disque de la frappe en saut.
pub fn spike_tick(m: &mut Match) {
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
    smoke(m, 5, 0x12);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..2 {
        let vz = -(m.rand_mod(2) as f32);
        let ty = around(m, y, 30);
        let tx = around(m, x, 30);
        m.fx_emit_a(tx, ty, z, [0.8, 1.0, 0.0], 0.0, vz, 0.0);
    }
}

/// État `0x84`, le disque du marteau : ses étincelles s'enfoncent.
pub fn hammer_tick(m: &mut Match) {
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
    smoke(m, 4, 0x14);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..4 {
        let vz = m.rand_mod(10) as f32;
        let blue = shade(m);
        let ty = around(m, y, 30);
        let tx = around(m, x, 30);
        m.fx_emit_a(tx, ty, z, [0.0, 1.0, blue], 0.0, vz, 0.0);
    }
}

/// État `0x85`, le super : ni rattrapé, ni renvoyé en touchant un joueur ;
/// la jauge de son lanceur reste vide tant qu'il vole.
pub fn super_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    m.disc.field_5c = true;
    m.disc.uncatchable = true;
    m.disc.settle_timer += 1;
    let thrower = usize::from(m.disc.spin_speed < 0.0);
    m.players[thrower].anim_phase = 0.0;
    ring(m, 6);
}

/// État `0x86`, le super paré, dont `spin_angle` dit qui l'a paré (négatif,
/// le joueur 0) : à sa première image, il repart vers l'adversaire, en
/// biais, plus raide s'il a déjà été renvoyé, et la jauge de l'adversaire
/// retombe à zéro.
pub fn returned_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    m.disc.field_5c = true;
    m.disc.uncatchable = true;
    m.disc.settle_timer += 1;
    if m.disc.settle_timer == 1 {
        let (opponent, s) = if m.disc.spin_angle < 0.0 {
            (1, 1.0)
        } else {
            (0, -1.0)
        };
        m.players[opponent].anim_phase = 0.0;
        m.disc.vx = (m.rand_mod(6) + 16) as f32 * s;
        let up = m.rand_mod(2) != 0;
        let base = if 100.0 <= m.disc.spin_speed { 16 } else { 6 };
        let vy = (m.rand_mod(4) + base) as f32;
        let d = &mut m.disc;
        d.vy = if up { -vy } else { vy };
        d.z = -10.0;
        d.spin_speed += 60.0;
    }
    ring(m, 3);
}

// ---------------------------------------------------------------------------
// La physique.
// ---------------------------------------------------------------------------

/// Un pas de rotation, et la vitesse qui en découle.
pub(crate) fn wind(m: &mut Match) {
    let d = &mut m.disc;
    d.spin_angle += d.spin_rate;
    (d.vx, d.vy) = polar(d.spin_angle, d.spin_speed);
}

/// Les traînées de lancer prennent le cap de la spirale.
pub(crate) fn turn_trails(m: &mut Match) {
    let angle = m.disc.spin_angle;
    for e in m.fx.each_mut(5, SCENE) {
        e.angle = angle;
    }
}

/// Le mur du haut ou du bas ramène le disque à son bord, sans le renvoyer.
/// Rend vrai s'il le touche ; les lignes de but marquent.
pub(crate) fn held_by_walls(m: &mut Match) -> bool {
    if goal_line(m).is_none() {
        return false;
    }
    let d = &mut m.disc;
    if d.y - 10.0 <= m.court_top {
        d.y = m.court_top + 10.0 + 1.0;
    } else if m.court_bottom <= d.y + 16.0 {
        d.y = (m.court_bottom - 16.0) - 1.0;
    } else {
        return false;
    }
    true
}

/// Une spirale racle le mur : étincelles à l'opposé de son cap, éclats et
/// secousse.
pub(crate) fn scrape(m: &mut Match) {
    let (x, y, z, heading) = (m.disc.x, m.disc.y, m.disc.z, m.disc.spin_angle);
    for _ in 0..3 {
        let angle = -around(m, heading, 60);
        let vz = -((m.rand_mod(5) + 2) as f32);
        let speed = m.rand_mod(24) as f32;
        m.fx_emit_a(x, y, z, [1.0; 3], speed, vz, angle);
    }
    let angle = -around(m, heading, 60);
    let speed = m.rand_mod(30) as f32;
    let ty = around(m, y, 40);
    let tx = around(m, x, 40);
    m.fx_emit_b(tx, ty, z, [0.8, 0.8, 0.0], speed, angle);
    if m.rand_mod(4) == 0 {
        let angle = m.rand_mod(360) as f32;
        m.fx_spawn(4, 0, angle, x, y, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
    shake(m, 2);
}

/// État `0x81`, la spirale : sa dérive (`field_10`) croît de 4 % par image.
pub fn spiral(m: &mut Match) {
    wind(m);
    let d = &mut m.disc;
    d.x += d.vx + d.field_10;
    d.y += d.vy;
    d.field_10 *= 1.04;
    place_hitbox(m);
    turn_trails(m);
    if held_by_walls(m) {
        scrape(m);
    }
}

/// État `0x82`, le créneau.
pub fn square(m: &mut Match) {
    step(m);
    place_hitbox(m);
    held_by_walls(m);
}

/// Les bords d'un disque qui rebondit au sol, chacun éprouvé la même image :
/// les lignes de but marquent, les murs l'arrêtent.
fn bouncing_edges(m: &mut Match) {
    let d = &mut m.disc;
    if d.x <= m.court_left {
        d.x = 0.0;
        d.hitbox = [0; 4];
        m.goal_left = 0x14;
    }
    if m.court_right <= d.x {
        d.x = 640.0;
        d.hitbox = [0; 4];
        m.goal_right = 0x14;
    }
    if d.y - 10.0 <= m.court_top {
        d.y = m.court_top + 10.0 + 1.0;
    }
    if m.court_bottom <= d.y + 16.0 {
        d.y = (m.court_bottom - 16.0) - 1.0;
    }
}

/// Le disque touche le sol : son bruit et la secousse.
fn ground_hit(m: &mut Match, sound: u32) {
    m.sounds.push(sound);
    m.disc.landing_marker = 0;
    m.disc.z = 0.0;
    shake(m, 8);
}

/// Les deux flammes d'un rebond au sol.
fn ground_flames(m: &mut Match, [r, g, b]: [f32; 3]) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..2 {
        let angle = m.rand_mod(180) as f32 - 90.0;
        m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, r, g, b);
    }
}

/// L'anneau large d'un rebond au sol.
fn ground_ring(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0xf, 0, 20.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
}

/// État `0x83`, la frappe en saut : elle rebondit au sol, et y perd à
/// chaque fois un cinquième de l'élan du premier rebond (`field_58`).
pub fn spike(m: &mut Match) {
    fly(m);
    place_hitbox(m);
    bouncing_edges(m);
    if m.disc.settle_timer % 8 == 0 {
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        let blue = shade(m);
        let angle = m.rand_mod(360) as f32 - 180.0;
        m.fx_spawn(0x30, 0, angle, x, y, z, 0.0, 0.0, 1.0, blue);
    }
    if 0.0 <= m.disc.z {
        spike_bounce(m);
    }
    m.disc.vz -= m.disc.gravity;
}

/// Le rebond au sol de la frappe en saut.
fn spike_bounce(m: &mut Match) {
    ground_hit(m, 0xad);
    let d = &mut m.disc;
    d.vz = d.field_58 * 17.0;
    if 0.5 < d.field_58 {
        d.field_58 -= 0.2;
    }
    ground_flames(m, [1.0; 3]);
    ground_ring(m);
    let (x, y, back) = (m.disc.x, m.disc.y, 0.0 <= m.disc.vx);
    m.fx_spawn(0x15, 0, 16.0, x, y, 0.0, 0.0, 0.0, 1.0, 0.6);
    for _ in 0..0x50 {
        let vz = -((m.rand_mod(6) + 2) as f32);
        let speed = m.rand_mod(10) as f32;
        let ty = around(m, y, 60);
        let tx = around(m, x, 60);
        let speed = if back { -speed } else { speed };
        m.fx_emit_a(tx, ty, 0.0, [1.0, 0.6, 0.0], speed, vz, 0.0);
    }
}

/// État `0x84`, le marteau : hors d'atteinte ses dix premières images, il
/// rebondit au sol dans une direction au hasard.
pub fn hammer(m: &mut Match) {
    fly(m);
    if m.disc.settle_timer < 10 {
        m.disc.hitbox = [0; 4];
    } else {
        place_hitbox(m);
    }
    bouncing_edges(m);
    m.disc.vz -= m.disc.gravity;
    if 0.0 <= m.disc.z {
        hammer_bounce(m);
    }
}

/// Le rebond au sol du marteau, dans une pluie de débris : il repart vers
/// l'avant de son lanceur, à un angle tiré entre 30° et 90°, vers le haut
/// s'il descendait et vers le bas s'il montait.
fn hammer_bounce(m: &mut Match) {
    ground_hit(m, 0xaf);
    let falls = 0.0 <= m.disc.vy;
    let spread = m.rand_mod(60) as f32;
    let angle = match (m.disc.spin_rate < 0.0, falls) {
        (true, true) => spread + 210.0,
        (true, false) => 150.0 - spread,
        (false, true) => -(spread + 30.0),
        (false, false) => spread + 30.0,
    };
    let (vx, vy) = polar(angle, 9.0);
    let vz = (m.rand_mod(10) + 25) as f32;
    let d = &mut m.disc;
    (d.vx, d.vy, d.vz) = (vx, vy, vz);
    d.gravity = 3.0;
    d.settle_timer = 5;
    ground_flames(m, [1.0, 0.4, 0.2]);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..2 {
        // Le jeu prend ici la réserve du joueur 1, quel que soit le lanceur.
        let angle = m.rand_mod(360) as f32;
        m.fx_emit_p1(0xe, 0, angle, x, y, z, 0.0, 1.0, 1.0, 1.0);
    }
    ground_ring(m);
    m.fx_spawn(0x15, 0, 16.0, x, y, 0.0, 0.0, 1.0, 0.4, 1.0);
    m.fx_spawn(0x15, 0, 24.0, x, y, 0.0, 0.0, 0.6, 0.0, 0.0);
    for _ in 0..6 {
        spawn_item(m, (x, y), [0, 0], 4, 6, 2.0);
    }
    let back = 0.0 <= m.disc.vx;
    for _ in 0..100 {
        let vz = -((m.rand_mod(6) + 4) as f32);
        let speed = m.rand_mod(30) as f32;
        let green = shade(m);
        let ty = around(m, y, 60);
        let tx = around(m, x, 60);
        let speed = if back { -speed } else { speed };
        m.fx_emit_a(tx, ty, 0.0, [1.0, green, 0.0], speed, vz, 0.0);
    }
    let base = if back { 130.0 } else { -50.0 };
    for _ in 0..10 {
        let angle = m.rand_mod(100) as f32 + base;
        let speed = m.rand_mod(30) as f32;
        let green = shade(m);
        m.fx_emit_b(x, y, 0.0, [1.0, green, 0.0], speed, angle);
    }
}

/// État `0x85`, le super : la spirale avance de 0,4 fois sa vitesse par
/// image, dans son sillage d'étoiles et de souffles.
pub fn super_spiral(m: &mut Match) {
    wind(m);
    let d = &mut m.disc;
    d.x += d.spin_speed * 0.4 + d.vx;
    d.y += d.vy;
    place_hitbox(m);
    turn_trails(m);
    halo(m);
    if m.disc.settle_timer % 2 == 0 {
        star(m, [1.0; 3]);
    }
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let leftward = m.disc.spin_speed < 0.0;
    for _ in 0..3 {
        spiral_spark(m, [1.0, 1.0, 0.0]);
        let speed = m.rand_mod(40) as f32;
        let green = shade(m);
        let wake = if leftward { 0.0 } else { 180.0 };
        m.fx_emit_b(x, y, z, [0.0, green, 1.0], speed, wake);
    }
    if m.disc.settle_timer % 3 == 0 {
        let heading = if leftward { 180.0 } else { 0.0 };
        let old = f32::from_bits(3);
        m.fx_spawn(0x2a, 0, heading, x, y, z, old, 0.2, 1.0, 0.4);
    }
    if held_by_walls(m) {
        scrape(m);
    }
}

/// État `0x86`, le super paré : il est rappelé de 0,7 par image vers celui
/// qui l'a paré, et rebondit sur les murs comme une glisse.
pub fn returned(m: &mut Match) {
    step(m);
    place_hitbox(m);
    let (pull, wake) = if m.disc.spin_angle < 0.0 {
        (-0.7, 0.0)
    } else {
        (0.7, 180.0)
    };
    m.disc.vx += pull;
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..3 {
        let vz = -((m.rand_mod(5) + 2) as f32);
        let speed = m.rand_mod(24) as f32;
        m.fx_emit_a(x, y, z, [1.0; 3], speed, vz, wake);
        let speed = m.rand_mod(30) as f32;
        let green = shade(m);
        let ty = around(m, y, 40);
        let tx = around(m, x, 40);
        m.fx_emit_b(tx, ty, z, [0.0, green, 1.0], speed, wake);
    }
    halo(m);
    bounce_off_walls(m);
}
