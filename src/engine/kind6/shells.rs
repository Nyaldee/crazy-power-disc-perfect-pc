//! Le pilonnage de la sorte 6 (état `0x96`) : sa mire (l'effet `0x3c`,
//! `FUN_00463060`), ses obus (`0x39`, `FUN_00462010`) et leurs explosions
//! (`0x3a`, `FUN_00462bb0`). Ces effets ont leur propre vie, menée avec
//! celle des autres ([`Match::age_effects`]).

use std::ops::Range;

use super::specials::{FIRE, Fan, spray};
use crate::engine::ai::{SECTOR_ANGLES, sector};
use crate::engine::disc_brain::spawn_item;
use crate::engine::effects::{BLASTS, Effect, HALOS, SHELLS, SIGHTS};
use crate::engine::fighter::{cpu_move, fx, side};
use crate::engine::jet::specials::impact_burst;
use crate::engine::math::{self, polar};
use crate::engine::{Match, collide_box};

/// La vitesse de la mire, par image.
const SIGHT_SPEED: f32 = 7.0;

/// Pose la mire du joueur `j` sur son adversaire.
pub fn sight(m: &mut Match, j: usize) {
    let o = &m.players[1 - j];
    let mark = Effect { tag: 0, angle: 51.0, x: o.x, y: o.y, z: 0.0, timer: 0, color: [1.0; 3] };
    m.fx.place(SIGHTS, j, mark);
}

/// Déplace la mire dans la direction tenue. L'ordinateur la ramène vers le
/// joueur 0 toutes les `3 × niveau + 14` images, et ne l'arrête jamais.
pub fn steer_sight(m: &mut Match, j: usize) {
    let Some(mark) = m.fx.slots(SIGHTS)[j] else {
        return;
    };
    let heading = if cpu_move(m, j).is_some() {
        if m.players[j].substate % (m.cpu_level * 3 + 14) == 0 {
            m.ai_angle = math::angle_to(mark.x, mark.y, m.players[0].x, m.players[0].y);
        }
        if let Some(s) = sector(m.ai_angle) {
            m.ai_angle = SECTOR_ANGLES[s];
        }
        Some(m.ai_angle)
    } else {
        held_angle(m, j)
    };
    let Some(heading) = heading else {
        return;
    };
    let (dx, dy) = polar(heading, SIGHT_SPEED);
    if let Some(mark) = m.fx.slot_mut(SIGHTS, j) {
        mark.x += dx;
        mark.y += dy;
    }
}

/// L'angle de la direction tenue : le haut avant le bas, la droite avant la
/// gauche.
fn held_angle(m: &Match, j: usize) -> Option<f32> {
    let input = &m.input[j];
    let across = if input.right {
        1
    } else if input.left {
        -1
    } else {
        0
    };
    let along = if input.up {
        -1
    } else if input.down {
        1
    } else {
        0
    };
    Some(match (across, along) {
        (1, 0) => 0.0,
        (1, 1) => 45.0,
        (0, 1) => 90.0,
        (-1, 1) => 135.0,
        (-1, 0) => 180.0,
        (-1, -1) => 225.0,
        (0, -1) => 270.0,
        (1, -1) => 315.0,
        _ => return None,
    })
}

/// Le pilonnage va-t-il deux fois plus vite ? Un joueur tient A ;
/// l'ordinateur, sa variante 1.
pub fn fires_faster(m: &Match, j: usize) -> bool {
    match cpu_move(m, j) {
        Some(choice) => choice == 1,
        None => m.input[j].a,
    }
}

/// Tire un obus vers la mire, qu'il atteindra en huit images : sa vitesse
/// est dans ce qui sert de teinte aux autres effets.
pub fn fire(m: &mut Match, j: usize) {
    let Some(mark) = m.fx.slots(SIGHTS)[j] else {
        return;
    };
    let p = &m.players[j];
    let (x, y, z) = (p.x + (60.0 - p.z * 0.5) * side(j), p.y, p.z);
    let [vx, vy, vz] = [(mark.x - x) / 8.0, (mark.y - y) / 8.0, -z / 8.0];
    fx(m, j, 0x39, 0, j as f32, x, y, z, 0.0, vx, vy, vz);
}

/// Une image des obus du joueur `j`.
pub fn fly(m: &mut Match, j: usize, slots: Range<usize>) {
    for slot in slots {
        if let Some(shell) = m.fx.slots(SHELLS)[slot] {
            *m.fx.slot_mut(SHELLS, slot) = shell_flies(m, j, shell);
        }
    }
}

/// Une image des explosions d'un joueur.
pub fn strike(m: &mut Match, slots: Range<usize>) {
    for slot in slots {
        if let Some(blast) = m.fx.slots(BLASTS)[slot] {
            *m.fx.slot_mut(BLASTS, slot) = blast_strikes(m, blast);
        }
    }
}

/// Une image d'un obus du joueur `j` : ses étincelles, une flamme une fois
/// sur deux, puis son vol ; au sol, il éclate.
fn shell_flies(m: &mut Match, j: usize, mut shell: Effect) -> Option<Effect> {
    let (x, y, z) = (shell.x, shell.y, shell.z);
    let fan = Fan {
        count: 3,
        angle: (360, 0.0),
        lift: (8, 0.0),
        sinks: false,
        speed: 4,
    };
    spray(m, [x, y, z], FIRE, fan);
    if shell.timer % 2 == 0 && m.fx.has_room(0x1c, j) {
        let angle = m.rand_mod(360) as f32;
        let green = 1.0 - m.rand_mod(10) as f32 * 0.1;
        let blue = 0.5 - m.rand_mod(5) as f32 * 0.1;
        fx(m, j, 0x1c, 0, angle, x, y, z, f32::from_bits(4), 1.0, green, blue);
    }
    shell.timer += 1;
    let [vx, vy, vz] = shell.color;
    shell.x += vx;
    shell.y += vy;
    shell.z += vz;
    if shell.z < 0.0 {
        return Some(shell);
    }
    shell_bursts(m, j, shell.x, shell.y);
    None
}

/// Un obus du joueur `j` éclate au sol en `(x, y)`.
fn shell_bursts(m: &mut Match, j: usize, x: f32, y: f32) {
    m.sounds.push(0xd1);
    for _ in 0..20 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(10) as f32;
        m.fx_emit_b(x, y, 0.0, [0.8, 0.0, 0.6], speed, angle);
    }
    // La partie entière de l'angle, paire, dit que l'explosion peut encore
    // toucher.
    let armed = 10.0 * j as f32;
    fx(m, j, 0x3a, 0, armed, x, y, 0.0, f32::from_bits(4), 1.0, 1.0, 1.0);
    // Le halo prend la place d'un éclair `0x15` ou, à défaut, `0x16`.
    if let Some(slot) = m.fx.free_slot(HALOS, 30 * j..30 * (j + 1)) {
        let halo = Effect { tag: 0, angle: 10.0, x, y, z: 0.0, timer: 0, color: [1.0, 0.0, 0.0] };
        m.fx.place(HALOS, slot, halo);
    }
    fx(m, j, 0x2a, 0, 90.0, x, y, 0.0, 0.0, 1.0, 0.4, 0.0);
    fx(m, j, 0x32, 0, 270.0, x, y, 0.0, f32::from_bits(0x19), 0.8, 0.6, 0.0);
    for _ in 0..6 {
        spawn_item(m, (x, y), [0, 0], 4, 6, 2.0);
    }
}

/// Une image d'une explosion : tant qu'elle est jeune et n'a touché
/// personne, elle renverse le joueur de son côté du filet, quel qu'il soit.
fn blast_strikes(m: &mut Match, mut blast: Effect) -> Option<Effect> {
    if blast.timer < 6 && blast.angle as i32 % 2 == 0 {
        let (o, range) = if blast.x <= m.center_x { (0, 40.0) } else { (1, 50.0) };
        let reach = [
            (blast.x - 35.0) as i32,
            (blast.y - 35.0) as i32,
            (blast.x + 35.0) as i32,
            (blast.y + 35.0) as i32,
        ];
        let p = &m.players[o];
        if collide_box(p.body_box, p.z, reach, 0.0, range) {
            blast.angle += 1.0;
            let knock_x = m.rand_mod(0x1e) as f32 - 15.0;
            let knock_y = m.rand_mod(0x1e) as f32 - 15.0;
            let p = &mut m.players[o];
            (p.state, p.substate) = (0x3c, 0);
            (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
            (p.knock_x, p.knock_y, p.knock_z) = (knock_x, knock_y, 13.0);
            m.freeze += 5;
            let (x, y, z) = (p.x, p.y, p.z);
            impact_burst(m, o, x, y, z);
        }
    }
    blast.timer += 1;
    (blast.timer <= 0x3f).then_some(blast)
}

/// Une image de la mire du joueur `j` : elle reste dans le camp adverse, et
/// s'efface à la fin du pilonnage.
pub fn hold_sight(m: &mut Match, j: usize) {
    let (left, right) = if j == 0 {
        (m.net_right, m.court_right)
    } else {
        (m.court_left, m.net_left)
    };
    let (top, bottom) = (m.court_top, m.court_bottom);
    let fires = m.players[j].state == 0x96;
    let slot = m.fx.slot_mut(SIGHTS, j);
    if !fires {
        *slot = None;
    }
    if let Some(mark) = slot {
        mark.timer += 1;
        mark.x = mark.x.clamp(left, right);
        mark.y = mark.y.clamp(top, bottom);
    }
}
