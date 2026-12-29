//! Le cerveau du disque principal : ses transitions (`FUN_0042b8c0`) puis sa
//! physique (`FUN_0043ad80`), appelées par `match_update` tant que le chrono
//! `+0x21a64` est négatif. Les deux sont un `switch` sur l'état du disque.
//!
//! Les états communs (repos, tenu, glisses, courbes, lobs, renvois, poses,
//! buts) et ceux des supers de jet sont ici ; les disques des coups des
//! autres sortes sont dans leurs modules : 2 ([`kind2::disc`]), 3
//! ([`kind3::disc`]), 4 ([`kind4::disc`]), 5 ([`kind5::disc`]), 6
//! ([`kind6::disc`]), 7 ([`kind7::disc`]), 8 ([`kind8::disc`]) et 9
//! ([`kind9::disc`]).

use crate::engine::{Item, Match, TRAIL_SHIFTED};
use crate::engine::{effects, goal_rays, kind2, kind3, kind4, kind5, kind6, kind7, kind8, kind9, math};

/// Une image du disque principal.
pub fn update(m: &mut Match) {
    transitions(m);
    physics(m);
}

// ---------------------------------------------------------------------------
// FUN_0042b8c0 : les transitions et les compteurs.
// ---------------------------------------------------------------------------

fn transitions(m: &mut Match) {
    // Les dix octets de drapeaux du disque, remis à zéro chaque image.
    let d = &mut m.disc;
    d.field_5c = false;
    d.no_shadow = false;
    d.uncatchable = false;
    d.field_5f = false;
    m.camera_stays = false;
    m.field_2c71 = false;
    m.field_2c75 = false;
    match m.disc.state {
        // Au repos, tenu, ou à l'arrêt après un super.
        0 | 6 | 0x6e => {
            if m.disc.state == 0 {
                m.ai_mode = 0;
            }
            if m.disc.state != 0x6e {
                m.field_2c75 = true;
            }
            let d = &mut m.disc;
            d.no_shadow = true;
            d.landing_marker = 0;
            d.settle_timer += 1;
        }
        1 | 2 | 3 | 0x75 | 0x76 | 0x8c | 0x94 | 0x96 | 0x97 | 0x9f => {
            m.disc.landing_marker = 0;
            m.disc.settle_timer += 1;
        }
        // Les buts : 4 à droite, 5 à gauche (le disque attend 10 000 images
        // que la manche le relance) ; 0x18, 0x19 les buts aériens, qui passent
        // au repos après 35 images.
        4 | 5 | 0x18 | 0x19 => goal(m),
        // Les glisses qui accélèrent : une gerbe d'étincelles derrière.
        0xb | 0x95 | 0x9a => {
            for _ in 0..10 {
                let angle = if m.disc.x <= 0.0 {
                    m.rand_mod(10) as f32 - 40.0
                } else {
                    m.rand_mod(40) as f32 + 170.0
                };
                let vz = -((m.rand_mod(5) + 2) as f32);
                let speed = m.rand_mod(20) as f32;
                let (x, y) = (m.disc.x, m.disc.y);
                m.fx_emit_a(x, y, 0.0, [1.0, 0.6, 0.0], speed, vz, angle);
            }
            if m.disc.settle_timer % 3 == 0 {
                skid(m, 0.0 <= m.disc.vx);
            }
            m.disc.settle_timer += 1;
        }
        0x14 | 0x15 | 0x98 | 0x99 | 0x64 | 9 | 10 | 0xd | 0x77 | 0x7b => {
            m.disc.landing_marker = 1;
            m.disc.settle_timer += 1;
        }
        // Posé : rattrapable deux images, puis plus ; au bout de 35, au repos.
        0x16 => {
            m.disc.landing_marker = 0;
            if 1 < m.disc.settle_timer {
                m.field_2c75 = true;
            }
            m.disc.settle_timer += 1;
            if 0x22 < m.disc.settle_timer {
                settle(m);
            }
        }
        0x17 => {
            m.field_2c75 = true;
            m.disc.landing_marker = 0;
            m.disc.settle_timer += 1;
            if 9999 < m.disc.settle_timer {
                back_to_judge(m);
            }
        }
        // Rattrapé en l'air.
        0x32 => {
            m.field_2c75 = true;
            m.disc.landing_marker = 1;
            m.disc.settle_timer = 0;
        }
        0x5a => {
            m.disc.settle_timer += 1;
            m.disc.landing_marker = 1;
            for _ in 0..2 {
                let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
                let sy = (y + 20.0) - m.rand_mod(40) as f32;
                let sx = (x + 20.0) - m.rand_mod(40) as f32;
                m.fx_emit_a(sx, sy, z, [0.4, 0.5, 1.0], 0.0, 0.0, 0.0);
            }
        }
        // Le super de jet (↓↑C) : le disque, frappé, est intouchable.
        0x65 => {
            m.field_2c71 = true;
            m.disc.field_5c = true;
            let angle = m.rand_mod(360) as f32;
            let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
            m.fx_spawn(0x1c, 0, angle, x, y, z, 0.0, 1.0, 0.2, 0.1);
            for _ in 0..10 {
                let angle = m.rand_mod(360) as f32;
                let vz = -((m.rand_mod(5) + 5) as f32);
                let speed = m.rand_mod(1000) as f32 * 0.01;
                let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
                m.fx_emit_a(x, y, z, [1.0, 0.6, 0.2], speed, vz, angle);
            }
            m.disc.landing_marker = 0;
            m.disc.settle_timer += 1;
        }
        0x66 | 0x68 => {
            let angle = m.rand_mod(360) as f32;
            let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
            m.fx_spawn(0x1c, 0, angle, x, y, z, 0.0, 1.0, 0.2, 0.1);
            m.disc.landing_marker = 1;
            m.disc.settle_timer += 1;
        }
        // Le super spécial de jet (←→C) retombé : après une minute, trois
        // disques repartent du filet.
        0x67 | 0x69 => triple_return(m),
        0x6a | 0x6b => kind2::disc::piloted(m),
        0x6c => kind2::disc::super_smoke(m),
        0x6f..=0x74 => kind2::disc::remote(m),
        0x78 => kind3::disc::strike_tick(m),
        0x79 => kind3::disc::falling(m),
        0x7a => kind3::disc::crater(m),
        0x7c => kind3::disc::shock(m),
        0x7d => kind4::disc::steep_tick(m),
        0x7e => kind4::disc::strike_tick(m),
        0x7f => kind4::disc::super_hover(m),
        0x80 => kind4::disc::super_tick(m),
        0x81 => kind5::disc::spiral_tick(m),
        0x82 => kind5::disc::square_tick(m),
        0x83 => kind5::disc::spike_tick(m),
        0x84 => kind5::disc::hammer_tick(m),
        0x85 => kind5::disc::super_tick(m),
        0x86 => kind5::disc::returned_tick(m),
        0x87 => kind6::disc::meteor_tick(m),
        0x88 => kind6::disc::drill_tick(m),
        0x89 => kind7::disc::zigzag_tick(m),
        0x8a => kind7::disc::air_shot_tick(m),
        0x8b => kind8::disc::slow_tick(m),
        0x8d => kind8::disc::hop_tick(m),
        0x8e => kind9::disc::returning_tick(m),
        0x8f => kind9::disc::loop_tick(m),
        0x90 => kind9::disc::coil_tick(m),
        0x91 => kind9::disc::kicked_tick(m),
        0x92 => kind9::disc::wall_tick(m),
        0x93 => kind8::disc::tornado_tick(m),
        0x9b => kind9::disc::rebound_tick(m),
        0x9c => kind7::disc::super_tick(m),
        0x9d => kind8::disc::remote_tick(m),
        0x9e => kind7::disc::comet_tick(m),
        _ => {}
    }
}

/// Les deux dérapages d'une glisse, derrière le disque : à gauche s'il file
/// vers la droite.
pub(crate) fn skid(m: &mut Match, rightward: bool) {
    let (x, y) = (m.disc.x, m.disc.y);
    let (dx, tag) = if rightward { (-20.0, 1) } else { (20.0, 0) };
    m.fx_spawn(0, tag, 0.0, x + dx, y - 28.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    m.fx_spawn(0, tag, 1.0, x + dx, y - 18.0, 0.0, 0.0, 0.0, 0.0, 0.0);
}

/// Le retour du disque dans les mains de l'arbitre, prêt pour le service.
fn back_to_judge(m: &mut Match) {
    let (cx, cy) = (m.center_x, m.judge_y);
    let drift = m.rand_mod(4);
    let d = &mut m.disc;
    d.settle_timer = 0;
    d.state = 0;
    d.x = cx;
    d.y = cy;
    d.z = -10.0;
    d.vy = -(drift as f32) - 1.0;
    d.vz = 10.0;
    d.momentum = [0.0, 0.0, 10.0];
}

/// Le passage à l'arrêt (`0x17`) au bout de la pose, la traînée effacée.
fn settle(m: &mut Match) {
    m.disc.settle_timer = 0;
    m.disc.state = 0x17;
    m.reset_disc_trail();
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
}

/// Un but : 25 images d'éclats, et un rayon deux images sur trois, dans le
/// but marqué.
fn goal(m: &mut Match) {
    let state = m.disc.state;
    let right = matches!(state, 4 | 0x18);
    m.field_2c75 = true;
    m.disc.landing_marker = 0;
    if m.disc.settle_timer < 0x19 {
        if m.disc.settle_timer % 3 < 2 {
            goal_rays::emit(m, right);
        }
        let angle = if right {
            m.rand_mod(40) as f32 + 160.0
        } else {
            m.rand_mod(40) as f32 - 20.0
        };
        let speed = m.rand_mod(18) as f32 + 15.0;
        let y = (m.rand_mod(160) - 80) as f32 + m.disc.y;
        let x = if right { 640.0 } else { 0.0 };
        m.fx_emit_b(x, y, -10.0, [0.2, 0.6, 1.0], speed, angle);
    }
    m.disc.settle_timer += 1;
    if matches!(state, 4 | 5) {
        if 9999 < m.disc.settle_timer {
            back_to_judge(m);
        }
    } else if 0x22 < m.disc.settle_timer {
        settle(m);
    }
}

/// Un débris du pool d'objets, au premier emplacement libre ; rien s'il
/// n'y en a plus. `scatter` : la dispersion de sa position autour de `at`
/// en x et en y (0 : pile dessus), `spread` celle de sa vitesse au sol,
/// centrées ; `drop` : la part tirée de la vitesse verticale, `lift` sa
/// base.
pub(crate) fn spawn_item(
    m: &mut Match,
    at: (f32, f32),
    scatter: [i32; 2],
    spread: i32,
    drop: i32,
    lift: f32,
) {
    place_item(m, |m| {
        let x = scattered(m, at.0, scatter[0]);
        let y = scattered(m, at.1, scatter[1]);
        let vx = scattered(m, 0.0, spread);
        let vy = scattered(m, 0.0, spread);
        let vz = -(m.rand_mod(drop) as f32) - lift;
        ([x, y], [vx, vy, vz])
    });
}

/// Un débris au premier emplacement libre, rien s'il n'y en a plus : `launch`
/// tire sa position et sa vitesse, entre sa sorte et son angle.
pub(crate) fn place_item(
    m: &mut Match,
    launch: impl FnOnce(&mut Match) -> ([f32; 2], [f32; 3]),
) {
    let Some(slot) = m.items.iter().position(|i| !i.active) else {
        return;
    };
    m.items[slot].active = true;
    let kind = m.rand_mod(6);
    let ([x, y], [vx, vy, vz]) = launch(m);
    let angle = m.rand_mod(360) as f32;
    let timer = m.rand_mod(4);
    m.items[slot] = Item {
        active: true,
        x,
        y,
        z: -1.0,
        vx,
        vy,
        vz,
        angle,
        kind,
        timer,
        color: [1.0; 3],
    };
}

/// `v` décalé d'un tirage sous `span`, centré ; `v` tel quel si `span` est
/// nul.
fn scattered(m: &mut Match, v: f32, span: i32) -> f32 {
    if span == 0 {
        v
    } else {
        (m.rand_mod(span) as f32 + v) - (span / 2) as f32
    }
}

/// États `0x67`/`0x69` : le super spécial de jet retombé. Une minute plus
/// tard, le disque et deux disques volants repartent du bord du filet (vers
/// la droite pour `0x67`, la gauche pour `0x69`), sur trois couloirs dont le
/// disque prend l'un au hasard, dans une pluie de 22 débris.
fn triple_return(m: &mut Match) {
    m.disc.no_shadow = true;
    m.disc.settle_timer += 1;
    if m.disc.settle_timer <= 0x3b {
        return;
    }
    m.sounds.push(0x38);
    m.shake_b = 0x28;
    m.shake_on = true;
    m.shake_a = 10;
    m.reset_disc_trail();
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
    let rightward = m.disc.state == 0x67;
    let (from, vx) = if rightward {
        (m.net_left, 10.0)
    } else {
        (m.net_right, -10.0)
    };
    let top = m.court_top + 30.0;
    let middle = (m.court_bottom - m.court_top) / 2.0 + m.court_top;
    let bottom = m.court_bottom - 30.0;
    let d = &mut m.disc;
    d.vy = 0.0;
    d.vz = 16.0;
    d.gravity = 1.05;
    d.x = from;
    d.vx = vx;
    let lane = m.rand_mod(3);
    // Le disque prend le couloir tiré, les deux volants les deux autres.
    let (disc_y, lanes) = match lane {
        1 => (top, [middle, bottom]),
        2 => (middle, [top, bottom]),
        _ => (bottom, [middle, top]),
    };
    m.disc.y = disc_y;
    for (f, y) in m.flying[..2].iter_mut().zip(lanes) {
        f.active = true;
        f.state = 0x1fe;
        f.timer = 0;
        f.x = from;
        f.vx = vx;
        f.y = y;
        f.z = 0.0;
        f.vy = 0.0;
        f.vz = 16.0;
    }
    let d = &mut m.disc;
    d.settle_timer = 0;
    d.state = 10;
    d.z = 0.0;
    // Les débris partent tous du bord gauche du filet, comme dans le jeu.
    let x = m.net_left;
    for (count, y) in [(6, top), (6, middle), (10, bottom)] {
        for _ in 0..count {
            spawn_item(m, (x, y), [0, 0], 4, 0xc, 4.0);
        }
    }
    for y in [top, bottom, middle] {
        m.fx_spawn(0xf, 0, 60.0, x, y, 0.0, 0.0, 0.8, 0.4, 0.2);
    }
}

// ---------------------------------------------------------------------------
// FUN_0043ad80 : la physique.
// ---------------------------------------------------------------------------

fn physics(m: &mut Match) {
    if m.field_2c75 {
        m.disc.gravity = 0.0;
        m.disc.vz = 0.0;
    }
    match m.disc.state {
        1 | 0x65 | 0x6a | 0x6b | 0x8b | 0x8c | 0x94 | 0x96 | 0x97 => glide(m),
        0x6c => kind2::disc::super_flight(m),
        0x6f..=0x74 => kind2::disc::remote_flight(m),
        2 | 0x9f => curve(m, true),
        3 => curve(m, false),
        6 | 0x32 => {
            m.disc.gravity = 0.0;
            m.disc.vz = 0.0;
            m.disc.hitbox = [0; 4];
        }
        0 | 4 | 5 | 0x6e | 0xc => m.disc.hitbox = [0; 4],
        9 => {
            fly(m);
            keep_in_court(m);
            place_hitbox(m);
            if 0.0 <= m.disc.z {
                let d = &mut m.disc;
                d.settle_timer = 0;
                d.landing_marker = 0;
                d.z = 0.0;
                d.state = 0x16;
                d.vx = 0.0;
                d.vy = 0.0;
                d.vz = 0.0;
                dust(m);
            }
            m.disc.vz -= m.disc.gravity;
        }
        10 | 0x9b => {
            fly(m);
            keep_in_court(m);
            place_hitbox(m);
            if 0.0 <= m.disc.z {
                m.sounds.push(0xe7);
                let d = &mut m.disc;
                d.landing_marker = 0;
                d.z = 0.0;
                d.state = 0xb;
                d.vx *= 0.5;
                d.vy *= 0.5;
                d.vz = 0.0;
                dust(m);
            }
            m.disc.vz -= m.disc.gravity;
        }
        // La glisse qui accélère (× 1,2 par image) jusqu'au but.
        0xb | 0x95 | 0x9a => {
            step(m);
            place_hitbox(m);
            if goal_line(m).is_some() {
                if m.disc.y - 10.0 <= m.court_top {
                    m.disc.y = m.court_top + 10.0 + 1.0;
                    m.disc.vy = 0.0;
                } else if m.court_bottom <= m.disc.y + 16.0 {
                    m.disc.y = (m.court_bottom - 16.0) - 1.0;
                    m.disc.vy = 0.0;
                }
            }
            m.disc.vx *= 1.2;
            m.disc.vy *= 1.2;
        }
        // Le tir qui monte puis retombe en glisse.
        0xd => {
            fly(m);
            place_hitbox(m);
            keep_in_court(m);
            m.disc.vx *= 1.02;
            m.disc.vy *= 1.02;
            if 0.0 <= m.disc.z {
                m.sounds.push(0xe7);
                let d = &mut m.disc;
                d.landing_marker = 0;
                d.z = 0.0;
                d.state = 0xb;
                d.vx *= 0.11;
                d.vy *= 0.11;
                d.vz = 0.0;
            }
        }
        0xe => bouncing(m),
        // Renvoyé par un coup : il retombe, puis se pose (`0x16`).
        0x14 | 0x15 | 0x5a | 0x8f | 0x98 | 0x99 => knocked(m),
        0x16 | 0x18 | 0x19 => {
            place_hitbox(m);
            if 1 < m.disc.settle_timer {
                m.disc.hitbox = [0; 4];
            }
            if m.disc.settle_timer == 2 {
                m.disc.z = 10.0;
            }
            keep_in_court(m);
        }
        0x17 => {
            m.disc.hitbox = [0; 4];
            keep_in_court(m);
        }
        // La frappe en saut et le super en cloche : il retombe en glisse
        // (`0x95`).
        100 => {
            fly(m);
            place_hitbox(m);
            if goal_line(m).is_some() {
                if m.disc.y - 10.0 <= m.court_top {
                    m.disc.y = m.court_top + 10.0 + 1.0;
                } else if m.court_bottom <= m.disc.y + 16.0 {
                    m.disc.y = (m.court_bottom - 16.0) - 1.0;
                }
            }
            if 0.0 <= m.disc.z {
                m.sounds.push(0xe7);
                let d = &mut m.disc;
                d.landing_marker = 0;
                d.z = 0.0;
                d.state = 0x95;
                d.vx *= 0.5;
                d.vy *= 0.5;
                d.vz = 0.0;
            }
            m.disc.vz -= m.disc.gravity;
        }
        0x66 | 0x68 => special_fall(m),
        0x75 | 0x76 => kind3::disc::skim(m),
        0x77 => kind3::disc::dive(m),
        0x78 => kind3::disc::strike_glide(m),
        0x79 => kind3::disc::fall(m),
        0x7a => kind3::disc::in_crater(m),
        0x7b => kind3::disc::lob(m),
        0x7c => kind3::disc::rebound(m),
        0x7d => kind4::disc::steep(m),
        0x7e => kind4::disc::strike_push(m),
        0x7f => kind4::disc::super_float(m),
        0x80 => kind4::disc::super_rush(m),
        0x81 => kind5::disc::spiral(m),
        0x82 => kind5::disc::square(m),
        0x83 => kind5::disc::spike(m),
        0x84 => kind5::disc::hammer(m),
        0x85 => kind5::disc::super_spiral(m),
        0x86 => kind5::disc::returned(m),
        0x87 => kind6::disc::meteor(m),
        0x88 => kind6::disc::drill(m),
        0x89 => kind7::disc::zigzag(m),
        0x8a => kind7::disc::air_shot(m),
        0x8d => kind8::disc::hop_flight(m),
        0x8e | 0x92 => kind9::disc::rush(m),
        0x90 => kind9::disc::coil(m),
        0x91 => kind9::disc::kicked(m),
        0x93 => kind8::disc::tornado(m),
        0x9c => kind7::disc::super_leap(m),
        0x9d => kind8::disc::remote(m),
        0x9e => kind7::disc::comet(m),
        _ => {}
    }
    // La traînée : chaque entrée prend la précédente, la première l'image
    // courante.
    m.disc_trail.copy_within(0..TRAIL_SHIFTED - 1, 1);
    let d = &m.disc;
    m.disc_trail[0] = crate::engine::TrailPoint {
        state: d.state,
        x: d.x,
        y: d.y,
        z: d.z,
        settle_timer: d.settle_timer,
    };
    if 0x14 < m.score[0] || 0x14 < m.score[1] {
        m.score = [0; 2];
    }
}

pub(crate) fn step(m: &mut Match) {
    let d = &mut m.disc;
    d.x += d.vx;
    d.y += d.vy;
}

pub(crate) fn fly(m: &mut Match) {
    let d = &mut m.disc;
    d.x += d.vx;
    d.y += d.vy;
    d.z -= d.vz;
}

/// La hitbox `±18` autour du disque.
pub(crate) fn place_hitbox(m: &mut Match) {
    let d = &mut m.disc;
    let (x, y) = (d.x as i32, d.y as i32);
    d.hitbox = [x - 0x12, y - 0x12, x + 0x12, y + 0x12];
}

/// Le disque tenu dans le court, sans but : à 1 des lignes de but, à 10 du
/// mur du haut, à 16 de celui du bas (un seul bord par image).
pub(crate) fn keep_in_court(m: &mut Match) {
    let (left, right, top, bottom) = (m.court_left, m.court_right, m.court_top, m.court_bottom);
    let d = &mut m.disc;
    if d.x <= left {
        d.x = left + 1.0;
    } else if d.y - 10.0 <= top {
        d.y = top + 10.0 + 1.0;
    } else if right <= d.x {
        d.x = right - 1.0;
    } else if bottom <= d.y + 16.0 {
        d.y = (bottom - 16.0) - 1.0;
    }
}

/// Les lignes de but : le disque qui les franchit est rangé dans le but
/// (`x = 0` ou 640), sans hitbox, et le but est signalé. Rend `Some` si le
/// disque est encore dans le court (les murs restent à tester).
pub(crate) fn goal_line(m: &mut Match) -> Option<()> {
    let d = &mut m.disc;
    if d.x <= m.court_left {
        d.x = 0.0;
        d.hitbox = [0; 4];
        m.goal_left = 0x14;
        None
    } else if m.court_right <= d.x {
        d.x = 640.0;
        d.hitbox = [0; 4];
        m.goal_right = 0x14;
        None
    } else {
        Some(())
    }
}

/// La poussière d'un disque qui touche le sol.
pub(crate) fn dust(m: &mut Match) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
}

/// Le rebond sur un mur : son, éclat du mur, et 30 étincelles (angle tiré
/// sous 180 plus `base`, projection de base `lift`, vitesse sous `speed`).
pub(crate) fn wall_sparks(m: &mut Match, base: f32, angle_span: i32, lift: i32, speed_span: i32) {
    for _ in 0..30 {
        let angle = m.rand_mod(angle_span) as f32 + base;
        let vz = -((m.rand_mod(5) + lift) as f32);
        let speed = m.rand_mod(speed_span) as f32;
        let (x, y) = (m.disc.x, m.disc.y);
        m.fx_emit_a(x, y, 0.0, [1.0, 0.6, 0.0], speed, vz, angle);
    }
}

/// Les traînées de lancer de la scène (type 5), qui accompagnent les supers
/// de jet, suivent le disque qui rebondit sur un mur : leur angle change de
/// signe.
pub(crate) fn mirror_trails(m: &mut Match) {
    for trail in m.fx.each_mut(5, effects::SCENE) {
        trail.angle = -trail.angle;
    }
}

/// La glisse au ras du sol : elle rebondit sur les murs du haut et du bas
/// et marque aux deux bouts. C'est aussi la course du disque piloté de la
/// sorte 2 (`0x6a`, `0x6b`).
fn glide(m: &mut Match) {
    step(m);
    place_hitbox(m);
    bounce_off_walls(m);
}

/// Les bords du court d'une glisse : les lignes de but marquent, les murs
/// du haut et du bas la renvoient, en étincelles, et retournent les traînées
/// de lancer.
pub(crate) fn bounce_off_walls(m: &mut Match) {
    if goal_line(m).is_none() {
        return;
    }
    if m.disc.y - 10.0 <= m.court_top {
        m.sounds.push(0xe6);
        let d = &mut m.disc;
        d.y = m.court_top + 10.0 + 1.0;
        d.momentum[1] = -d.momentum[1];
        d.vy = -d.vy;
        m.bump_top = 10;
        wall_sparks(m, 0.0, 180, 5, 10);
        wall_dent(m, true);
        mirror_trails(m);
    } else if m.court_bottom <= m.disc.y + 16.0 {
        m.sounds.push(0xe6);
        let d = &mut m.disc;
        d.y = (m.court_bottom - 16.0) - 1.0;
        d.momentum[1] = -d.momentum[1];
        d.vy = -d.vy;
        m.bump_bottom = 10;
        wall_sparks(m, 180.0, 180, 5, 10);
        wall_dent(m, false);
        mirror_trails(m);
    }
}

/// L'éclat (type 4) du mur du haut ou du bas que le disque vient de
/// heurter, à 35 devant lui.
pub(crate) fn wall_dent(m: &mut Match, top: bool) {
    let (x, y) = (m.disc.x, m.disc.y);
    let forward = 0.0 <= m.disc.vx;
    let (angle, dx, dy) = match (top, forward) {
        (true, true) => (0.0, 35.0, 10.0),
        (true, false) => (90.0, -35.0, 10.0),
        (false, true) => (290.0, 35.0, -30.0),
        (false, false) => (180.0, -35.0, -30.0),
    };
    m.fx_spawn(4, 0, angle, x + dx, y + dy, 0.0, 0.0, 0.0, 0.0, 0.0);
}

/// La glisse courbe (`2` : l'angle croît ; `3` : il décroît) : la direction
/// tourne d'un pas par image ; un mur la redresse en glisse droite (`1`),
/// avec au moins 1 de vitesse en x, et perd ses traînées de lancer.
fn curve(m: &mut Match, increasing: bool) {
    let d = &mut m.disc;
    if increasing {
        d.spin_angle += d.spin_rate;
    } else if d.spin_rate < d.spin_angle {
        d.spin_angle -= d.spin_rate;
    } else {
        d.spin_angle += 360.0 - d.spin_rate;
    }
    let rad = math::DEG2RAD * d.spin_angle;
    d.vx = (math::cos(rad) * f64::from(d.spin_speed)) as f32;
    d.vy = (math::sin(rad) * f64::from(d.spin_speed)) as f32;
    d.x += d.vx;
    d.y += d.vy;
    d.momentum[0] = (math::cos(rad) * f64::from(d.field_58)) as f32;
    d.momentum[1] = (math::sin(rad) * f64::from(d.field_58)) as f32;
    place_hitbox(m);
    if goal_line(m).is_none() {
        return;
    }
    let top = m.disc.y - 10.0 <= m.court_top;
    let bottom = !top && m.court_bottom <= m.disc.y + 16.0;
    if !top && !bottom {
        return;
    }
    m.sounds.push(0xe6);
    let d = &mut m.disc;
    if top {
        d.momentum[1] = -d.momentum[1];
        d.vy = -d.vy;
    } else {
        d.vy = -d.vy;
        d.momentum[1] = -d.momentum[1];
    }
    d.state = 1;
    if top {
        m.bump_top = 10;
    } else {
        m.bump_bottom = 10;
    }
    let d = &mut m.disc;
    if 0.0 <= d.vx && d.vx < 1.0 {
        d.vx = 1.0;
    } else if -1.0 < d.vx && d.vx <= 0.0 {
        d.vx = -1.0;
    }
    if top {
        wall_sparks(m, 0.0, 360, 5, 20);
    } else {
        wall_sparks(m, 0.0, 360, 8, 20);
    }
    let (x, y) = (m.disc.x, m.disc.y);
    let forward = 0.0 <= m.disc.vx;
    let (angle, dx, dy) = match (top, forward) {
        (true, true) => (0.0, 35.0, 10.0),
        (true, false) => (90.0, -35.0, if increasing { 10.0 } else { -10.0 }),
        (false, true) => (290.0, 35.0, -30.0),
        (false, false) => (180.0, -35.0, -30.0),
    };
    m.fx_spawn(4, 0, angle, x + dx, y + dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    // Redressée, elle perd ses traînées de lancer.
    m.fx.clear(5, effects::SCENE);
}

/// État `0xe` : le disque roule en rebondissant ; au sol, un petit choc le
/// remet en l'air (`10`).
fn bouncing(m: &mut Match) {
    step(m);
    let d = &mut m.disc;
    d.settle_timer += 1;
    if d.settle_timer == 9 {
        d.settle_timer = 0;
    }
    d.z += d.vx.abs() * 0.5;
    place_hitbox(m);
    keep_in_court(m);
    m.disc.vx *= 1.02;
    m.disc.vy *= 1.02;
    if m.disc.z < 0.0 {
        return;
    }
    m.freeze += 1;
    m.shake_b = 4;
    m.shake_a = 4;
    m.shake_on = true;
    let d = &mut m.disc;
    d.z = -1.0;
    d.state = 10;
    d.vx *= 0.4;
    d.vy *= 0.4;
    dust(m);
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..80 {
        let angle = m.rand_mod(360) as f32;
        let vz = -(m.rand_mod(10) as f32);
        let speed = m.rand_mod(14) as f32;
        m.fx_emit_a(x, y, z, [0.6, 0.4, 0.1], speed, vz, angle);
    }
    for _ in 0..3 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(6) as f32 + 2.0;
        m.fx_emit_b(x, y, z, [0.8, 0.4, 0.1], speed, angle);
    }
}

/// Le disque tenu dans le court, sans but, comme [`keep_in_court`] mais
/// sur chacun des quatre bords la même image.
pub(crate) fn fence(m: &mut Match) {
    let (left, right, top, bottom) = (m.court_left, m.court_right, m.court_top, m.court_bottom);
    let d = &mut m.disc;
    if d.x <= left {
        d.x = left + 1.0;
    }
    if d.y - 10.0 <= top {
        d.y = top + 10.0 + 1.0;
    }
    if right <= d.x {
        d.x = right - 1.0;
    }
    if bottom <= d.y + 16.0 {
        d.y = (bottom - 16.0) - 1.0;
    }
}

/// Renvoyé par un coup (`0x14`, `0x15`…) : il vole, tenu dans le court, avec
/// une gravité de 0,28, et se pose (`0x16`) en touchant le sol.
fn knocked(m: &mut Match) {
    fly(m);
    place_hitbox(m);
    if m.disc.z < -10.0 && m.disc.state == 0x5a {
        m.disc.hitbox = [0; 4];
    }
    fence(m);
    let d = &mut m.disc;
    if 0.0 <= d.z {
        d.landing_marker = 0;
        d.state = 0x16;
        d.z = 0.0;
        d.settle_timer = 0;
        d.vy = 0.0;
        d.vz = 0.0;
        d.momentum = [0.0, 0.0, 7.0];
        dust(m);
    }
    m.disc.vz -= 0.28;
    m.disc.gravity = 0.28;
}

/// États `0x66`/`0x68` : le disque du super spécial retombe ; au sol, il
/// éclate en 20 débris (`0x67`/`0x69`).
fn special_fall(m: &mut Match) {
    step(m);
    let d = &mut m.disc;
    d.z += d.vx.abs() * 0.5;
    keep_in_court(m);
    m.disc.vx *= 1.02;
    m.disc.vy *= 1.02;
    if 0.0 <= m.disc.z {
        m.sounds.push(0x37);
        let d = &mut m.disc;
        d.landing_marker = 0;
        d.z = 0.0;
        d.state = if d.state == 0x66 { 0x67 } else { 0x69 };
        d.vx = 0.0;
        d.vy = 0.0;
        d.vz = 0.0;
        for _ in 0..20 {
            let at = (m.disc.x, m.disc.y);
            spawn_item(m, at, [0, 6], 4, 20, 2.0);
        }
        let (x, y) = (m.disc.x, m.disc.y);
        m.fx_spawn(0xf, 0, 80.0, x, y, 0.0, 0.0, 0.8, 0.4, 0.6);
        for _ in 0..300 {
            let angle = m.rand_mod(360) as f32;
            let vz = -((m.rand_mod(15) + 2) as f32);
            let speed = m.rand_mod(20) as f32;
            m.fx_emit_a(x, y, 0.0, [1.0, 1.0, 0.4], speed, vz, angle);
        }
        m.shake_b = 0x14;
        m.shake_on = true;
        m.shake_a = 0x14;
    }
    m.disc.hitbox = [0; 4];
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.court_top = 140.0;
        m.court_bottom = 420.0;
        m.net_left = 300.0;
        m.net_right = 340.0;
        m.center_x = 320.0;
        m.judge_y = 280.0;
        m
    }

    #[test]
    fn la_glisse_rebondit_sur_le_mur_du_bas_et_marque() {
        let mut m = arena();
        let d = &mut m.disc;
        d.state = 1;
        d.x = 300.0;
        d.y = 400.0;
        d.vx = 20.0;
        d.vy = 5.0;
        d.momentum = [4.0, 1.0, 10.0];
        update(&mut m);
        assert_eq!(
            (m.disc.y, m.disc.vy, m.disc.momentum[1]),
            (403.0, -5.0, -1.0)
        );
        assert_eq!(m.bump_bottom, 10);
        for _ in 0..30 {
            update(&mut m);
        }
        assert_eq!((m.disc.x, m.goal_right), (640.0, 0x14), "dans le but droit");
        assert_eq!(m.disc.hitbox, [0; 4]);
    }

    #[test]
    fn les_trainees_de_lancer_suivent_le_rebond_et_la_courbe_les_coupe() {
        let trail = effects::Effect {
            angle: 30.0,
            ..effects::Effect::default()
        };
        let mut m = arena();
        m.fx.place(effects::THROW_TRAILS, 4, trail);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.vx, d.vy) = (1, 300.0, 400.0, 20.0, 5.0);
        update(&mut m);
        let slot = m.fx.slots(effects::THROW_TRAILS)[4].unwrap();
        assert_eq!(slot.angle, -30.0);

        let mut m = arena();
        m.fx.place(effects::THROW_TRAILS, 4, trail);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.spin_angle, d.spin_speed) = (2, 300.0, 400.0, 90.0, 10.0);
        update(&mut m);
        assert_eq!(m.disc.state, 1, "redressé par le mur");
        assert!(!m.fx.used(effects::THROW_TRAILS, 4));
    }

    #[test]
    fn le_lob_retombe_et_se_pose_rattrapable_deux_images() {
        let mut m = arena();
        let d = &mut m.disc;
        d.state = 9;
        d.x = 200.0;
        d.y = 280.0;
        d.z = -20.0;
        d.vz = 9.0;
        d.gravity = 0.36363637;
        d.vx = 3.0;
        for _ in 0..80 {
            update(&mut m);
            if m.disc.state == 0x16 {
                break;
            }
        }
        assert_eq!((m.disc.state, m.disc.z), (0x16, 0.0));
        update(&mut m);
        assert_ne!(m.disc.hitbox, [0; 4], "encore rattrapable");
        update(&mut m);
        update(&mut m);
        assert_eq!(m.disc.hitbox, [0; 4], "plus rattrapable");
        assert_eq!(m.disc.z, 10.0, "le temps du but aérien");
        for _ in 0..40 {
            update(&mut m);
        }
        assert_eq!(m.disc.state, 0x17, "puis à l'arrêt");
    }

    #[test]
    fn tenu_il_ne_tombe_pas() {
        let mut m = arena();
        m.disc.state = 6;
        m.disc.gravity = 0.5;
        m.disc.vz = 3.0;
        update(&mut m);
        assert_eq!((m.disc.gravity, m.disc.vz), (0.0, 0.0));
        assert!(m.field_2c75);
    }

    #[test]
    fn la_traine_suit_le_disque() {
        let mut m = arena();
        m.disc.state = 1;
        m.disc.x = 100.0;
        m.disc.y = 280.0;
        m.disc.vx = 5.0;
        update(&mut m);
        update(&mut m);
        assert_eq!((m.disc_trail[0].x, m.disc_trail[1].x), (110.0, 105.0));
    }

    #[test]
    fn les_rayons_d_un_but_tiennent_onze_images() {
        let mut m = arena();
        m.disc.state = 4;
        update(&mut m);
        assert!(m.goal_rays[0].is_some());
        for _ in 0..11 {
            m.age_effects();
        }
        assert!(m.goal_rays[0].is_none(), "libérée passé 10");
    }
}
