//! Les états du disque propres à la sorte 3, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! Le tir rasant (`0x76` droit, `0x75` en biais) éclate contre les murs du
//! haut et du bas, le droit aussi contre le filet ; la relance plongeante
//! (`0x77`) éclate au sol. Le disque retombe alors renvoyé (`0x99`). Celui
//! de la frappe (`0x78`) glisse en freinant, suivi des lueurs de la scène.
//!
//! Le disque du super (`0x79`) retombe du ciel et creuse un cratère
//! (`0x7a`) où il reste une seconde avant de se poser. Celui du lob (`0x7b`)
//! descend en ligne droite et rebondit (`0x7c`). Pendant les quatre
//! premières images du rebond, l'onde couvre tout le camp adverse et
//! renverse qui s'y trouve.

use crate::engine::disc_brain::{
    bounce_off_walls, dust, fence, fly, goal_line, keep_in_court, place_hitbox, spawn_item, step,
    wall_dent, wall_sparks,
};
use crate::engine::fighter::fx;
use crate::engine::jet::specials::impact_burst;
use crate::engine::{Match, collide_box, effects};

// ---------------------------------------------------------------------------
// Les transitions.
// ---------------------------------------------------------------------------

/// État `0x78`, le disque de la frappe.
pub fn strike_tick(m: &mut Match) {
    m.field_2c71 = true;
    m.disc.landing_marker = 0;
    m.disc.settle_timer += 1;
}

/// État `0x79`, le disque du super qui tombe : une fois descendu sous 800 de
/// haut, son point de chute s'éclaire (une lueur à sa première image, puis
/// des étincelles et un repère `0x28` à chaque image).
pub fn falling(m: &mut Match) {
    let (x, y) = (m.disc.x, m.disc.y);
    if -800.0 < m.disc.z {
        if m.disc.landing_marker == 0 {
            m.fx_spawn(0x15, 0, 10.0, x, y, 0.0, 0.0, 1.0, 0.2, 1.0);
        }
        m.disc.landing_marker = 1;
        for _ in 0..4 {
            let speed = m.rand_mod(20) as f32;
            m.fx_emit_b(x, y, 0.0, [1.0, 0.2, 0.1], speed, 270.0);
        }
        m.fx_spawn(0x28, 0, 0.0, x, y, 0.0, 0.0, 1.0, 0.8, 1.0);
    } else {
        m.disc.landing_marker = 0;
    }
    m.disc.settle_timer += 1;
}

/// État `0x7a`, le cratère : il fume une image sur quatre en moyenne, puis
/// le disque se pose (`0x16`) après 60 images.
pub fn crater(m: &mut Match) {
    m.disc.landing_marker = 0;
    m.disc.settle_timer += 1;
    if m.rand_mod(4) == 0 {
        let blue = 0.6 - m.rand_mod(3) as f32 * 0.1;
        let green = 0.8 - m.rand_mod(3) as f32 * 0.1;
        let angle = m.rand_mod(60) as f32 + 30.0;
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        m.fx_spawn(0xf, 0, angle, x, y, z, 0.0, 1.0, green, blue);
        for _ in 0..2 {
            let angle = m.rand_mod(360) as f32;
            let speed = m.rand_mod(20) as f32;
            m.fx_emit_b(x, y, z, [1.0, 0.4, 0.1], speed, angle);
        }
    }
    if 0x3b < m.disc.settle_timer {
        m.disc.settle_timer = 2;
        m.disc.state = 0x16;
    }
}

/// État `0x7c`, le rebond du lob. Ses quatre premières images, l'onde
/// couvre le camp adverse de son lanceur (`field_58` : 0 pour le joueur 0)
/// et renverse qui elle touche ; le disque est alors intouchable. Ensuite
/// sa hitbox redevient la sienne.
pub fn shock(m: &mut Match) {
    m.disc.landing_marker = 1;
    m.disc.settle_timer += 1;
    if m.rand_mod(4) == 0 {
        let angle = m.rand_mod(360) as f32;
        let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
        m.fx_spawn(10, 0, angle, x, y, z, 0.0, 1.0, 0.6, 0.2);
    }
    if 5 <= m.disc.settle_timer {
        place_hitbox(m);
        return;
    }
    let (left, right) = if m.disc.field_58 == 0.0 {
        (m.net_right, m.court_right)
    } else {
        (m.court_left, m.net_left)
    };
    let (top, bottom) = (m.court_top, m.court_bottom);
    let d = &mut m.disc;
    d.hitbox = [left as i32, top as i32, right as i32, bottom as i32];
    d.field_5c = true;
    d.uncatchable = true;
    d.field_5f = true;
    for v in 0..2 {
        let p = &m.players[v];
        if collide_box(p.body_box, p.z, m.disc.hitbox, 0.0, 20.0) {
            knock_down(m, v);
        }
    }
}

/// L'onde renverse le joueur `v` (`0x3c`), poussé à l'opposé du disque ;
/// la partie se fige 10 images, l'écran tremble, et l'onde s'éteint.
fn knock_down(m: &mut Match, v: usize) {
    let (px, py, pz) = (m.players[v].x, m.players[v].y, m.players[v].z);
    impact_burst(m, v, px, py, pz);
    let disc_x = m.disc.x;
    let p = &mut m.players[v];
    p.vx = 0.0;
    p.vy = 0.0;
    p.speed = 0.0;
    p.state = 0x3c;
    p.substate = 0;
    p.knock_x = if p.x < disc_x { -10.0 } else { 10.0 };
    p.knock_y = 0.0;
    p.knock_z = 25.0;
    p.facing_scale = 1.0;
    m.freeze += 10;
    m.disc.settle_timer = 5;
    m.shake_b = 0x32;
    m.shake_on = true;
    m.shake_a = 0x14;
}

// ---------------------------------------------------------------------------
// La physique.
// ---------------------------------------------------------------------------

/// États `0x75`, `0x76`, le tir rasant : il file au ras du sol en
/// brûlant ; il marque aux lignes de but et éclate contre les murs du haut
/// et du bas, le droit (`0x76`) aussi contre le filet.
pub fn skim(m: &mut Match) {
    step(m);
    place_hitbox(m);
    flare(m);
    embers(m);
    if goal_line(m).is_some() {
        if m.disc.y - 10.0 <= m.court_top {
            m.disc.y = m.court_top + 10.0 + 1.0;
            m.bump_top = 0x1e;
            wall_burst(m, true);
        } else if m.court_bottom <= m.disc.y + 16.0 {
            m.disc.y = (m.court_bottom - 16.0) - 1.0;
            m.bump_bottom = 0x1e;
            wall_burst(m, false);
        }
    }
    if m.disc.state == 0x76 && collide_box(m.disc.hitbox, m.disc.z, m.net_box, 0.0, 20.0) {
        m.bump_net = 0x1e;
        m.disc.vx *= 0.05;
        explode(m, 4.0);
    }
}

/// Le tir rasant contre un mur : il éclate, quasi arrêté, dans les
/// étincelles et l'éclat du mur.
fn wall_burst(m: &mut Match, top: bool) {
    m.disc.vx *= 0.05;
    explode(m, 4.0);
    wall_sparks(m, if top { 0.0 } else { 180.0 }, 180, 5, 10);
    wall_dent(m, top);
}

/// État `0x77`, le disque de la relance plongeante : il descend en brûlant
/// et accélère de 2 % par image ; au sol, il éclate sur place.
pub fn dive(m: &mut Match) {
    fly(m);
    place_hitbox(m);
    keep_in_court(m);
    m.disc.vx *= 1.02;
    m.disc.vy *= 1.02;
    flare(m);
    embers(m);
    if 0.0 <= m.disc.z {
        let d = &mut m.disc;
        d.landing_marker = 0;
        d.z = 0.0;
        d.vx = 0.0;
        explode(m, 5.0);
    }
}

/// La lueur (type 10) du disque qui brûle.
fn flare(m: &mut Match) {
    let angle = m.rand_mod(360) as f32;
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(10, 0, angle, x, y, z, 0.0, 1.0, 0.6, 0.2);
}

/// Les dix braises rouges du disque qui brûle.
fn embers(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..10 {
        let angle = m.rand_mod(360) as f32;
        let vz = -(m.rand_mod(15) as f32);
        let speed = m.rand_mod(4) as f32;
        m.fx_emit_a(x, y, z, [0.5, 0.0, 0.0], speed, vz, angle);
    }
}

/// L'éclatement du disque : il retombe renvoyé (`0x99`) avec un élan
/// vertical `vz`, dans une secousse, six images de plus au chrono, des
/// éclats et dix débris. Les éclats `0xe` sont ceux du joueur 0.
fn explode(m: &mut Match, vz: f32) {
    m.sounds.push(0x71);
    m.sounds.push(0xe6);
    let d = &mut m.disc;
    d.state = 0x99;
    d.vy = 0.0;
    d.vz = vz;
    m.shake_b = 0x1e;
    m.shake_on = true;
    m.shake_a = 10;
    m.timer += 6;
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        fx(m, 0, 0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
    m.fx_spawn(0xf, 0, 30.0, x, y, 0.0, 0.0, 1.0, 0.8, 0.4);
    m.fx_spawn(0x15, 0, 100.0, x, y, z, 0.0, 1.0, 1.0, 1.0);
    for _ in 0..10 {
        spawn_item(m, (x, y), [0, 6], 4, 10, 2.0);
    }
}

/// État `0x78`, le disque de la frappe : une glisse qui perd 4 % par image
/// tant qu'elle va à plus de 1,5 en x, suivie des lueurs `0x25` de la scène
/// et semant derrière elle étincelles et fumée.
pub fn strike_glide(m: &mut Match) {
    step(m);
    place_hitbox(m);
    if 1.5 <= m.disc.vx.abs() {
        m.disc.vx *= 0.96;
    }
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let back = m.disc.vx < 0.0;
    for glow in m.fx.each_mut(0x25, effects::SCENE) {
        (glow.x, glow.y, glow.z) = (x, y, z);
        glow.angle = if back { 180.0 } else { 0.0 };
    }
    if m.rand_mod(2) == 0 {
        m.fx_spawn(0x17, 0, 6.0, x, y, z, f32::from_bits(6), 1.0, 0.0, 0.0);
    }
    // Les étincelles et la fumée partent vers l'arrière.
    let (spark_base, smoke_angle) = if back { (-30.0, 0.0) } else { (150.0, 180.0) };
    for _ in 0..2 {
        let angle = m.rand_mod(60) as f32 + spark_base;
        let vz = -((m.rand_mod(6) + 2) as f32);
        let speed = m.rand_mod(40) as f32 - 10.0;
        let sy = (m.rand_mod(20) as f32 + y) - 10.0;
        let sx = (m.rand_mod(20) as f32 + x) - 10.0;
        m.fx_emit_a(sx, sy, 0.0, [1.0, 0.6, 0.0], speed, vz, angle);
    }
    let speed = m.rand_mod(18) as f32 + 15.0;
    let sy = (m.rand_mod(40) as f32 + y) - 20.0;
    let sx = (m.rand_mod(20) as f32 + x) - 10.0;
    m.fx_emit_b(sx, sy, -10.0, [0.8, 0.1, 0.6], speed, smoke_angle);
    bounce_off_walls(m);
}

/// État `0x79`, le disque du super : il monte ou tombe sous sa pesanteur ;
/// au sol, il creuse le cratère (`0x7a`).
pub fn fall(m: &mut Match) {
    m.camera_stays = true;
    fly(m);
    place_hitbox(m);
    keep_in_court(m);
    if 0.0 <= m.disc.z {
        m.sounds.push(0x73);
        let d = &mut m.disc;
        d.landing_marker = 0;
        d.z = 0.0;
        d.state = 0x7a;
        d.vx = 0.0;
        d.vy = 0.0;
        d.vz = 0.0;
        d.settle_timer = 0;
        crater_burst(m);
    }
    m.disc.vz -= m.disc.gravity;
}

/// L'impact du super : quarante débris, la poussière, trois éclairs, trois
/// ondes `0x26` (celles du joueur 0) et des gerbes d'étincelles.
fn crater_burst(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..40 {
        spawn_item(m, (x, y), [100, 100], 4, 0x1a, 4.0);
    }
    m.fx_spawn(0xf, 0, 140.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    for _ in 0..3 {
        m.fx_spawn(0x15, 0, 60.0, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
    }
    for _ in 0..3 {
        fx(m, 0, 0x26, 0, 90.0, x, y, z, 0.0, 1.0, 0.3, 0.1);
    }
    for _ in 0..100 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(0x1c) + 2) as f32);
        let speed = m.rand_mod(4) as f32 - 2.0;
        let sy = (m.rand_mod(100) as f32 + y) - 50.0;
        let sx = (m.rand_mod(100) as f32 + x) - 50.0;
        m.fx_emit_a(sx, sy, 0.0, [1.0, 0.6, 0.0], speed, vz, angle);
    }
    spray(m);
}

/// Cinquante étincelles en tous sens, de vitesse tirée sous 40.
fn spray(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(40) as f32;
        m.fx_emit_b(x, y, z, [1.0, 0.4, 0.1], speed, angle);
    }
}

/// État `0x7a`, le disque dans son cratère : rattrapable ses deux premières
/// images seulement.
pub fn in_crater(m: &mut Match) {
    if m.disc.settle_timer < 2 {
        place_hitbox(m);
    } else {
        m.disc.hitbox = [0; 4];
    }
    keep_in_court(m);
}

/// État `0x7b`, le disque du lob : intouchable, il descend en ligne droite
/// en brûlant ; au sol, il rebondit (`0x7c`) dans une secousse.
pub fn lob(m: &mut Match) {
    fly(m);
    keep_in_court(m);
    embers(m);
    if 0.0 <= m.disc.z {
        m.sounds.push(0x72);
        let d = &mut m.disc;
        d.landing_marker = 0;
        d.z = 0.0;
        d.state = 0x7c;
        d.vx = 0.0;
        d.vy = 0.0;
        d.vz = 10.0;
        d.gravity = 0.2;
        d.settle_timer = 0;
        m.shake_b = 0x1e;
        m.shake_on = true;
        m.shake_a = 10;
        rebound_burst(m);
    }
    m.disc.hitbox = [0; 4];
}

/// L'impact du lob : étincelles, éclats, poussières, éclairs pâlissants,
/// l'onde `0x27` et vingt débris.
fn rebound_burst(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..10 {
        let angle = m.rand_mod(360) as f32;
        let vz = -(m.rand_mod(15) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, z, [1.0, 1.0, 0.0], speed, vz, angle);
    }
    spray(m);
    for _ in 0..4 {
        let angle = m.rand_mod(360) as f32;
        m.fx_spawn(0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
    for k in 0..3 {
        let angle = (k * 20 + 160) as f32;
        m.fx_spawn(0xf, 0, angle, x, y, 0.0, 0.0, 1.0, 0.4, 0.2);
    }
    for k in 0..3 {
        let fade = 1.0 - k as f32 * 0.4;
        let angle = (100 - k * 10) as f32;
        m.fx_spawn(0x15, 0, angle, x, y, z, 0.0, 1.0, fade, fade);
    }
    m.fx_spawn(0x27, 0, 80.0, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
    for _ in 0..20 {
        spawn_item(m, (x, y), [100, 100], 8, 0xe, 2.0);
    }
}

/// État `0x7c`, le rebond : au sol, le disque se pose (`0x16`), son
/// compteur parti de 1. Le jeu remet aussi à zéro le compteur de la manche
/// (`+0x2d94`), ce qui relance l'animation de l'arbitre.
pub fn rebound(m: &mut Match) {
    fly(m);
    fence(m);
    if 0.0 <= m.disc.z {
        let d = &mut m.disc;
        d.landing_marker = 0;
        d.hitbox = [0; 4];
        d.z = 0.0;
        d.state = 0x16;
        d.vy = 0.0;
        d.vz = 0.0;
        d.momentum = [0.0, 0.0, 10.0];
        d.settle_timer = 1;
        m.round_timer = 0;
        dust(m);
    }
    m.disc.vz -= m.disc.gravity;
}
