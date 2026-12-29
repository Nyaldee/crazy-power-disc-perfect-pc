//! Les états du disque propres à la sorte 8, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! Le tir lent (`0x8b`) glisse, puis éclate et devient une glisse ordinaire
//! (`0x8c`) à une distance du filet qui dépend de ce qu'il a retenu. Le
//! rebond (`0x8d`) vole en cloche, et repart en courbe (`0x9f`) en touchant
//! le sol. La tornade (`0x93`) avance lentement et repousse les joueurs, qui
//! la repoussent. Le disque téléguidé (`0x9d`) tourne en spirale à mi-hauteur
//! jusqu'à ce que son temps s'épuise.

use crate::engine::Match;
use crate::engine::disc_brain::{fly, goal_line, place_hitbox, step, wall_dent, wall_sparks};
use crate::engine::effects::{SCENE, Shard};
use crate::engine::kind5::disc::{around, spiral};
use crate::engine::math::{self, polar};

/// L'émetteur des éclats du disque lui-même, dont le lanceur n'est plus connu :
/// le jeu prend la réserve du joueur 0.
const P0_SHARDS: usize = 0;

/// Le cap du disque.
pub(crate) fn heading(m: &Match) -> f32 {
    let d = &m.disc;
    math::angle_to(d.x, d.y, d.x + d.vx, d.y + d.vy)
}

/// La place du disque.
pub(crate) fn place(m: &Match) -> [f32; 3] {
    [m.disc.x, m.disc.y, m.disc.z]
}

/// Un éclat (`FUN_00478190`) de l'émetteur `emitter`, parti de `at` : sa
/// couleur et sa rotation (`spin` et jusqu'à 19 de plus) sont tirées, puis
/// `launch` donne sa vitesse, et `angle` son angle.
pub(super) fn chip(
    m: &mut Match,
    emitter: usize,
    at: [f32; 3],
    spin: f32,
    launch: impl FnOnce(&mut Match) -> [f32; 3],
    angle: impl FnOnce(&mut Match) -> f32,
) {
    let [b, g, r] = [(); 3].map(|()| m.rand_mod(10) as f32 * 0.1);
    let spin = m.rand_mod(0x14) as f32 + spin;
    let [vx, vy, vz] = launch(m);
    let angle = angle(m);
    let [x, y, z] = at;
    let color = [r, g, b];
    m.fx.emit_shard(emitter, Shard { timer: 0, angle, x, y, z, vx, vy, vz, spin, color });
}

/// Un angle tiré sur tout le tour.
pub(crate) fn any_angle(m: &mut Match) -> f32 {
    m.rand_mod(360) as f32
}

/// Dix éclats en étoile à cinq branches, longues (`rays[0]`) et courtes
/// (`rays[1]`) : chacune sa vitesse au sol et son élan vertical.
pub(super) fn chip_star(m: &mut Match, emitter: usize, rays: [[f32; 2]; 2]) {
    let at = place(m);
    for i in 0..5 {
        for (turn, [speed, vz]) in [0.0, 36.0].into_iter().zip(rays) {
            let (vx, vy) = polar(i as f32 * 72.0 + turn, speed);
            chip(m, emitter, at, 1.0, |_| [vx, vy, vz], any_angle);
        }
    }
}

/// Les trois halos emboîtés du disque téléguidé, de `outer`, `middle` et
/// `outer`, et sa flamme.
pub(super) fn remote_flash(m: &mut Match, outer: [f32; 3], middle: [f32; 3]) {
    let [x, y, z] = place(m);
    for (size, [r, g, b]) in [(20.0, outer), (17.0, middle), (14.0, outer)] {
        m.fx_spawn(0x15, 0, size, x, y, z, 0.0, r, g, b);
    }
    let angle = any_angle(m);
    m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.6, 0.2);
}

// ---------------------------------------------------------------------------
// Les transitions.
// ---------------------------------------------------------------------------

/// État `0x8b`, le tir lent : passé le filet de 250 fois ce qu'il a retenu
/// (`spin_angle`), il éclate et finit en glisse (`0x8c`).
pub fn slow_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    m.disc.no_shadow = true;
    m.disc.settle_timer += 1;
    let d = &m.disc;
    let past = 250.0 * d.spin_angle;
    let bursts = if d.vx <= 0.0 { d.x <= m.net_left - past } else { past + m.net_right <= d.x };
    if !bursts {
        return;
    }
    m.sounds.push(0x213);
    m.disc.state = 0x8c;
    m.disc.settle_timer = m.rand_mod(6);
    let a = heading(m);
    let at = place(m);
    let [x, y, z] = at;
    m.fx_spawn(5, 0, a, x, y, z, 0.0, 1.0, 1.0, 1.0);
    m.fx_spawn(0x15, 0, 20.0, x, y, z, 0.0, 1.0, 1.0, 1.0);
    m.fx_spawn(0x20, 0, a, x, y, z, 0.0, 1.0, 1.0, 1.0);
    m.fx_spawn(0x21, 0, a, x, y, z, 0.0, 1.0, 1.0, 1.0);
    m.fx_spawn(0x2a, 0, a, x, y, z, 0.0, 1.0, 0.0, 0.0);
    for i in 0..10 {
        let (vx, vy) = polar(i as f32 * 36.0, 4.0);
        chip(m, SCENE, at, 1.0, |_| [vx, vy, -7.0], any_angle);
    }
    for _ in 0..2 {
        m.fx_spawn(0x3f, 0, a, x, y, z, 0.0, 0.5, 1.0, 1.0);
    }
}

/// État `0x8d`, le rebond : une pluie d'éclats, jusqu'au sol d'où il repart en
/// courbe.
pub fn hop_tick(m: &mut Match) {
    m.disc.landing_marker = 1;
    let at = place(m);
    let fall = |m: &mut Match| {
        let vz = -(m.rand_mod(4) as f32) - 6.0;
        let vy = m.rand_mod(2) as f32 - 1.0;
        let vx = m.rand_mod(2) as f32 - 1.0;
        [vx, vy, vz]
    };
    chip(m, SCENE, at, 5.0, fall, |_| 0.0);
    let turn = m.disc.spin_angle;
    for trail in m.fx.each_mut(5, SCENE) {
        trail.angle = turn;
    }
    m.disc.settle_timer += 1;
    if 0.0 <= m.disc.z {
        hop(m);
    }
}

/// Le rebond au sol : une courbe (`0x9f`) qui part presque à la verticale,
/// vers le haut ou le bas que tient son lanceur, sinon au hasard, et se
/// referme vers l'adversaire.
fn hop(m: &mut Match) {
    let [x, y, z] = place(m);
    m.fx_spawn(5, 0, 180.0, x, y, z, 0.0, 0.1, 0.8, 0.6);
    m.sounds.push(0xe7);
    let leftward = m.disc.vx < 0.0;
    let input = m.input[usize::from(leftward)];
    let aimed = input.up || input.down;
    let up = if aimed { input.up } else { m.rand_mod(2) == 0 };
    let (angle, rate) = match (leftward, up) {
        (true, true) => (260.0, -4.5),
        (true, false) => (100.0, 4.5),
        // Visée, la courbe haute du joueur 0 se referme un peu moins vite.
        (false, true) => (-80.0, if aimed { 4.5 } else { 5.0 }),
        (false, false) => (80.0, -5.0),
    };
    let d = &mut m.disc;
    d.landing_marker = 0;
    d.z = -10.0;
    d.state = 0x9f;
    d.settle_timer = 6;
    d.spin_angle = angle;
    d.spin_rate = rate;
    d.spin_speed = 11.0;
    (d.vx, d.vy) = polar(angle, d.spin_speed);
    d.vz = 0.0;
    d.field_58 = 5.0;
    d.momentum[2] = 10.0;
    m.fx_spawn(0xf, 0, 0.0, x, y, -10.0, 0.0, 1.0, 0.8, 0.6);
}

/// État `0x93`, la tornade : ses éclats, et la poussée qu'elle échange avec
/// chaque joueur.
pub fn tornado_tick(m: &mut Match) {
    m.disc.settle_timer += 1;
    let at = place(m);
    let [x, y, z] = at;
    if m.disc.settle_timer % 10 == 0 {
        m.fx_spawn(0x15, 0, 26.0, x, y, z, 0.0, 0.0, 0.5, 0.2);
    }
    if m.disc.settle_timer % 7 == 0 {
        let green = m.rand_mod(10) as f32 * 0.1;
        let angle = any_angle(m);
        m.fx_spawn(0x1d, 0, angle, x, y + 50.0, z - 50.0, 0.0, 0.4, green, 1.0);
        let angle = any_angle(m);
        m.fx_spawn(0x1a, 0, angle, x, y, z, 0.0, 0.4, 0.6, 0.2);
    }
    let angle = any_angle(m);
    m.fx_spawn(8, 0, angle, x, y, z, 0.0, 1.0, 1.0, 0.4);
    let back = math::angle_to(x + m.disc.vx, y + m.disc.vy, x, y);
    let speed = m.rand_mod(40) as f32 + 20.0;
    let green = m.rand_mod(10) as f32 * 0.1;
    let ty = around(m, y, 160);
    m.fx_emit_b(x, ty, z, [0.2, green, 1.0], speed, back);
    let scatter = |m: &mut Match| {
        let vz = -4.0 - m.rand_mod(4) as f32;
        let vy = m.rand_mod(10) as f32 - 5.0;
        let vx = m.rand_mod(10) as f32 - 5.0;
        [vx, vy, vz]
    };
    chip(m, SCENE, at, 1.0, scatter, any_angle);
    for j in 0..2 {
        blow_away(m, j);
    }
}

/// La tornade écarte un joueur à moins de 250, d'autant plus qu'il est près,
/// et recule d'autant ; à plus de 40 de hauteur, il y échappe.
fn blow_away(m: &mut Match, j: usize) {
    let (d, p) = (&mut m.disc, &mut m.players[j]);
    if p.z < -40.0 {
        return;
    }
    let distance = math::distance(d.x, d.y, p.x, p.y);
    if 250.0 < distance {
        return;
    }
    let push = 10.0 - distance * 0.04;
    let angle = math::angle_to(d.x, d.y, p.x, p.y);
    let (dx, dy) = polar(angle, push);
    p.x += dx;
    p.y += dy * 1.1;
    let (dx, dy) = polar(angle + 180.0, push);
    d.x += dx;
    d.y += dy;
}

/// État `0x9d`, le disque téléguidé : huit secondes après son lancer, il
/// éclate et retombe (`0x15`).
pub fn remote_tick(m: &mut Match) {
    let a = heading(m);
    let [x, y, z] = place(m);
    for _ in 0..3 {
        let speed = m.rand_mod(2) as f32;
        let ty = around(m, y, 60);
        let tx = around(m, x, 60);
        m.fx_emit_b(tx, ty, z, [0.8, 0.5, 0.5], speed, a + 180.0);
        let angle = m.rand_mod(180) as f32;
        let vz = -(m.rand_mod(10) as f32);
        let ty = around(m, y, 60);
        let tx = around(m, x, 60);
        m.fx_emit_a(tx, ty, z, [1.0, 0.6, 0.6], 0.0, vz, angle);
    }
    let d = &mut m.disc;
    d.landing_marker = 1;
    d.settle_timer += 1;
    if d.settle_timer == 0x1e0 {
        d.state = 0x15;
        d.settle_timer = 0;
        (d.vx, d.vy, d.vz) = (0.0, 0.0, 10.0);
        remote_burst(m);
    }
}

/// La fin du disque téléguidé.
fn remote_burst(m: &mut Match) {
    let [x, y, z] = place(m);
    remote_flash(m, [0.6, 0.6, 1.0], [1.0, 1.0, 0.6]);
    chip_star(m, P0_SHARDS, [[1.0, -14.0], [1.5, -10.0]]);
    for _ in 0..50 {
        let angle = any_angle(m);
        let speed = m.rand_mod(10) as f32;
        let ty = around(m, y, 60);
        let tx = around(m, x, 60);
        m.fx_emit_b(tx, ty, z, [0.5, 0.5, 0.9], speed, angle);
        let angle = m.rand_mod(40) as f32 + 250.0;
        let vz = -(m.rand_mod(30) as f32);
        let ty = around(m, y, 60);
        let tx = around(m, x, 60);
        m.fx_emit_a(tx, ty, z, [1.0, 0.6, 0.6], 4.0, vz, angle);
    }
}

// ---------------------------------------------------------------------------
// La physique.
// ---------------------------------------------------------------------------

/// État `0x8d`, le rebond, avant le sol : tenu dans le court sans marquer ni
/// ricocher, il fait jaillir des étincelles des murs qu'il touche.
pub fn hop_flight(m: &mut Match) {
    fly(m);
    m.disc.vz -= m.disc.gravity;
    place_hitbox(m);
    let d = &mut m.disc;
    if d.x <= m.court_left {
        d.x = m.court_left + 1.0;
    }
    if m.court_right <= d.x {
        d.x = m.court_right - 1.0;
    }
    if d.y - 10.0 <= m.court_top {
        d.y = m.court_top + 10.0 + 1.0;
        m.bump_top = 12;
        wall_spray(m, 5);
        wall_dent(m, true);
    }
    if m.court_bottom <= m.disc.y + 16.0 {
        m.disc.y = (m.court_bottom - 16.0) - 1.0;
        wall_spray(m, 8);
        // Cet éclat suit la hauteur du disque, contrairement à celui du haut.
        let [x, y, z] = place(m);
        let (angle, dx) = if 0.0 <= m.disc.vx { (290.0, 35.0) } else { (180.0, -35.0) };
        m.fx_spawn(4, 0, angle, x + dx, y - 30.0, z, 0.0, 0.0, 0.0, 0.0);
    }
}

/// Les quatre étincelles d'un mur frôlé, dans tous les sens.
fn wall_spray(m: &mut Match, lift: i32) {
    let [x, y, _] = place(m);
    for _ in 0..4 {
        let angle = any_angle(m);
        let vz = -((m.rand_mod(5) + lift) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, 0.0, [1.0, 0.6, 0.0], speed, vz, angle);
    }
}

/// État `0x93`, la tornade : sa dérive en y s'use ; un mur la renvoie à 5.
pub fn tornado(m: &mut Match) {
    step(m);
    m.disc.vy *= 0.95;
    place_hitbox(m);
    if goal_line(m).is_none() {
        return;
    }
    let top = m.disc.y - 10.0 <= m.court_top;
    if !top && m.disc.y + 16.0 < m.court_bottom {
        return;
    }
    m.sounds.push(0xe6);
    let d = &mut m.disc;
    d.momentum[1] = -d.momentum[1];
    if top {
        d.vy = 5.0;
        d.y = m.court_top + 10.0 + 1.0;
        m.bump_top = 10;
        wall_sparks(m, 0.0, 180, 5, 10);
    } else {
        d.vy = -5.0;
        d.y = (m.court_bottom - 16.0) - 1.0;
        m.bump_bottom = 10;
        wall_sparks(m, 180.0, 180, 5, 10);
    }
    wall_dent(m, top);
}

/// État `0x9d`, le disque téléguidé : il flotte autour de 50 de hauteur, en
/// spirale. Tant que son lanceur le dirige (`0x97`), il ne peut pas entrer
/// dans son propre but.
pub fn remote(m: &mut Match) {
    let steered = |j: usize| m.players[j].state == 0x97 && m.players[j].kind == 8;
    let held = [steered(0), steered(1)];
    let d = &mut m.disc;
    if -55.0 < d.z {
        d.z -= 4.0;
    }
    if d.z < -50.0 {
        d.z += 4.0;
    }
    if held[0] && d.x < 50.0 {
        d.x = 50.0;
    }
    if held[1] && 590.0 < d.x {
        d.x = 590.0;
    }
    spiral(m);
}
