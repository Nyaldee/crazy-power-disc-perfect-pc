//! Le lâcher du super (`FUN_00496110` au sol, `FUN_0049a810` en l'air),
//! commun aux neuf sortes. Le super lancé dépend du code de super du joueur,
//! c'est-à-dire de l'état du disque qu'il a rattrapé : chaque sorte renvoie
//! le super du coup qu'elle a reçu. La direction tenue l'oriente ; à défaut,
//! certains supers tirent leur côté au hasard. Un code sans super remet le
//! disque au repos (état 0), et le joueur fait alors un lancer ordinaire.

use crate::engine::math::{self, polar};
use crate::engine::{Item, Match};
use crate::input::Buttons;

/// D'où vient la direction d'un super.
#[derive(Clone, Copy)]
enum Aim {
    /// Celle que tient l'humain.
    Held(Buttons),
    /// Celle que l'ordinateur tire au sort, et laisse dans `ai_move`.
    Drawn,
}

impl Aim {
    fn of(m: &Match, j: usize, cpu: bool) -> Aim {
        if cpu { Aim::Drawn } else { Aim::Held(m.input[j]) }
    }

    /// Le tirage de l'ordinateur entre `n` directions.
    fn draw(m: &mut Match, n: i32) -> usize {
        m.ai_move = m.rand_mod(n);
        m.ai_move as usize
    }

    /// Le côté vertical : −1 en haut, 1 en bas, 0 sinon (le haut l'emporte).
    fn side(self, m: &mut Match) -> f32 {
        match self {
            Aim::Held(input) if input.up => -1.0,
            Aim::Held(input) if input.down => 1.0,
            Aim::Held(_) => 0.0,
            Aim::Drawn => [-1.0, 1.0, 0.0][Aim::draw(m, 3)],
        }
    }

    /// Le côté vertical des supers qui n'ont pas de milieu : au sort si
    /// aucun n'est tenu.
    fn side_or_random(self, m: &mut Match) -> f32 {
        match self {
            Aim::Held(input) if input.up => -1.0,
            Aim::Held(input) if input.down => 1.0,
            Aim::Held(_) => [-1.0, 1.0][m.rand_mod(2) as usize],
            Aim::Drawn => [-1.0, 1.0][Aim::draw(m, 2)],
        }
    }

    /// La branche d'un éventail : haut puis bas avec `toward` tenu, haut
    /// puis bas seuls, et 4 sans direction.
    fn fan(self, m: &mut Match, toward: bool) -> usize {
        match self {
            Aim::Held(input) if input.up => if toward { 0 } else { 2 },
            Aim::Held(input) if input.down => if toward { 1 } else { 3 },
            Aim::Held(_) => 4,
            Aim::Drawn => Aim::draw(m, 5),
        }
    }

    /// La portée : 0 vers la gauche (la droite si `mirrored`), 1 de l'autre
    /// côté, 2 sans direction.
    fn reach(self, m: &mut Match, mirrored: bool) -> usize {
        match self {
            Aim::Held(input) => {
                let (first, second) = if mirrored { (input.right, input.left) } else { (input.left, input.right) };
                if first { 0 } else if second { 1 } else { 2 }
            }
            Aim::Drawn => Aim::draw(m, 3),
        }
    }
}

/// `(cos, sin)` d'un angle, chacun multiplié par `scale` et rangé en `f32`,
/// le sinus pris du côté `side` (−1, 0 ou 1).
fn aimed(angle: f32, scale: f32, side: f32) -> (f32, f32) {
    let (x, y) = polar(angle, scale);
    (x, if side == 0.0 { 0.0 } else { side * y })
}

/// Le joueur 1 lance vers la gauche : la vitesse et l'élan en x changent de
/// signe.
fn mirror(m: &mut Match, j: usize) {
    if j == 1 {
        m.disc.vx = -m.disc.vx;
        m.disc.momentum[0] = -m.disc.momentum[0];
    }
}

/// Le point des trois cinquièmes du camp adverse, où certains supers
/// retombent.
fn far_side(m: &Match, j: usize) -> f32 {
    if j == 0 {
        (m.court_right - m.center_x) * 0.4 + m.center_x
    } else {
        m.center_x - (m.center_x - m.court_left) * 0.4
    }
}

/// Le lâcher du super au sol : `FUN_00496110(j)`, ou `FUN_0049c690(j)` pour
/// l'ordinateur.
pub fn launch_ground(m: &mut Match, j: usize, cpu: bool) {
    let aim = Aim::of(m, j, cpu);
    m.reset_disc_trail();
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    match m.players[j].super_code {
        100 | 0x95 => {
            m.disc_trail_length = 0x1e;
            m.disc_trail_step = 1;
            let d = &m.disc;
            let a = 180.0 - math::angle_to(d.x, d.y, d.x + d.momentum[0], d.y + d.momentum[1]);
            let a = a + aim.side(m) * 10.0;
            m.super_angle = a;
            let d = &mut m.disc;
            d.state = 100;
            d.settle_timer = 0;
            (d.vx, d.vy) = polar(a, 15.0);
            d.vz = 15.0;
            d.gravity = 1.6;
            d.momentum = [polar(a, 3.0).0, 0.0, 13.0];
        }
        0x6a | 0x6b | 0x97 => {
            m.disc_trail_length = 0x1e;
            m.disc_trail_step = 2;
            let d = &mut m.disc;
            d.state = 0x6a;
            d.z = -10.0;
            d.vz = 0.0;
            let (dx, dy, dz) = (d.x, d.y, d.z);
            m.fx_spawn(0x1e, 0, 0.0, dx, dy, dz, 0.0, 1.0, 0.8, 0.4);
            let side = aim.side(m);
            let angle = if side == 0.0 { 0.0 } else { 20.0 };
            let d = &mut m.disc;
            (d.vx, d.vy) = aimed(angle, 4.0, side);
            let (mx, my) = aimed(angle, 3.0, side);
            d.momentum = [mx, my, 15.0];
            if j == 1 {
                d.vx = -d.vx;
                d.momentum[0] = -d.momentum[0];
                d.state = 0x6b;
            }
        }
        0x75..=0x77 | 0x99 => {
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            let side = aim.side(m);
            let (state, angle) = if side == 0.0 {
                (0x76, 0.0)
            } else {
                (0x75, 50.0)
            };
            let d = &mut m.disc;
            d.state = state;
            (d.vx, d.vy) = aimed(angle, 35.0, side);
            let (mx, my) = aimed(angle, 12.0, side);
            d.momentum = [mx, my, 14.0];
            let trail = if side == 0.0 && d.vx < 0.0 {
                180.0
            } else {
                side * angle
            };
            let (dx, dy) = (d.x, d.y);
            m.fx_spawn(5, 0, trail, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
            mirror(m, j);
        }
        0x78 => {
            m.disc_trail_length = 100;
            m.disc_trail_step = 3;
            let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
            m.fx_spawn(0x25, 0, 0.0, dx, dy, dz, 0.0, 0.4, 1.0, 1.0);
            let d = &mut m.disc;
            d.vx = 16.0;
            d.vy = 0.0;
            d.settle_timer = 10;
            d.z = -10.0;
            d.momentum = [26.0, 0.0, 20.0];
            d.state = 0x78;
            mirror(m, j);
        }
        0x7d => {
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            m.disc.state = 0x7d;
            let side = aim.side_or_random(m);
            // Le sort qui envoie vers le bas le disque d'un humain laisse un éclair de plus.
            let wake = matches!(aim, Aim::Held(input) if !input.up && !input.down) && 0.0 < side;
            let d = &mut m.disc;
            (d.vx, d.vy) = aimed(70.0, 19.0, side);
            let (mx, my) = aimed(70.0, 10.0, side);
            d.momentum = [mx, my, 10.0];
            let (dx, dy, dz) = (d.x, d.y, d.z);
            m.fx_spawn(5, 0, side * 70.0, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
            if wake {
                let (px, py) = (m.players[j].x, m.players[j].y);
                m.fx_emit(0xd, 0, 70.0, px, py + 10.0, 0.0, 0.0, 0.2, 0.4, 1.0);
            }
            m.fx_spawn(0x21, 0, side * 70.0, dx, dy, dz, 0.0, 0.7, 0.2, 1.0);
            m.fx_spawn(0x29, 0, side * 70.0, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
            mirror(m, j);
        }
        0x7e => creep(m, j, aim),
        0x81 => {
            let tilt = m.rand_mod(10) as f32 - 5.0;
            let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
            m.fx_spawn(0x1e, 0, tilt, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
            m.disc_trail_length = 0x1e;
            m.disc_trail_step = 2;
            m.disc.state = 0x81;
            // Le haut tenu la fait partir vers le bas et tourner à gauche, et
            // inversement ; sans direction, au hasard.
            let toward_up = 0.0 < aim.side_or_random(m);
            let d = &mut m.disc;
            if toward_up {
                d.spin_angle = -20.0;
                d.spin_rate = d.spin_rate.abs();
            } else {
                d.spin_angle = 20.0;
                d.spin_rate = -d.spin_rate.abs();
            }
            d.spin_speed = 19.0;
            d.field_58 = 4.0;
            d.field_10 = 2.0;
            (d.vx, d.vy) = polar(d.spin_angle, d.spin_speed);
            d.vz = 0.0;
            d.momentum = [8.0, 0.0, 14.0];
            let trail = if d.vx < 0.0 { 180.0 } else { 0.0 };
            let (dx, dy) = (d.x, d.y);
            m.fx_spawn(5, 0, trail, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
            if j == 1 {
                let d = &mut m.disc;
                d.vx = -d.vx;
                d.momentum[0] = -d.momentum[0];
                d.spin_angle = 180.0 - d.spin_angle;
                d.field_10 = -d.field_10;
                d.spin_rate = -d.spin_rate;
            }
        }
        0x82 => {
            let blue = m.rand_mod(8) as f32 * 0.4;
            let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
            m.fx_spawn(0x21, 0, 0.0, dx, dy, dz, 0.0, 0.0, 1.0, blue);
            m.disc_trail_length = 0x32;
            m.disc_trail_step = 2;
            // Vers le haut (270) ou vers le bas (90) ; sans direction, au hasard.
            let upward = aim.side_or_random(m) < 0.0;
            let d = &mut m.disc;
            d.state = 0x82;
            d.settle_timer = 2;
            d.z = -10.0;
            d.spin_rate = if upward { 1.0 } else { 0.0 };
            (d.vx, d.vy) = polar(if upward { 270.0 } else { 90.0 }, 14.0);
            d.momentum = [12.0, 0.0, 14.0];
            if j == 1 {
                d.vx = -d.vx;
                d.momentum[0] = -d.momentum[0];
                d.spin_rate += 10.0;
            }
        }
        0x83 => arc(m, j, aim, 10.0),
        0x87 | 0x9a => far_drop(m, j, aim),
        0x88 => spiral(m, j, 1.0),
        0x89 => {
            m.disc_trail_length = 0x1e;
            m.disc_trail_step = 2;
            let d = &mut m.disc;
            d.state = 0x89;
            d.spin_rate = d.spin_rate.abs();
            d.spin_speed = d.spin_speed.abs();
            let downward = 0.0 < aim.side_or_random(m);
            let d = &mut m.disc;
            d.spin_angle = if downward { 60.0 } else { 240.0 };
            d.vx = match aim {
                Aim::Held(_) => math::distance(d.x, 0.0, d.x + d.vx, 0.0).abs(),
                Aim::Drawn => 15.0,
            };
            d.vy = (math::sin(math::DEG2RAD * d.spin_angle) * f64::from(d.spin_speed)) as f32;
            d.vz = 0.0;
            d.momentum = [10.0, 0.0, 14.0];
            mirror(m, j);
            let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
            m.fx_spawn(0x21, 0, 0.0, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
            let trail = if m.disc.vx < 0.0 { 180.0 } else { 0.0 };
            m.fx_spawn(5, 0, trail, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
            let (px, py) = (m.players[j].x, m.players[j].y);
            for _ in 0..50 {
                let angle = m.rand_mod(360) as f32;
                let vz = -((m.rand_mod(5) + 3) as f32);
                let speed = m.rand_mod(20) as f32;
                m.fx_emit_a(px, py, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
            }
        }
        0x8a => rebound(m, j, aim),
        0x8b | 0x8c => {
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            m.disc.state = 0x8b;
            let (angle, pace) = match aim {
                Aim::Held(input) => {
                    let toward = if j == 0 { input.right } else { input.left };
                    let angles = if j == 0 { [-25.0, 25.0, -50.0, 50.0, 0.0] } else { [205.0, 155.0, 230.0, 130.0, 180.0] };
                    (angles[aim.fan(m, toward)], (1.0 - m.disc.spin_angle) * 12.0)
                }
                // L'ordinateur tire deux fois et ne garde que la seconde.
                Aim::Drawn => {
                    aim.fan(m, false);
                    ([-25.0, 25.0, -50.0, 50.0, 0.0][aim.fan(m, false)], 12.0)
                }
            };
            let d = &mut m.disc;
            let rad = angle * math::DEG2RAD;
            d.vx = (f64::from(pace) * math::cos(rad)) as f32;
            d.vy = (f64::from(pace) * math::sin(rad)) as f32;
            d.vz = 0.0;
            d.momentum = [
                (math::cos(rad) * 8.0) as f32,
                (math::sin(rad) * 8.0) as f32,
                8.0,
            ];
            if matches!(aim, Aim::Drawn) {
                mirror(m, j);
            }
        }
        0x8d | 0x9f => leap(m, j, aim, 14.0),
        0x8e => {
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            let toward = matches!(aim, Aim::Held(input) if input.right);
            let way = aim.fan(m, toward);
            let (angle, vx, vy) = [(-100.0, -4.0, -5.0), (100.0, -4.0, 5.0), (-50.0, -4.0, -10.0), (50.0, -4.0, 10.0), (0.0, 0.0, 0.0)][way];
            m.super_angle = angle;
            let d = &mut m.disc;
            d.state = 0x8e;
            d.vz = 0.0;
            d.field_58 = if way == 4 { 2.0 } else { 1.5 };
            d.vx = vx;
            d.vy = vy;
            d.momentum = [10.0, 0.0, 8.0];
            if j == 1 {
                d.vx = -d.vx;
                d.momentum[0] = -d.momentum[0];
                d.field_58 = -d.field_58;
            }
            let (dx, dy, dz) = (d.x, d.y, d.z);
            m.fx_spawn(5, 0, angle, dx - 400.0, dy, dz, 0.0, 0.0, 0.0, 0.0);
            m.fx_spawn(0x21, 0, angle, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
            m.fx_spawn(0x29, 0, angle, dx, dy, dz, 0.0, 1.0, 1.0, 0.0);
        }
        0x8f | 0x90 => {
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            m.disc.state = 0x8f;
            // L'ordinateur vise le camp de droite et retourne la vitesse.
            let (target, spin) = match aim {
                Aim::Held(_) => {
                    m.disc.settle_timer = 0;
                    m.disc.vz = m.rand_mod(10) as f32 + 15.0;
                    (far_side(m, j), m.disc.spin_rate.abs())
                }
                Aim::Drawn => {
                    m.disc.vz = 10.0;
                    (far_side(m, 0), 8.0)
                }
            };
            m.disc.vx = (target - m.players[j].x) / 50.0;
            let side = aim.side_or_random(m);
            let d = &mut m.disc;
            d.vy = side * 2.0;
            d.spin_rate = -side * spin;
            d.momentum = [5.0, 0.0, 8.0];
            if j == 1 {
                d.momentum[0] = -d.momentum[0];
                match aim {
                    Aim::Held(_) => d.spin_rate = -d.spin_rate,
                    Aim::Drawn => d.vx = -d.vx,
                }
            }
        }
        0x91 | 0x9b => soar(m, j, aim),
        0x94 => triple(m, j, aim),
        0x96 => {
            m.disc_trail_length = 0x1e;
            m.disc_trail_step = 1;
            let d = &m.disc;
            m.super_speed = math::distance(d.x, d.y, d.x + d.vx, d.y + d.vy).abs() * 1.2;
            let a = math::angle_to(d.x, d.y, d.x + d.momentum[0], d.y + d.momentum[1]);
            m.super_weight =
                math::distance(d.x, d.y, d.x + d.momentum[0], d.y + d.momentum[1]).abs();
            m.super_angle = 180.0 - a;
            let (a, speed) = (m.super_angle, m.super_speed);
            let d = &mut m.disc;
            (d.vx, d.vy) = polar(a, speed);
            d.vz = 0.0;
            (d.momentum[0], d.momentum[1]) = polar(a, speed);
            d.momentum[2] *= 1.2;
            d.state = 0x96;
            d.settle_timer = 0;
        }
        0x98 => {
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            // Vers soi : plus lent ; vers l'adversaire : plus vite.
            let speed = [2.0, 6.0, 4.0][aim.reach(m, j == 1)];
            let c = math::cos(0.0);
            let d = &mut m.disc;
            d.vx = (c * speed) as f32;
            d.vx *= 1.5;
            d.vy = 0.0;
            d.vz = 4.0;
            d.momentum = [(c * 5.0) as f32, 0.0, 12.0];
            d.state = 0x98;
            mirror(m, j);
        }
        _ => {
            m.disc_trail_length = 0;
            m.disc_trail_step = 1;
            m.disc.state = 0;
        }
    }
    m.players[j].super_code = 0;
}

/// Le lâcher du super en l'air : `FUN_0049a810(j)`, ou `FUN_004a0360(j)` pour
/// l'ordinateur. Il reconnaît moins de codes qu'au sol ; les autres remettent
/// le disque au repos.
pub fn launch_air(m: &mut Match, j: usize, cpu: bool) {
    let aim = Aim::of(m, j, cpu);
    m.reset_disc_trail();
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    // L'ordinateur tire ici une direction dont il ne fait rien.
    if cpu {
        Aim::draw(m, 3);
    }
    match m.players[j].super_code {
        100 | 0x95 => {
            m.disc_trail_length = 0x1e;
            m.disc_trail_step = 1;
            let d = &m.disc;
            let a = 180.0 - math::angle_to(d.x, d.y, d.x + d.momentum[0], d.y + d.momentum[1]);
            let a = a + aim.side(m) * 10.0;
            m.super_angle = a;
            let d = &mut m.disc;
            d.state = 100;
            d.settle_timer = 0;
            (d.vx, d.vy) = polar(a, 15.0);
            d.vz = 10.0;
            d.gravity = 1.6;
            d.momentum = [polar(0.0, 3.0).0, 0.0, 13.0];
        }
        0x75..=0x77 | 0x99 => {
            // Le piqué : le disque plonge droit (`vz = −7`, sans gravité).
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            let side = aim.side(m);
            let angle = if side == 0.0 { 0.0 } else { 20.0 };
            let d = &mut m.disc;
            d.state = 0x77;
            (d.vx, d.vy) = aimed(angle, 24.0, side);
            d.vz = -7.0;
            d.gravity = 0.0;
            let (mx, my) = aimed(angle, 12.0, side);
            d.momentum = [mx, my, 16.0];
            mirror(m, j);
        }
        0x7e => {
            creep(m, j, aim);
            // Le lanceur recule sous le choc.
            let p = &mut m.players[j];
            p.vx = if j == 0 { -3.0 } else { 3.0 };
            p.vy = 0.0;
            p.speed = 6.0;
        }
        0x83 => arc(m, j, aim, 0.0),
        0x87 | 0x9a => far_drop(m, j, aim),
        0x88 => spiral(m, j, -1.0),
        0x8a => rebound(m, j, aim),
        0x8d | 0x9f => leap(m, j, aim, 8.0),
        0x91 | 0x9b => soar(m, j, aim),
        0x98 => {
            m.disc_trail_length = 0x14;
            m.disc_trail_step = 2;
            let speed = [2.0, 6.0, 4.0][aim.reach(m, false)];
            let c = math::cos(0.0);
            let d = &mut m.disc;
            d.vx = (c * speed) as f32;
            d.vy = 0.0;
            d.vz = 2.0;
            d.momentum = [(c * 5.0) as f32, 0.0, 12.0];
            d.state = 0x98;
            mirror(m, j);
        }
        _ => {
            m.disc_trail_length = 0;
            m.disc_trail_step = 1;
            m.disc.state = 0;
        }
    }
    m.players[j].super_code = 0;
}

/// Super `0x7e` : le disque avance au pas, tout droit ou de biais.
fn creep(m: &mut Match, j: usize, aim: Aim) {
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
    let side = aim.side(m);
    let d = &mut m.disc;
    d.state = 0x7e;
    let straight = math::cos(0.0);
    if side == 0.0 {
        d.vx = (straight * 1.5) as f32;
        d.vy = 0.0;
    } else {
        d.vx = straight as f32;
        d.vy = side * 1.5;
    }
    d.vz = 0.0;
    d.momentum = [(straight * 6.0) as f32, 0.0, 10.0];
    let (dx, dy, dz) = (d.x, d.y, d.z);
    m.fx_spawn(5, 0, 0.0, dx - 400.0, dy, dz, 0.0, 0.0, 0.0, 0.0);
    mirror(m, j);
}

/// Super `0x83` : le disque part en cloche, de `vz` au départ.
fn arc(m: &mut Match, j: usize, aim: Aim, vz: f32) {
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
    let side = aim.side(m);
    let angle = if side == 0.0 { 0.0 } else { 20.0 };
    let d = &mut m.disc;
    d.vz = vz;
    d.field_58 = 1.0;
    d.state = 0x83;
    d.gravity = 1.2;
    (d.vx, d.vy) = aimed(angle, 9.0, side);
    let rad = math::DEG2RAD * angle;
    let (c, s) = (math::cos(rad), math::sin(rad));
    d.momentum = [
        (c + c) as f32,
        if side == 0.0 {
            0.0
        } else {
            side * (s + s) as f32
        },
        10.0,
    ];
    mirror(m, j);
}

/// Super `0x88` : le disque part en vrille, tournant dans le sens `turn`
/// (1 au sol, −1 en l'air) s'il descend, dans l'autre s'il monte.
fn spiral(m: &mut Match, j: usize, turn: f32) {
    m.disc_trail_length = 0x1e;
    m.disc_trail_step = 2;
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x21, 0, 0.0, dx, dy, dz, 0.0, 1.0, 0.0, 0.6);
    m.fx_spawn(0x29, 0, 0.0, dx, dy, dz, 0.0, 1.0, 0.0, 0.0);
    m.disc.state = 0x88;
    let down = m.rand_mod(2) == 0;
    let d = &mut m.disc;
    if down {
        d.spin_angle = 90.0;
        d.spin_rate = turn * d.spin_rate.abs();
    } else {
        d.spin_angle = 270.0;
        d.spin_rate = -turn * d.spin_rate.abs();
    }
    d.spin_speed = 12.0;
    let p = &mut m.players[j];
    p.facing_scale = d.spin_rate.abs() - 12.0;
    d.vx = p.facing_scale * 0.2 + 1.5;
    d.vy = 0.0;
    d.vz = 0.0;
    d.momentum = [4.0, 0.0, 20.0];
    mirror(m, j);
    let trail = if m.disc.vx < 0.0 { 180.0 } else { 0.0 };
    let (dx, dy) = (m.disc.x, m.disc.y);
    m.fx_spawn(5, 0, trail, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
}

/// Super `0x8a` : le disque reçu repart à la même vitesse, vers le haut ou
/// vers le bas.
fn rebound(m: &mut Match, j: usize, aim: Aim) {
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    m.fx_spawn(0x21, 0, 0.0, dx, dy, dz, 0.0, 1.0, 0.8, 0.6);
    let trail = if m.disc.vx < 0.0 { 180.0 } else { 0.0 };
    m.fx_spawn(5, 0, trail, dx - 400.0, dy, dz, 0.0, 0.0, 0.0, 0.0);
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
    let side = aim.side_or_random(m);
    let d = &mut m.disc;
    d.vx = d.vx.abs();
    d.vy = side * d.vy.abs();
    d.vz = 0.0;
    d.momentum[0] = d.momentum[0].abs();
    d.momentum[1] = side * d.momentum[1].abs();
    d.momentum[2] = 8.0;
    mirror(m, j);
    m.disc.state = 0x8a;
}

/// Supers `0x91`/`0x9b` : le disque s'élève d'un coup au-dessus du joueur.
fn soar(m: &mut Match, j: usize, aim: Aim) {
    let side = aim.side(m);
    let d = &mut m.disc;
    d.state = 0x91;
    d.settle_timer = 0;
    d.vy += side * 4.0;
    let p = &m.players[j];
    d.spin_angle = math::angle_to(p.x, p.y, p.x + 5.0, p.y + d.vy);
    (d.vx, d.vy) = polar(d.spin_angle, 5.0);
    d.vz = -20.0;
    d.gravity = 0.8;
    let (mx, my) = polar(d.spin_angle, 15.0);
    d.momentum = [-mx, my, 15.0];
    mirror(m, j);
}

/// Supers `0x87`/`0x9a` : le disque tombe du ciel aux trois cinquièmes du
/// camp adverse, dans une pluie de 20 débris.
fn far_drop(m: &mut Match, j: usize, aim: Aim) {
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
    let y = m.players[j].y + aim.side(m) * 120.0;
    let x = far_side(m, j);
    let d = &mut m.disc;
    d.x = x;
    d.y = y;
    d.z = -1.0;
    d.state = 0x87;
    m.shake_b = 0x10;
    m.shake_on = true;
    m.shake_a = 10;
    m.freeze += 3;
    let d = &mut m.disc;
    d.settle_timer = 0;
    d.vx = 0.0;
    d.vy = 0.0;
    d.vz = 20.0;
    d.gravity = 1.9;
    d.momentum = [6.0, 0.0, 20.0];
    if j == 1 {
        d.vx = -d.vx;
        d.momentum[0] = -d.momentum[0];
    }
    for _ in 0..20 {
        let Some(slot) = m.items.iter().position(|i| !i.active) else {
            continue;
        };
        let kind = m.rand_mod(6);
        let vx = m.rand_mod(8) as f32 - 2.0;
        let vy = m.rand_mod(6) as f32 - 2.0;
        let vz = -(m.rand_mod(6) as f32) - 6.0;
        let angle = m.rand_mod(360) as f32;
        let timer = m.rand_mod(4);
        let (dx, dy) = (m.disc.x, m.disc.y);
        m.items[slot] = Item {
            active: true,
            x: dx,
            y: dy,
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
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    for i in 0..2 {
        m.fx_spawn(
            0xf,
            0,
            (i * 30) as f32 + 30.0,
            dx,
            dy,
            dz,
            0.0,
            1.0,
            0.6,
            0.0,
        );
    }
}

/// Supers `0x8d`/`0x9f` : le disque saute en cloche (`vz` au départ) ; la
/// direction tenue règle sa portée (vers soi plus court, vers l'adversaire
/// plus long).
fn leap(m: &mut Match, j: usize, aim: Aim, vz: f32) {
    m.reset_disc_trail();
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
    let (vx, vy) = match aim {
        Aim::Held(input) => {
            let (left, right) = if j == 0 { (4.0, 10.0) } else { (10.0, 4.0) };
            let vx = if input.left { left } else if input.right { right } else { 7.0 };
            (vx, aim.side(m) * 3.0)
        }
        // L'ordinateur tire la hauteur avant la portée.
        Aim::Drawn => {
            let vy = [0.0, 3.0, -3.0][Aim::draw(m, 3)];
            ([7.0, 4.0, 10.0][Aim::draw(m, 3)], vy)
        }
    };
    let d = &mut m.disc;
    d.state = 0x8d;
    d.settle_timer = 0;
    d.vy = vy;
    d.vx = vx;
    d.vz = vz;
    d.gravity = 1.2;
    d.momentum = [2.0, 0.0, 12.0];
    d.field_58 = 2.0;
    let (px, py, pz, dz) = (m.players[j].x, m.players[j].y, m.players[j].z, m.disc.z);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(px, py, dz, [0.2, 0.4, 1.0], speed, vz, angle);
    }
    let (dx, dy) = (m.disc.x, m.disc.y);
    if j == 0 {
        m.fx_emit(3, 1, 0.0, px - pz * 0.5, py + pz, pz, 0.0, 0.0, 0.0, 0.0);
        m.fx_emit(0x12, 0, 0.0, px, py, pz, 0.0, 1.0, 0.7, 0.4);
        m.fx_emit(0xf, 0, 0.0, px, py, pz, 0.0, 1.0, 0.8, 0.6);
        m.fx_emit(
            0xd,
            0,
            35.0,
            (px - 20.0) - dz,
            py - 40.0,
            dz,
            0.0,
            0.2,
            0.4,
            1.0,
        );
        m.fx_spawn(0x21, 0, 0.0, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
        m.fx_spawn(0x3f, 0, 0.0, dx, dy, dz, 0.0, 0.5, 1.0, 1.0);
        m.fx_spawn(0x3f, 0, 0.0, dx, dy, dz, 0.0, 0.5, 1.0, 1.0);
    } else {
        m.fx_emit_p1(3, 0, 0.0, pz * 0.5 + px, py + pz, pz, 0.0, 0.0, 0.0, 0.0);
        m.fx_emit_p1(0x12, 0, 180.0, px, py, pz, 0.0, 1.0, 0.7, 0.4);
        m.fx_emit_p1(0xf, 0, 0.0, px, py, pz, 0.0, 1.0, 0.8, 0.6);
        m.fx_emit_p1(
            0xd,
            0,
            145.0,
            px + 20.0 + dz,
            py - 40.0,
            dz,
            0.0,
            0.2,
            0.4,
            1.0,
        );
        m.fx_spawn(0x21, 0, 180.0, dx, dy, dz, 0.0, 1.0, 1.0, 1.0);
        m.fx_spawn(0x3f, 0, 180.0, dx, dy, dz, 0.0, 0.5, 1.0, 1.0);
        m.fx_spawn(0x3f, 0, 180.0, dx, dy, dz, 0.0, 0.5, 1.0, 1.0);
        m.disc.vx = -m.disc.vx;
        // Le jeu laisse vers la droite l'élan du disque de l'ordinateur.
        if matches!(aim, Aim::Held(_)) {
            m.disc.momentum[0] = -m.disc.momentum[0];
        }
    }
}

/// Super `0x94` : le lancer triple renvoyé, dans l'angle de l'éventail
/// reçu, ramené entre 0 et 90 degrés.
fn triple(m: &mut Match, j: usize, aim: Aim) {
    let side = aim.side(m);
    m.disc.state = 0x94;
    m.disc_trail_length = 0x1e;
    m.disc_trail_step = 2;
    let f = if m.flying[0].vy == 0.0 {
        m.flying[1]
    } else {
        m.flying[0]
    };
    let mut a = math::angle_to(f.x, f.y, f.x + f.vx, f.y + f.vy);
    let (px, py) = (m.players[j].x, m.players[j].y);
    m.disc.x = px + 45.0;
    m.disc.y = py;
    a = a.abs();
    if 270.0 <= a {
        a = 360.0 - a;
    } else if 180.0 <= a {
        a -= 180.0;
    } else if 90.0 <= a {
        a = 180.0 - a;
    }
    m.super_angle = a;
    let rad = a * math::DEG2RAD;
    let (c, s) = (math::cos(rad), math::sin(rad));
    let (fan_vx, fan_vy) = ((c * 9.0) as f32, (s * 9.0) as f32);
    let (fan_mx, fan_my) = ((c * 6.5) as f32, (s * 6.5) as f32);
    let straight = polar(0.0, 9.0).0;
    let launch = |f: &mut crate::engine::Flying, vx: f32, vy: f32| {
        f.active = true;
        f.state = 1;
        f.timer = 0;
        f.x = px + 45.0;
        f.y = py;
        f.z = -10.0;
        f.vx = vx;
        f.vy = vy;
        f.vz = 0.0;
    };
    let d = &mut m.disc;
    if side == 0.0 {
        d.z = -10.0;
        d.vx = straight;
        d.vy = 0.0;
        d.momentum = [polar(0.0, 6.5).0, 0.0, 10.0];
        launch(&mut m.flying[0], fan_vx, -fan_vy);
        launch(&mut m.flying[1], fan_vx, fan_vy);
    } else {
        launch(&mut m.flying[0], straight, 0.0);
        d.settle_timer = 0;
        d.z = -10.0;
        d.vx = fan_vx;
        d.vy = side * fan_vy;
        d.vz = 0.0;
        d.momentum = [fan_mx, side * fan_my, 10.0];
        launch(&mut m.flying[1], fan_vx, -side * fan_vy);
    }
    if j == 1 {
        let x = m.players[1].x - 45.0;
        m.disc.x = x;
        for f in &mut m.flying[..2] {
            f.vx = -f.vx;
            f.x = x;
        }
        m.disc.vx = -m.disc.vx;
        m.disc.momentum[0] = -m.disc.momentum[0];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.center_x = 320.0;
        m.players[0].x = 100.0;
        m.players[0].y = 250.0;
        m.players[1].x = 540.0;
        m.players[1].y = 250.0;
        m
    }

    #[test]
    fn sans_super_le_disque_revient_au_repos() {
        let mut m = arena();
        m.disc.state = 9;
        m.players[0].super_code = 0x65;
        launch_ground(&mut m, 0, false);
        assert_eq!(m.disc.state, 0);
        assert_eq!(m.players[0].super_code, 0, "le code est consommé");
    }

    #[test]
    fn le_super_en_cloche_renvoie_vers_l_adversaire() {
        let mut m = arena();
        m.players[0].super_code = 100;
        m.disc.x = 120.0;
        m.disc.y = 250.0;
        m.disc.momentum = [-3.0, 0.0, 13.0];
        launch_ground(&mut m, 0, false);
        let d = &m.disc;
        assert_eq!((d.state, d.vz, d.gravity), (100, 15.0, 1.6));
        assert!(
            d.vx > 14.0,
            "l'élan reçu vers la gauche, renvoyé vers la droite : {}",
            d.vx
        );
    }

    #[test]
    fn le_joueur_1_lance_vers_la_gauche() {
        let mut m = arena();
        m.players[1].super_code = 0x78;
        launch_ground(&mut m, 1, false);
        assert_eq!((m.disc.vx, m.disc.momentum[0]), (-16.0, -26.0));
    }

    #[test]
    fn la_pluie_de_debris_remplit_le_pool() {
        let mut m = arena();
        m.players[0].super_code = 0x87;
        launch_ground(&mut m, 0, false);
        assert_eq!(m.items.iter().filter(|i| i.active).count(), 20);
        assert!((m.disc.x - 441.2).abs() < 1e-3);
        assert_eq!(m.freeze, 3);
    }
}
