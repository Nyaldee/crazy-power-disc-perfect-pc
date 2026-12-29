//! Les obstacles : ceux des stages 3 à 5, la zone interdite qu'ouvre la
//! comète de la sorte 7, et ce que pose la sorte 9, le boss (sa bombe, sa
//! boule de feu, ses rayons et leur charge). C'est la liste du match
//! (`+0x2cb4`, un `std::vector` d'éléments de `0x34` octets), remplie par la
//! mise en place du stage ([`crate::engine::stage::setup`]) et par les coups,
//! et mise à jour chaque image par `FUN_00886de0`, après le disque.

use crate::engine::flaws::Flaw;
use crate::engine::disc_brain::spawn_item;
use crate::engine::jet::specials::impact_burst;
use crate::engine::{Match, collide_box, math};

/// La sorte d'un obstacle (`+0x00`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Sorte 0, stage 3 : un garde-but qui monte et descend devant un but
    /// (`FUN_00886f20`, `FUN_008875a0`). Il arrête les joueurs et renvoie le
    /// disque bas ; un disque renvoyé le fige 40 images.
    GoalGuard,
    /// Sorte 1, la bombe du boss (`0x8c`) : lancée en cloche dans le camp
    /// adverse (`FUN_00887720`, `FUN_008880a0`), elle attend au sol le
    /// joueur qui marche dessus.
    Bomb,
    /// Sorte 2, stage 4 : un déflecteur fixe (`FUN_00888250`), qui dévie le
    /// disque qui le touche.
    Deflector,
    /// Sorte 3, stage 5 : un plot au sol (`FUN_008889f0`) qui accélère le
    /// disque ou le freine selon sa variante, retirée à chaque point.
    Pad,
    /// Sorte 4, la boule de feu du boss (`0xa0`) : elle roule 600 images en
    /// rebondissant sur les murs et le filet (`FUN_00888ea0`,
    /// `FUN_00889bb0`), et renverse les joueurs.
    FireBall,
    /// Sorte 5, la comète de la sorte 7 (`0x96`) : une zone au milieu d'un camp
    /// (`FUN_0088a6c0`), où ni les joueurs ni un disque posé ne restent ; elle
    /// rétrécit, puis se referme.
    Zone,
    /// Sorte 6, un rayon du boss (`0xaa`) : il barre le court dans toute sa
    /// largeur (`FUN_0088b3a0`, `FUN_0088b8f0`), en tournant autour de la
    /// hauteur où il est né.
    Beam,
    /// Sorte 7 : la charge d'un rayon, 30 images avant lui (`FUN_0088bac0`,
    /// `FUN_0088bb60`).
    Charge,
}

/// Un obstacle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub kind: Kind,
    /// `+0x04` : la variante d'un plot (0 accélère, 1 freine), l'étape d'une
    /// bombe (0 en l'air, 1 posée) ou d'une boule de feu (0 en l'air, 1 au
    /// sol, 2 qui vient de rebondir), le sens de rotation d'un rayon.
    pub variant: i32,
    /// `+0x08` : le compteur de l'obstacle ; un obstacle touché le remet à
    /// zéro ou en négatif, et n'agit plus tant qu'il n'est pas repassé
    /// au-dessus de zéro. Le dessin du garde-but le lit.
    pub timer: i32,
    /// `+0x0c..+0x14` : la position.
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// `+0x18..+0x20` : la vitesse (`vz` vers le haut). Un garde-but n'a que
    /// `vy`, son sens de marche (±1) ; un rayon tient son angle, en degrés,
    /// dans `vx`.
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    /// `+0x24` : la boîte (gauche, haut, droite, bas).
    pub hitbox: [i32; 4],
}

impl Obstacle {
    /// Un obstacle en `at`, sans boîte, lancé à la vitesse `speed`.
    pub fn launched(kind: Kind, variant: i32, [x, y, z]: [f32; 3], [vx, vy, vz]: [f32; 3]) -> Obstacle {
        Obstacle { kind, variant, timer: 0, x, y, z, vx, vy, vz, hitbox: [0; 4] }
    }

    /// Un garde-but en `(x, y)`, qui part dans le sens `dir`.
    pub fn goal_guard(x: f32, y: f32, dir: f32) -> Obstacle {
        Obstacle::launched(Kind::GoalGuard, 0, [x, y, 0.0], [0.0, dir, 0.0])
    }

    /// Un obstacle fixe en `(x, y)`, de boîte `x ± half_w`, `y ± half_h`.
    pub fn fixed(kind: Kind, variant: i32, x: f32, y: f32, half_w: i32, half_h: i32) -> Obstacle {
        let (cx, cy) = (x as i32, y as i32);
        Obstacle {
            hitbox: [cx - half_w, cy - half_h, cx + half_w, cy + half_h],
            ..Obstacle::launched(kind, variant, [x, y, 0.0], [0.0; 3])
        }
    }

    /// La zone interdite, au milieu du camp de droite si `right`, de gauche
    /// sinon : trois cinquièmes de la largeur du camp de droite, et de la
    /// hauteur du court.
    pub fn zone(m: &Match, right: bool) -> Obstacle {
        let x = if right {
            (m.court_right - m.center_x) * 0.5 + m.center_x
        } else {
            (m.center_x - m.court_left) * 0.5 + m.court_left
        };
        let y = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
        let half_w = (m.court_right - m.center_x) * 0.3;
        let half_h = (m.court_bottom - m.court_top) * 0.3;
        Obstacle {
            hitbox: [(x - half_w) as i32, (y - half_h) as i32, (x + half_w) as i32, (y + half_h) as i32],
            ..Obstacle::launched(Kind::Zone, 0, [x, y, 0.0], [0.0; 3])
        }
    }

    /// Un point au hasard de la zone (le jeu tire `y` d'abord).
    pub fn anywhere(&self, m: &mut Match) -> (f32, f32) {
        let [left, top, right, bottom] = self.hitbox;
        let (w, h) = (right - left, bottom - top);
        let y = (m.rand_mod(h) as f32 + self.y) - h as f32 * 0.5;
        let x = (m.rand_mod(w) as f32 + self.x) - w as f32 * 0.5;
        (x, y)
    }

    /// Le point est-il dans la boîte ?
    fn holds(&self, x: f32, y: f32) -> bool {
        let [left, top, right, bottom] = self.hitbox.map(|edge| edge as f32);
        top < y && y < bottom && left < x && x < right
    }
}

/// `FUN_00886de0` : une image de l'obstacle `i` : ce qu'il fait, puis son
/// mouvement. S'il vient de se retirer, il ne bouge plus
/// ([`Flaw::RemovedObstacle`]).
pub fn update(m: &mut Match, i: usize) {
    let count = m.obstacles.len();
    let keeps_moving = m.has(Flaw::RemovedObstacle);
    let moves = |m: &mut Match, step: fn(&mut Match, usize)| {
        if i < m.obstacles.len() && (keeps_moving || m.obstacles.len() == count) {
            step(m, i);
        }
    };
    match m.obstacles[i].kind {
        Kind::GoalGuard => {
            guard_blocks(m, i);
            guard_moves(m, i);
        }
        Kind::Deflector => deflector(m, i),
        Kind::Pad => pad(m, i),
        Kind::Zone => zone(m, i),
        Kind::Bomb => {
            bomb(m, i);
            moves(m, bomb_moves);
        }
        Kind::FireBall => {
            let ball = m.obstacles[i];
            fire_ball(m, i);
            if m.obstacles.len() == count || (keeps_moving && i < m.obstacles.len()) {
                fire_ball_moves(m, i);
            } else if keeps_moving {
                // Dernière de la liste, la boule qui explose avance encore
                // d'une image : son rebond s'entend et secoue.
                m.obstacles.push(ball);
                fire_ball_moves(m, i);
                m.obstacles.pop();
            }
        }
        Kind::Beam => {
            beam(m, i);
            moves(m, |m, i| beam_turns(&mut m.obstacles[i]));
        }
        Kind::Charge => {
            m.obstacles[i].timer += 1;
            if m.obstacles[i].timer == 0x1e {
                m.obstacles.remove(i);
            }
            moves(m, |m, i| m.obstacles[i].z += 2.0);
        }
    }
}

/// La demi-largeur du garde-but pour les joueurs, et sa demi-hauteur.
const GUARD_REACH: f32 = 30.0;
const GUARD_HALF_HEIGHT: f32 = 50.0;
/// Le rayon du disque contre le garde-but.
const GUARD_DISC: f32 = 16.0;

/// `FUN_00886f20` : le garde-but repousse les joueurs qui le touchent (par
/// leur boîte de portée), puis renvoie le disque bas qui le heurte, hors
/// des états de repos, de tenue et de parade.
fn guard_blocks(m: &mut Match, i: usize) {
    m.obstacles[i].timer += 1;
    let o = m.obstacles[i];
    let right_side = 320.0 <= o.x;
    let level = |y: f32| y < o.y + GUARD_HALF_HEIGHT && o.y - GUARD_HALF_HEIGHT < y;
    for p in &mut m.players {
        if right_side {
            let edge = p.reach_box[2] as f32;
            if o.x - GUARD_REACH < edge && level(p.y) {
                p.x = (o.x - GUARD_REACH) - (edge - p.x);
            }
        } else {
            let edge = p.reach_box[0] as f32;
            if edge < o.x + GUARD_REACH && level(p.y) {
                p.x = (p.x - edge) + o.x + GUARD_REACH;
            }
        }
    }
    let d = &m.disc;
    if matches!(d.state, 4 | 5 | 6 | 0x16..=0x19 | 0x32) || 10.0 <= d.z {
        return;
    }
    let hits = if right_side {
        o.x < d.x + GUARD_DISC + d.vx
    } else {
        (d.x - GUARD_DISC) + d.vx < o.x
    };
    if !(hits && level(d.y)) {
        return;
    }
    m.sounds.push(0x12d);
    m.obstacles[i].timer = 0;
    let d = &mut m.disc;
    d.x = if right_side {
        o.x - GUARD_DISC
    } else {
        o.x + GUARD_DISC
    };
    // Le disque repart vers le milieu du court.
    let away = if right_side { -1.0 } else { 1.0 };
    if d.z == -10.0 {
        d.state = 1;
        d.vx = away * d.vx.abs();
        d.vz = 0.0;
    } else {
        d.state = 0x15;
        d.vx = away * (d.vx.abs() * 0.5);
        d.vz = d.momentum[2] * 0.5;
    }
    d.momentum[0] = -d.momentum[0];
}

/// La marge du garde-but sous le mur du haut et au-dessus du mur du bas.
const GUARD_MARGIN: f32 = 42.0;

/// `FUN_008875a0` : 40 images après avoir renvoyé le disque, le garde-but
/// reprend sa marche, et fait demi-tour contre les murs.
fn guard_moves(m: &mut Match, i: usize) {
    let (top, bottom) = (m.court_top + GUARD_MARGIN, m.court_bottom - GUARD_MARGIN);
    let o = &mut m.obstacles[i];
    if 40 < o.timer {
        o.y += o.vy;
    }
    if o.y < top {
        o.y = top;
        o.vy = -o.vy;
    } else if bottom < o.y {
        o.y = bottom;
        o.vy = -o.vy;
    }
}

/// `FUN_00888250` : le disque qui touche le déflecteur (à 30 de hauteur
/// près) est dévié. Pris par le haut ou le bas (à 60 degrés de la verticale
/// du déflecteur), il rebondit sur l'axe vertical ; pris par le côté, il
/// rebondit sur la tangente, ou tombe (`0x15`) si le virage dépasse 1,5
/// (environ 97 degrés). Puis l'arrêt sur image, deux éclats et dix
/// étincelles, et 10 images de répit.
fn deflector(m: &mut Match, i: usize) {
    let o = m.obstacles[i];
    if 0 < o.timer && collide_box(o.hitbox, o.z, m.disc.hitbox, m.disc.z, 30.0) {
        m.sounds.push(0xe6);
        let d = &m.disc;
        let heading = math::angle_to(d.x, d.y, d.x + d.vx, d.y + d.vy);
        let tangent = ((math::angle_to(o.x, o.y, d.x, d.y) + 90.0) as i32 % 360) as f32;
        let speed = math::distance(d.x, d.y, d.x + d.vx, d.y + d.vy).abs();
        let push = math::distance(d.x, d.y, d.x + d.momentum[0], d.y + d.momentum[1]);
        m.disc.z = -10.0;
        let d = &m.disc;
        let side = math::angle_to(o.x, o.y, d.x, d.y);
        let from_top_or_bottom = (30.0..=150.0).contains(&side) || (210.0..=330.0).contains(&side);
        if from_top_or_bottom {
            let slanted = (1.0..=179.0).contains(&heading) || (181.0..=359.0).contains(&heading);
            let angle = if slanted {
                (180.0 - heading) + 180.0
            } else {
                -(side - 180.0)
            };
            turn_disc(m, angle, speed, push);
        } else {
            let mut gap = tangent - heading;
            if gap < 0.0 {
                gap += 360.0;
            }
            let angle = if gap < 180.0 {
                heading
            } else {
                tangent - (heading - tangent)
            };
            let (hx, hy) = math::polar(heading, 1.0);
            let (ax, ay) = math::polar(angle, 1.0);
            if math::distance(hx, hy, ax, ay).abs() <= 1.5 {
                turn_disc(m, angle, speed, push);
            } else {
                m.sounds.push(0xe);
                let (cx, sy) = (
                    math::cos(angle * math::DEG2RAD),
                    math::sin(angle * math::DEG2RAD),
                );
                let d = &mut m.disc;
                d.state = 0x15;
                d.vx = (-(cx * f64::from(speed)) * 0.2) as f32;
                d.vy = (sy * f64::from(speed) * 0.2) as f32;
                d.vz = d.momentum[2] * 0.4;
                d.momentum[0] = -(cx * f64::from(push)) as f32;
                d.momentum[1] = (sy * f64::from(push)) as f32;
            }
        }
        let (x, y) = (m.disc.x, m.disc.y);
        for _ in 0..2 {
            let angle = m.rand_mod(360) as f32;
            m.fx_emit(0xe, 0, angle, x, y - 200.0, 190.0, 0.0, 1.0, 0.3, 0.2);
        }
        for _ in 0..10 {
            let angle = m.rand_mod(360) as f32;
            let vz = -((m.rand_mod(5) + 5) as f32);
            let speed = m.rand_mod(3) as f32;
            m.fx_emit_a(x, y, -10.0, [1.0, 0.6, 0.0], speed, vz, angle);
        }
        m.freeze += 2;
        m.obstacles[i].timer = -10;
    }
    m.obstacles[i].timer += 1;
}

/// Le disque repart dans la direction `angle`, à la vitesse `speed`, son
/// élan (`push`) tourné de même.
fn turn_disc(m: &mut Match, angle: f32, speed: f32, push: f32) {
    let d = &mut m.disc;
    d.spin_angle = angle;
    (d.vx, d.vy) = math::polar(angle, speed);
    (d.momentum[0], d.momentum[1]) = math::polar(angle, push);
}

/// `FUN_008889f0` : le disque qui passe sur le plot (à toute hauteur) est
/// accéléré de 20 % (variante 0, gerbe rouge) ou freiné de 10 % s'il va
/// assez vite (variante 1, gerbe bleue), puis le plot attend 5 images. À la
/// 30e image d'un point marqué, sa variante est retirée au hasard.
fn pad(m: &mut Match, i: usize) {
    m.obstacles[i].timer += 1;
    let o = m.obstacles[i];
    if 0 < o.timer && collide_box(o.hitbox, o.z, m.disc.hitbox, m.disc.z, 99999.0) {
        m.obstacles[i].timer = -5;
        let (factor, color, sparks) = if o.variant == 0 {
            (Some(1.2), [1.0, 0.4, 0.0], 20)
        } else {
            let fast = 1.0 < m.disc.vx.abs();
            (fast.then_some(0.9), [0.0, 0.4, 1.0], 10)
        };
        if let Some(f) = factor {
            let d = &mut m.disc;
            d.vx *= f;
            d.vy *= f;
            d.spin_speed *= f;
        }
        let [r, g, b] = color;
        for k in 0..3 {
            m.fx_spawn(0x15, 0, (k * 2) as f32 + 6.0, o.x, o.y, 0.0, 0.0, r, g, b);
        }
        for _ in 0..sparks {
            let vz = -((m.rand_mod(5) + 5) as f32);
            let y = (m.rand_mod(40) as f32 + o.y) - 20.0;
            let x = (m.rand_mod(40) as f32 + o.x) - 20.0;
            m.fx_emit_a(x, y, 0.0, color, 0.0, vz, 0.0);
        }
    }
    let d = &m.disc;
    if matches!(d.state, 4 | 5 | 0x18 | 0x19) && d.settle_timer == 0x1e {
        m.obstacles[i].variant = m.rand_mod(2);
    }
}

/// `FUN_0088a6c0` : une image de la zone interdite. Un joueur qui y entre est
/// ramené sur le bord le plus proche de son côté ; un disque posé (`0x16`) en
/// est éjecté. Elle perd un point de chaque côté toutes les 25 images, et se
/// referme à 100 de large ; tant qu'elle est dans le camp de droite,
/// l'ordinateur le sait ([`crate::engine::player::Player::zone_in_camp`]).
fn zone(m: &mut Match, i: usize) {
    let o = m.obstacles[i];
    for _ in 0..10 {
        let vz = -((m.rand_mod(5) + 4) as f32);
        let (x, y) = o.anywhere(m);
        m.fx_emit_a(x, y, 0.0, [0.5, 0.5, 0.0], 0.0, vz, 0.0);
    }
    for p in &mut m.players {
        if o.holds(p.x, p.y) {
            push_out(&o, &mut p.x, &mut p.y);
        }
    }
    if m.disc.state == 0x16 && o.holds(m.disc.x, m.disc.y) {
        eject_disc(m, &o);
    }
    let z = &mut m.obstacles[i];
    if z.timer % 25 == 0 {
        let [left, top, right, bottom] = z.hitbox;
        z.hitbox = [left + 1, top + 1, right - 1, bottom - 1];
    }
    z.timer += 1;
    let closes = z.hitbox[2] - z.hitbox[0] <= 100;
    if m.center_x <= o.x {
        m.players[1].zone_in_camp = true;
    }
    if closes {
        for (size, [r, g, b]) in [(30.0, [1.0, 0.8, 0.6]), (29.0, [0.6, 0.8, 1.0]), (28.0, [1.0, 0.8, 0.6])] {
            m.fx_spawn(0x15, 0, size, o.x, o.y, 0.0, 0.0, r, g, b);
        }
        m.obstacles.remove(i);
        m.players[1].zone_in_camp = false;
    }
}

/// Le point `(x, y)` ramené sur le bord de la zone, dans le quartier où il se
/// trouve : les diagonales de la zone les séparent.
fn push_out(o: &Obstacle, x: &mut f32, y: &mut f32) {
    let [left, top, right, bottom] = o.hitbox.map(|edge| edge as f32);
    let toward = |tx: f32, ty: f32| math::angle_to(o.x, o.y, tx, ty);
    let angle = toward(*x, *y);
    let bottom_left = toward(left, bottom);
    let top_left = toward(left, top);
    if (toward(right, bottom)..bottom_left).contains(&angle) {
        *y = bottom;
    } else if (bottom_left..top_left).contains(&angle) {
        *x = left;
    } else if (top_left..toward(right, top)).contains(&angle) {
        *y = top;
    } else {
        *x = right;
    }
}

/// Un disque posé dans la zone retombe (`0x14`) de 150 de haut, près d'un de
/// ses bords, au hasard.
fn eject_disc(m: &mut Match, o: &Obstacle) {
    let d = &mut m.disc;
    d.z = -150.0;
    (d.vx, d.vy, d.vz) = (0.0, 0.0, 5.0);
    d.state = 0x14;
    d.gravity = 0.7;
    let [left, top, right, bottom] = o.hitbox;
    let side = m.rand_mod(4);
    let along = if side < 2 { m.rand_mod(right - left) + left } else { m.rand_mod(bottom - top) + top } as f32;
    let away = m.rand_mod(20) as f32;
    let (x, y) = match side {
        0 => (along, top as f32 - away),
        1 => (along, away + bottom as f32),
        2 => (left as f32 - away, along),
        _ => (away + right as f32, along),
    };
    (m.disc.x, m.disc.y) = (x, y);
    m.fx_emit(0x32, 0, 270.0, x, y, 0.0, f32::from_bits(0x19), 1.0, 1.0, 1.0);
    for size in [10.0, 9.0, 8.0] {
        m.fx_spawn(0x15, 0, size, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
    }
}

/// Secoue l'écran de `strength` pendant `frames` images.
fn shake(m: &mut Match, strength: i32, frames: i32) {
    m.shake_b = strength;
    m.shake_on = true;
    m.shake_a = frames;
}

/// La boîte de demi-côté `half` autour de `(x, y)`.
fn square(x: f32, y: f32, half: i32) -> [i32; 4] {
    let (x, y) = (x as i32, y as i32);
    [x - half, y - half, x + half, y + half]
}

/// Le joueur `v`, touché, tombe (`0x3c`), projeté de `knock`.
fn topple(m: &mut Match, v: usize, [knock_x, knock_y, knock_z]: [f32; 3]) {
    let p = &mut m.players[v];
    p.state = 0x3c;
    p.substate = 0;
    (p.knock_x, p.knock_y, p.knock_z) = (knock_x, knock_y, knock_z);
}

/// Le disque tenu tombe des mains du joueur `v` (état `0x15`), à la vitesse
/// `speed`, son élan de `push` sur le côté.
fn drop_held_disc(m: &mut Match, v: usize, [vx, vy, vz]: [f32; 3], push: f32) {
    let x = m.players[v].x;
    let d = &mut m.disc;
    d.settle_timer = 0;
    d.state = 0x15;
    d.x = x;
    (d.vx, d.vy, d.vz) = (vx, vy, vz);
    d.momentum = [push, 0.0, 10.0];
}

/// Le disque est-il tenu, ou dans une parade ?
fn disc_held(m: &Match) -> bool {
    matches!(m.disc.state, 6 | 0x32)
}

/// `FUN_00887720` : la bombe posée explose sous le joueur qui la touche, qui
/// tombe et lâche le disque ; en l'air, elle se pose en touchant le sol.
fn bomb(m: &mut Match, i: usize) {
    m.obstacles[i].timer += 1;
    if m.obstacles[i].variant == 1 {
        let o = &mut m.obstacles[i];
        o.hitbox = square(o.x, o.y, 0x14);
        for v in 0..2 {
            let o = m.obstacles[i];
            let p = &m.players[v];
            if !collide_box(o.hitbox, o.z, p.body_box, p.z, 20.0) {
                continue;
            }
            // Le disque tenu, du même côté du court que la bombe.
            if v == 1 && 320.0 < o.x && 320.0 < m.disc.x && disc_held(m) {
                drop_held_disc(m, 1, [-4.0, 0.0, 10.0], -4.0);
            } else if v == 0 && o.x < 320.0 && m.disc.x < 320.0 && disc_held(m) {
                let vx = m.rand_mod(3) as f32 + 3.0;
                drop_held_disc(m, 0, [vx, 0.0, 10.0], 4.0);
            }
            m.sounds.push(0x239);
            m.sounds.push(6);
            topple(m, v, [0.0, 0.0, 10.0]);
            let p = &mut m.players[v];
            (p.speed, p.vx, p.vy) = (0.0, 0.0, 0.0);
            m.freeze += 5;
            shake(m, 10, 6);
            m.fx_spawn(0x41, 0, 100.0, o.x, o.y, o.z, 0.0, 1.0, 1.0, 1.0);
            for _ in 0..0x14 {
                let angle = m.rand_mod(360) as f32;
                let speed = m.rand_mod(0x1e) as f32;
                m.fx_emit_b(o.x, o.y, o.z, [1.0, 0.8, 0.0], speed, angle);
            }
            impact_burst(m, v, o.x, o.y, o.z);
            for _ in 0..6 {
                spawn_item(m, (o.x, o.y), [0, 0], 4, 8, 8.0);
            }
            // La suite de l'image se joue sur la bombe qui a pris sa place.
            m.obstacles.remove(i);
            if i == m.obstacles.len() {
                return;
            }
        }
    }
    let o = &mut m.obstacles[i];
    if 0.0 < o.z {
        (o.z, o.vz) = (0.0, 0.0);
        o.variant = 1;
        let (x, y) = (o.x, o.y);
        m.sounds.push(0x232);
        shake(m, 0xc, 8);
        m.fx_spawn(0x15, 0, 20.0, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
    }
}

/// `FUN_008880a0` : la cloche de la bombe, arrêtée à 30 du mur du haut ; rien
/// ne l'arrête en bas (le jeu y compare au mur du haut).
fn bomb_moves(m: &mut Match, i: usize) {
    let top = m.court_top;
    let o = &mut m.obstacles[i];
    if o.variant == 1 {
        return;
    }
    o.x += o.vx;
    o.y += o.vy;
    o.z -= o.vz;
    o.vz -= 1.0;
    if o.y - 30.0 < top {
        o.y = top + 30.0;
    }
}

/// `FUN_00888ea0` : la boule de feu crache fumée et débris une fois au sol,
/// renverse le joueur qu'elle touche, et explose à sa 600e image.
fn fire_ball(m: &mut Match, i: usize) {
    m.obstacles[i].timer += 1;
    let o = m.obstacles[i];
    if o.timer % 13 == 0 {
        m.sounds.push(0x23c);
    }
    if o.variant != 0 {
        if m.rand_mod(14) == 0 {
            spawn_item(m, (o.x, o.y), [40, 40], 0, 10, 2.0);
        }
        let back = math::angle_to(o.x + o.vx, o.y + o.vy, o.x, o.y);
        for _ in 0..4 {
            let vz = -(m.rand_mod(10) as f32);
            let speed = m.rand_mod(10) as f32;
            let y = (m.rand_mod(60) as f32 + o.y) - 40.0;
            let x = (m.rand_mod(60) as f32 + o.x) - 30.0;
            m.fx_emit_a(x, y, o.z, [1.0, 0.2, 0.1], speed, vz, back);
        }
        let speed = m.rand_mod(10) as f32 + 5.0;
        let y = (m.rand_mod(60) as f32 + o.y) - 40.0;
        let x = (m.rand_mod(60) as f32 + o.x) - 30.0;
        m.fx_emit_b(x, y, o.z, [1.0, 0.6, 0.2], speed, back);
    }
    for v in 0..2 {
        let p = &m.players[v];
        if !collide_box(o.hitbox, o.z, p.body_box, p.z, 1.0) {
            continue;
        }
        m.sounds.push(6);
        m.sounds.push(0xe);
        topple(m, v, [0.0, 0.0, 6.0]);
        let stopped = if m.has(Flaw::StoppedPlayer) { 1 } else { v };
        m.players[stopped].speed = 0.0;
        m.players[stopped].vy = 0.0;
        m.players[v].vx = 0.0;
        m.freeze += 5;
        // Le disque tombe des mains de qui le tient du côté de la boule.
        let right = m.center_x <= o.x;
        if disc_held(m) && right == (m.center_x <= m.disc.x) {
            drop_held_disc(m, usize::from(right), [0.0, 0.0, 14.0], 0.0);
        }
    }
    if o.timer == 600 {
        for (kind, size, [r, g, b]) in [(0x41, 120.0, [1.0, 1.0, 1.0]), (0x15, 60.0, [1.0, 0.6, 0.3]), (0x15, 52.0, [1.0, 0.5, 0.2]), (0xf, 120.0, [1.0, 1.0, 1.0])] {
            m.fx_spawn(kind, 0, size, o.x, o.y, o.z, 0.0, r, g, b);
        }
        for _ in 0..0x1e {
            let angle = m.rand_mod(360) as f32;
            let speed = m.rand_mod(50) as f32 + 10.0;
            m.fx_emit_b(o.x, o.y, o.z, [1.0, 0.8, 0.0], speed, angle);
        }
        for _ in 0..10 {
            spawn_item(m, (o.x, o.y), [0, 0], 4, 8, 8.0);
        }
        shake(m, 8, 10);
        m.obstacles.remove(i);
    }
}

/// `FUN_00889bb0` : la boule de feu vole jusqu'au sol, puis y roule à la
/// vitesse 6. Contre un mur ou le filet, elle repart dans le sens opposé, à 45
/// degrés près.
fn fire_ball_moves(m: &mut Match, i: usize) {
    let (left, right, top, bottom) = (m.court_left, m.court_right, m.court_top, m.court_bottom);
    let o = &mut m.obstacles[i];
    o.x += o.vx;
    o.y += o.vy;
    o.hitbox = square(o.x, o.y, 0x19);
    let heading = |o: &Obstacle| math::angle_to(o.x, o.y, o.x + o.vx, o.y + o.vy);
    if o.variant == 0 {
        o.z -= o.vz;
        o.vz -= 1.0;
        if 0.0 < o.z {
            (o.z, o.vz) = (0.0, 0.0);
            o.variant = 1;
            (o.vx, o.vy) = math::polar(heading(o), 6.0);
        }
        o.x = o.x.max(left).min(right);
        o.y = o.y.max(top).min(bottom);
        return;
    }
    let mut bumps = 0;
    if o.x < left || right < o.x {
        o.x = if o.x < left { left } else { right };
        o.vx = -o.vx;
        bumps += 1;
    }
    if o.y < top || bottom < o.y {
        o.y = if o.y < top { top } else { bottom };
        o.vy = -o.vy;
        bumps += 1;
    }
    if 0 < bumps {
        o.variant = 2;
    }
    let o = *o;
    for _ in 0..bumps {
        m.sounds.push(0x23d);
        shake(m, 3, 6);
    }
    if o.variant == 1 && collide_box(o.hitbox, o.z, m.net_box, 0.0, 10.0) {
        m.sounds.push(0x23d);
        shake(m, 6, 6);
        let x = if o.x < m.center_x { m.net_box[0] as f32 - 25.0 } else { m.net_box[2] as f32 + 25.0 };
        let o = &mut m.obstacles[i];
        o.x = x;
        o.vx = -o.vx;
        o.variant = 2;
    }
    if m.obstacles[i].variant == 2 {
        let swerve = m.rand_mod(90) as f32 - 45.0;
        let o = &mut m.obstacles[i];
        let speed = math::distance(o.x, o.y, o.x + o.vx, o.y + o.vy).abs();
        (o.vx, o.vy) = math::polar(swerve + heading(o), speed);
        o.variant = 1;
    }
}

/// `FUN_0088b3a0` : le rayon frappe une image sur trois, sur toute la largeur
/// du court ; le joueur touché tombe et lui échappe. Il s'éteint passé
/// l'image 1000, où le boss porte son compteur quand son coup finit.
fn beam(m: &mut Match, i: usize) {
    let o = &mut m.obstacles[i];
    o.hitbox = if o.timer % 3 == 0 {
        [0, o.y as i32 - 0x14, 640, o.y as i32 + 0x14]
    } else {
        [0; 4]
    };
    let o = *o;
    let (x, angle) = if 320.0 <= o.x { (o.x - 60.0, 180.0) } else { (o.x + 60.0, 0.0) };
    m.fx_emit_b(x, o.y, o.z, [1.0, 0.6, 0.2], 20.0, angle);
    for v in 0..2 {
        let p = &m.players[v];
        if !collide_box(p.body_box, p.z, o.hitbox, o.z, 10.0) {
            continue;
        }
        for sound in [6, 8, 0xe] {
            m.sounds.push(sound);
        }
        m.freeze += 8;
        let knock_x = m.players[v].knock_x;
        let knock_y = m.rand_mod(0x14) as f32 - 10.0;
        let knock_z = m.rand_mod(4) as f32 + 8.0;
        topple(m, v, [knock_x, knock_y, knock_z]);
        let p = &mut m.players[v];
        (p.vx, p.vy, p.speed) = (0.0, 0.0, 0.0);
        p.facing_scale = 1.0;
        p.body_box = [0; 4];
        let (x, y, z) = (p.x, p.y, p.z);
        impact_burst(m, v, x, y, z);
    }
    m.obstacles[i].timer += 1;
    if 999 < m.obstacles[i].timer {
        m.obstacles.remove(i);
    }
}

/// `FUN_0088b8f0` : le rayon tourne de 3 degrés par image, à la vitesse 3,
/// dans le sens de sa variante, sans passer sous le sol.
fn beam_turns(o: &mut Obstacle) {
    o.vx += match o.variant {
        0 => 3.0,
        1 => -3.0,
        _ => 0.0,
    };
    (o.vy, o.vz) = math::polar(o.vx, 3.0);
    o.y += o.vy;
    o.z = (o.z + o.vz).min(0.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::stage;

    fn on_stage(n: usize) -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, n);
        m
    }

    #[test]
    fn le_garde_but_marche_et_fait_demi_tour() {
        let mut m = on_stage(3);
        let start = m.obstacles[0].y;
        for _ in 0..41 {
            update(&mut m, 0);
        }
        assert_eq!(m.obstacles[0].y, start + 1.0, "il attend 40 images");
        m.obstacles[0].y = m.court_bottom - 42.5;
        update(&mut m, 0);
        assert_eq!(
            (m.obstacles[0].y, m.obstacles[0].vy),
            (m.court_bottom - 42.0, -1.0)
        );
    }

    #[test]
    fn le_garde_but_renvoie_le_disque_bas() {
        let mut m = on_stage(3);
        let guard = m.obstacles[1];
        m.disc.state = 1;
        m.disc.x = guard.x - 20.0;
        m.disc.y = guard.y;
        m.disc.z = -10.0;
        m.disc.vx = 8.0;
        m.disc.momentum = [6.0, 0.0, 3.0];
        update(&mut m, 1);
        assert_eq!(
            (
                m.disc.x,
                m.disc.vx,
                m.disc.momentum[0],
                m.obstacles[1].timer
            ),
            (guard.x - 16.0, -8.0, -6.0, 0)
        );
    }

    #[test]
    fn le_plot_accelere_ou_freine() {
        for (variant, expected) in [(0, 5.0 * 1.2), (1, 5.0 * 0.9)] {
            let mut m = on_stage(5);
            m.obstacles[2].variant = variant;
            m.obstacles[2].timer = 1;
            let o = m.obstacles[2];
            m.disc.hitbox = [
                o.x as i32 - 18,
                o.y as i32 - 18,
                o.x as i32 + 18,
                o.y as i32 + 18,
            ];
            m.disc.vx = 5.0;
            update(&mut m, 2);
            assert_eq!((m.disc.vx, m.obstacles[2].timer), (expected, -5));
        }
    }

    #[test]
    fn le_deflecteur_renvoie_un_disque_venu_d_en_haut() {
        let mut m = on_stage(4);
        let o = m.obstacles[0];
        m.obstacles[0].timer = 1;
        m.disc.x = o.x;
        m.disc.y = o.y - 10.0;
        m.disc.z = -10.0;
        m.disc.hitbox = [
            o.x as i32 - 18,
            o.y as i32 - 28,
            o.x as i32 + 18,
            o.y as i32 + 8,
        ];
        m.disc.vx = 0.0;
        m.disc.vy = 4.0;
        update(&mut m, 0);
        assert!(m.disc.vy < 0.0, "le disque remonte : {}", m.disc.vy);
        assert_eq!((m.freeze, m.obstacles[0].timer), (2, -9));
    }

    /// Un match au stage 0, avec l'obstacle `o` pour seul obstacle.
    fn with(o: Obstacle) -> Match {
        let mut m = on_stage(0);
        m.obstacles = vec![o];
        m
    }

    #[test]
    fn la_bombe_se_pose_puis_explose_sous_le_joueur() {
        let mut m = with(Obstacle::launched(Kind::Bomb, 0, [480.0, 250.0, -60.0], [0.0, 0.0, 20.0]));
        for _ in 0..60 {
            update(&mut m, 0);
        }
        assert_eq!((m.obstacles[0].variant, m.obstacles[0].z), (1, 0.0), "elle attend au sol");
        let p = &mut m.players[1];
        (p.x, p.y, p.z) = (480.0, 250.0, 0.0);
        p.body_box = [460, 230, 500, 270];
        m.disc.state = 6;
        m.disc.x = 480.0;
        update(&mut m, 0);
        assert!(m.obstacles.is_empty());
        assert_eq!((m.players[1].state, m.players[1].knock_z), (0x3c, 10.0));
        assert_eq!((m.disc.state, m.disc.vx), (0x15, -4.0), "le disque lui échappe");
    }

    #[test]
    fn la_boule_de_feu_rebondit_puis_explose() {
        let mut m = with(Obstacle::launched(Kind::FireBall, 0, [200.0, 250.0, -40.0], [14.0, 0.0, 7.0]));
        for p in &mut m.players {
            p.body_box = [0; 4];
        }
        for frame in 1..600 {
            update(&mut m, 0);
            let o = &m.obstacles[0];
            assert!(o.x >= m.court_left && o.x <= m.court_right, "image {frame} : {}", o.x);
            if o.variant != 0 {
                assert!((math::distance(0.0, 0.0, o.vx, o.vy).abs() - 6.0).abs() < 0.01, "image {frame}");
            }
        }
        update(&mut m, 0);
        assert!(m.obstacles.is_empty(), "elle explose à la 600e image");
    }

    #[test]
    fn le_rayon_frappe_une_image_sur_trois() {
        let mut m = with(Obstacle::launched(Kind::Beam, 0, [200.0, 250.0, 0.0], [0.0; 3]));
        let p = &mut m.players[1];
        (p.x, p.y, p.z) = (500.0, 250.0, 0.0);
        p.body_box = [480, 240, 520, 260];
        m.obstacles[0].timer = 1;
        update(&mut m, 0);
        assert_ne!(m.players[1].state, 0x3c);
        m.obstacles[0].timer = 3;
        update(&mut m, 0);
        assert_eq!((m.players[1].state, m.players[1].body_box), (0x3c, [0; 4]));
        m.obstacles[0].timer = 1000;
        update(&mut m, 0);
        assert!(m.obstacles.is_empty());
    }
}
