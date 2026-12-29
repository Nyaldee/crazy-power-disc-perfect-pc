//! Les états du disque propres à la sorte 2, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! Le disque du super (`0x6c`) fume et accélère ([`super_smoke`],
//! [`super_flight`]) ; arrêté par la sorte 2, il attend en `0x6e`, l'état
//! commun du disque immobile.
//!
//! Le disque piloté (`0x6a` lancé par le joueur 0, `0x6b` par le joueur 1,
//! [`super::specials`]) file droit tant que son lanceur tient A ou C. Dès
//! qu'il lâche les deux, le disque vire dans la direction tenue et repart en
//! glisse rapide (`0x97`) : vers le haut, vers le bas ou droit, l'angle
//! infléchi de 20° par le sens où il allait ; l'arrière tenu le renvoie vers
//! son lanceur. Sa course est la glisse du disque.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::{fx, side};
use crate::engine::{Match, collide_box, disc_brain, effects, math};

/// États `0x6a`, `0x6b` : le disque piloté.
pub fn piloted(m: &mut Match) {
    let j = if m.disc.state == 0x6a { 0 } else { 1 };
    m.disc.landing_marker = 0;
    m.disc.settle_timer += 1;
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    if m.disc.settle_timer % 4 == 0 {
        m.fx_spawn(0x15, 0, 6.0, x, y, z, 0.0, 1.0, 1.0, 1.0);
    }
    for _ in 0..5 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 3) as f32);
        let speed = m.rand_mod(10) as f32;
        m.fx_emit_a(x, y, 0.0, [0.8, 0.4, 0.2], speed, vz, angle);
    }
    // Les lueurs de la scène suivent le disque.
    for glow in m.fx.each_mut(0x15, effects::SCENE) {
        (glow.x, glow.y, glow.z) = (x, y, z);
    }
    let held = &m.players[j].held;
    if !held[2] && !held[0] {
        turn(m, j);
    }
}

/// Où va le disque quand son lanceur le lâche.
enum Heading {
    Back,
    Up,
    Down,
    Ahead,
}

/// Le virage du disque lâché : un choc, quatre images de plus au chrono, des
/// étincelles, la traînée effacée, puis la glisse rapide dans la direction
/// tenue. L'ordinateur pilote le disque du joueur 1 par sa variante de coup
/// (1 en haut, 2 en bas). Seul le joueur 0 pose le compteur du disque.
fn turn(m: &mut Match, j: usize) {
    let s = side(j);
    m.sounds.push(0x55);
    m.timer += 4;
    if j == 0 {
        m.disc.settle_timer = 10;
    }
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x15, 0, 40.0, x, y, z, 0.0, 0.6, 0.0, 0.0);
    for _ in 0..2 {
        let angle = (m.rand_mod(180) as f32) - 90.0 * s;
        m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
    }
    for _ in 0..6 {
        let angle = m.rand_mod(360) as f32;
        m.fx_spawn(9, 0, angle, x, y, z, 0.0, 0.4, 0.8, 1.0);
    }
    m.reset_disc_trail();
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
    let input = m.input[j];
    let ai = if j == 1 { m.ai_move } else { 0 };
    let heading = if (j == 0 && input.left) || (j == 1 && input.right) {
        Heading::Back
    } else if input.up || ai == 1 {
        Heading::Up
    } else if input.down || ai == 2 {
        Heading::Down
    } else {
        Heading::Ahead
    };
    // L'inflexion : 20° de plus dans le sens où le disque allait.
    let vy = m.disc.vy;
    let bend = |up: f32, still: f32, down: f32| {
        if vy < 0.0 {
            up
        } else if 0.0 < vy {
            down
        } else {
            still
        }
    };
    let angle = match heading {
        Heading::Back => bend(200.0, 180.0, 160.0),
        Heading::Up => bend(-50.0, -30.0, -10.0),
        Heading::Down => bend(10.0, 30.0, 50.0),
        Heading::Ahead => bend(-20.0, 0.0, 20.0),
    };
    let d = &mut m.disc;
    d.state = 0x97;
    d.z = -10.0;
    if let Heading::Back = heading {
        // Comme dans le jeu, l'élan en x du renvoi part à l'opposé de sa
        // vitesse, et plus fort.
        let (vx, vy) = math::polar(angle, 10.0);
        d.vx = vx * s;
        d.vy = vy;
        d.momentum = [
            -math::polar(angle, 16.0).0 * s,
            math::polar(angle, 4.0).1,
            10.0,
        ];
    } else {
        let (vx, vy) = math::polar(angle, 16.0);
        let (mx, my) = math::polar(angle, 4.0);
        d.vx = vx * s;
        d.vy = vy;
        d.momentum = [mx * s, my, 10.0];
    }
    let (dx, dy) = (d.x, d.y);
    let trail = if j == 0 { angle } else { 180.0 - angle };
    m.fx_spawn(5, 0, trail, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (px, py) = (m.players[j].x, m.players[j].y);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 3) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(px, py, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
    }
}

/// État `0x6c`, le disque du super ([`super::super_throw`]) : il fume
/// derrière lui et sème des étincelles.
pub fn super_smoke(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    // La fumée part de 30 derrière, vers l'arrière.
    let (dx, base) = if m.disc.vx <= 0.0 {
        (-30.0, -20.0)
    } else {
        (30.0, 160.0)
    };
    for _ in 0..2 {
        let angle = m.rand_mod(40) as f32 + base;
        let speed = m.rand_mod(40) as f32;
        m.fx_emit_b(x + dx, y, z, [0.6, 0.5, 0.2], speed, angle);
    }
    for _ in 0..5 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 3) as f32);
        let speed = m.rand_mod(10) as f32;
        m.fx_emit_a(x, y, 0.0, [0.8, 0.4, 0.2], speed, vz, angle);
    }
    m.disc.landing_marker = 0;
    m.disc.settle_timer += 1;
}

/// La course du disque du super : il accélère de 5 % par image, longe les
/// murs sans rebondir et, au but, repasse en glisse (`1`) rangé dedans.
pub fn super_flight(m: &mut Match) {
    let (left, right, top, bottom) = (m.court_left, m.court_right, m.court_top, m.court_bottom);
    let d = &mut m.disc;
    d.landing_marker = i32::from(d.z != -10.0);
    d.x += d.vx;
    d.y += d.vy;
    d.vx *= 1.05;
    disc_brain::place_hitbox(m);
    let d = &mut m.disc;
    if d.y - 10.0 <= top {
        d.y = top + 10.0 + 1.0;
    } else if bottom <= d.y + 16.0 {
        d.y = (bottom - 16.0) - 1.0;
    }
    if d.x <= left {
        d.x = 0.0;
        d.state = 1;
        d.hitbox = [0; 4];
        m.goal_left = 0x14;
    }
    let d = &mut m.disc;
    if right <= d.x {
        d.x = 640.0;
        d.state = 1;
        d.hitbox = [0; 4];
        m.goal_right = 0x14;
    }
}

/// Les états du disque téléguidé du ←→C au rattrapage
/// ([`super::remote`]), selon son lanceur : `0x6f..0x71` pour le joueur 0,
/// `0x72..0x74` pour le joueur 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remote {
    /// Il plane au ras du sol, dirigé par les flèches.
    pub hover: i32,
    /// Lobé (B, ou un tir renvoyé par un mur B tenu) : il retombe en vol plané.
    pub lob: i32,
    /// Tiré (A) : il file, ralentit, puis replane.
    pub shot: i32,
}

pub const REMOTE: [Remote; 2] = [
    Remote {
        hover: 0x6f,
        lob: 0x70,
        shot: 0x71,
    },
    Remote {
        hover: 0x72,
        lob: 0x73,
        shot: 0x74,
    },
];

impl Remote {
    /// L'état est-il l'un des trois de ce lanceur ?
    pub fn owns(&self, state: i32) -> bool {
        [self.hover, self.lob, self.shot].contains(&state)
    }
}

/// Le lanceur d'un état du disque téléguidé.
fn remote_owner(state: i32) -> usize {
    if REMOTE[0].owns(state) { 0 } else { 1 }
}

/// États `0x6f..0x74`, les transitions du disque téléguidé : intouchable,
/// il ronronne, s'entoure de lueurs, et frappe l'adversaire qu'il touche.
/// Tiré, il cogne aussi les murs.
pub fn remote(m: &mut Match) {
    let j = remote_owner(m.disc.state);
    let states = REMOTE[j];
    let state = m.disc.state;
    let d = &mut m.disc;
    d.field_5c = true;
    d.uncatchable = true;
    d.field_5f = true;
    if d.settle_timer % 7 == 0 {
        m.sounds.push(0x56);
    }
    let (every, dust) = if state == states.shot {
        (2, true)
    } else {
        (3, state == states.hover)
    };
    if m.disc.settle_timer % every == 0 {
        remote_ring(m, dust);
    }
    if m.rand_mod(2) == 0 {
        // En vol plané, le bleu de la lueur est tiré au hasard.
        let blue = if state == states.hover {
            m.rand_mod(8) as f32 * 0.1
        } else {
            0.8
        };
        let angle = m.rand_mod(360) as f32;
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        m.fx_spawn(0x24, 0, angle, x, y - 10.0, z, 0.0, 0.4, 1.0, blue);
    }
    let victim = 1 - j;
    let p = &m.players[victim];
    if collide_box(p.body_box, p.z, m.disc.hitbox, m.disc.z, 30.0) {
        remote_strike(m, victim);
        let reset = if state != states.hover && m.has(Flaw::RemoteCharge) { 1 } else { victim };
        m.players[reset].facing_scale = 1.0;
    }
    if state == states.shot {
        shot_walls(m, j);
        m.disc.settle_timer += 1;
        if 0x17 < m.disc.settle_timer {
            m.disc.state = states.hover;
        }
    } else {
        m.disc.landing_marker = i32::from(state == states.lob);
        m.disc.settle_timer += 1;
    }
}

/// L'anneau `0x1d` au-dessus du disque, d'un vert tiré au hasard, et sa
/// poussière (`0xf`) s'il glisse au sol.
fn remote_ring(m: &mut Match, dust: bool) {
    let green = m.rand_mod(8) as f32 * 0.1 + 0.2;
    let angle = m.rand_mod(360) as f32;
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x1d, 0, angle, x, y - 50.0, z + 50.0, 0.0, 1.0, green, 0.2);
    if dust {
        m.fx_spawn(0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    }
}

/// Le disque téléguidé frappe l'adversaire `v` : renversé (`0x3c`), la
/// partie figée 8 images et l'écran secoué ; le disque rebondit en arrière,
/// renvoyé (`0x15`). Les effets du coup sont ceux de l'adversaire.
fn remote_strike(m: &mut Match, v: usize) {
    m.sounds.push(0xe);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let (px, py, pz) = (m.players[v].x, m.players[v].y, m.players[v].z);
    for _ in 0..10 {
        let angle = m.rand_mod(360) as f32;
        fx(m, v, 9, 0, angle, x, y, pz, 0.0, 1.0, 0.0, 0.0);
    }
    for _ in 0..40 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, z, [1.0, 1.0, 0.4], speed, vz, angle);
    }
    let (high, low, flash) = if v == 1 {
        (45.0, -45.0, 0.0)
    } else {
        (135.0, -135.0, 180.0)
    };
    m.fx_spawn(10, 0, high, px, py - 40.0, 0.0, 0.0, 1.0, 0.6, 0.2);
    m.fx_spawn(10, 0, low, px, py + 10.0, 0.0, 0.0, 1.0, 0.6, 0.2);
    m.fx_spawn(7, 0, flash, px, py - 30.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        fx(m, v, 0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
    for _ in 0..20 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(20) as f32 + 10.0;
        m.fx_emit_b(px, py, pz, [1.0, 0.6, 0.2], speed, angle);
    }
    let p = &mut m.players[v];
    p.speed = 0.0;
    p.state = 0x3c;
    p.substate = 0;
    p.knock_x = 0.0;
    p.knock_y = 0.0;
    p.knock_z = 20.0;
    m.freeze += 8;
    let d = &mut m.disc;
    d.vx = recoil(d.vx);
    d.vy = recoil(d.vy);
    d.vz = 10.0;
    d.state = 0x15;
    m.shake_b = 0x32;
    m.shake_on = true;
    m.shake_a = 10;
}

/// Le disque repart d'une unité à l'opposé de sa vitesse.
fn recoil(v: f32) -> f32 {
    if 0.0 < v {
        -1.0
    } else if v < 0.0 {
        1.0
    } else {
        0.0
    }
}

/// Le disque tiré contre les murs : quatre images de plus au chrono à
/// chaque choc. Les lignes de but l'arrêtent net ; les murs du haut et du
/// bas aussi, sauf si son lanceur tient B : il rebondit alors en lob, au
/// prix de 5 de jauge (3 seulement pour le joueur 0 au mur du bas).
fn shot_walls(m: &mut Match, j: usize) {
    let (left, right, top, bottom) = (m.court_left, m.court_right, m.court_top, m.court_bottom);
    if m.disc.x <= left {
        stop_against(m, left + 1.0);
    }
    if m.disc.y - 10.0 <= top {
        m.timer += 4;
        m.bump_top = 10;
        let (x, y) = (m.disc.x, m.disc.y);
        m.fx_spawn(4, 0, 90.0, x - 35.0, y + 10.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        m.fx_spawn(4, 0, 0.0, x + 35.0, y + 10.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        wall_flash(m, y);
        wall_rebound(m, j, 5.0, 60.0);
        m.disc.y = top + 10.0 + 1.0;
    }
    if right <= m.disc.x {
        stop_against(m, right - 1.0);
    }
    if bottom <= m.disc.y + 16.0 {
        m.timer += 4;
        m.bump_bottom = 10;
        let (x, y) = (m.disc.x, m.disc.y);
        m.fx_spawn(4, 0, 180.0, x - 35.0, y - 50.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        m.fx_spawn(4, 0, 270.0, x + 35.0, y - 50.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        wall_flash(m, y - 50.0);
        let cost = if j == 0 { 3.0 } else { 5.0 };
        wall_rebound(m, j, cost, 240.0);
        m.disc.y = (bottom - 16.0) - 1.0;
    }
}

/// Le disque tiré arrêté net contre une ligne de but, rangé à `x`.
fn stop_against(m: &mut Match, x: f32) {
    m.timer += 4;
    let d = &mut m.disc;
    d.vx = 0.0;
    d.vy = 0.0;
    d.x = x;
}

/// Les étincelles d'un choc contre un mur, à la hauteur `y`.
fn wall_flash(m: &mut Match, y: f32) {
    let (x, z) = (m.disc.x, m.disc.z);
    for _ in 0..2 {
        let angle = m.rand_mod(180) as f32 - 90.0;
        m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        m.fx_spawn(0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
}

/// B tenu, le disque tiré rebondit en lob, ralenti, au prix de `cost` de
/// jauge, dans une gerbe bleue tournée de `spray` ; sinon il s'arrête.
fn wall_rebound(m: &mut Match, j: usize, cost: f32, spray: f32) {
    if !m.input[j].b {
        m.disc.vx = 0.0;
        m.disc.vy = 0.0;
        return;
    }
    m.players[j].anim_phase -= cost;
    let d = &mut m.disc;
    d.vx *= 0.4;
    d.vy = -d.vy;
    d.vz = 5.0;
    d.state = REMOTE[j].lob;
    let (x, y, z) = (d.x, d.y, d.z);
    for _ in 0..20 {
        let angle = m.rand_mod(60) as f32 + spray;
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_b(x, y, z, [0.4, 0.6, 1.0], speed, angle);
    }
}

/// La course du disque téléguidé : plané et lobé longent les bords du
/// court, le lob retombant en vol plané ; tiré, il perd 15 % de sa vitesse
/// par image et s'arrête sous 2. Sa hitbox est plus large (±25).
pub fn remote_flight(m: &mut Match) {
    let states = REMOTE[remote_owner(m.disc.state)];
    let state = m.disc.state;
    let d = &mut m.disc;
    d.x += d.vx;
    d.y += d.vy;
    if state == states.shot {
        d.vx = brake(d.vx);
        d.vy = brake(d.vy);
        wide_hitbox(m);
        return;
    }
    if state == states.lob {
        d.z -= d.vz;
    }
    wide_hitbox(m);
    disc_brain::fence(m);
    let d = &mut m.disc;
    if state == states.lob {
        if 0.0 <= d.z {
            d.landing_marker = 0;
            d.z = 0.0;
            d.state = states.hover;
            d.vx = 0.0;
            d.vy = 0.0;
            d.vz = 0.0;
            let (x, y, z) = (d.x, d.y, d.z);
            m.fx_spawn(0xf, 0, 40.0, x, y, z, 0.0, 1.0, 1.0, 1.0);
        }
        let d = &mut m.disc;
        d.vz -= d.gravity;
    }
}

/// Le freinage du disque tiré.
fn brake(v: f32) -> f32 {
    if (-2.0..=2.0).contains(&v) {
        0.0
    } else {
        v * 0.85
    }
}

/// La hitbox `±25` du disque téléguidé.
fn wide_hitbox(m: &mut Match) {
    let d = &mut m.disc;
    let (x, y) = (d.x as i32, d.y as i32);
    d.hitbox = [x - 0x19, y - 0x19, x + 0x19, y + 0x19];
}
