//! Les lancers (états `0x1e..0x2e`) : chacun a une préparation, un lâcher à
//! une image précise, puis une récupération. Les angles, vitesses, poids et
//! effets sont ceux du profil de la sorte ([`super::Throws`]).
//!
//! Une préparation chargée (`facing_scale` > 1) avance plus lentement : le
//! sous-compteur ne gagne une image de plus que lorsqu'il a rattrapé
//! `(charge − 1) × facteur`. À charge 1, il avance de deux images par image.
//! Le cri du lancer (sons 0..2 et les voix de la sorte) coupe l'image où il
//! part : le cerveau s'arrête là, sans compteur ni coup reçu.
//!
//! Le joueur 1 lance en miroir, vitesses en x opposées ; les écarts du jeu
//! entre les deux joueurs sont dans le profil. L'ordinateur choisit la
//! direction par [`Match::ai_move`], que chaque lancer lit à sa façon.

use crate::engine::flaws::Flaw;
use crate::engine::fighter::strikes::{end_after, fall_after, stand_after};
use super::hit::{get_hit, get_hit_once};
use super::resolve::resolve_move_as;
use super::{Aim, Cry, Release, Tilt, cpu_move, decide, forward, fx, SOUNDS, profile_of, side, tilt};
use crate::engine::math::{self, polar};
use crate::engine::{Match, collide_box};

/// Le cri du lancer, tant que le sous-compteur est sous `cry.until`
/// ([`super::Cry`]) : à charge 1, le cri long (son 2 et l'une des deux voix au
/// hasard) ; à charge faible, le son 1 ; à charge forte, le son 0 (ou ceux de
/// la sorte, [`super::Sounds::throw`]). Rend vrai si le cri est parti : le
/// cerveau s'arrête.
fn shout(m: &mut Match, j: usize, cry: Cry) -> bool {
    let Cry {
        until,
        weak_after,
        strong_after,
    } = cry;
    let profile = profile_of(m, j);
    let [strong, weak, full] = profile.voices.sounds.throw;
    let (substate, charge) = (m.players[j].substate, m.players[j].facing_scale);
    if !m.shouted[j] && substate < until {
        let sound = if charge <= profile.charge.weak {
            if charge == 1.0 {
                m.sounds.push(full);
                let [first, second] = profile.voices.shout;
                Some(if m.rand_mod(2) == 0 { first } else { second })
            } else if weak_after < substate {
                Some(weak)
            } else {
                None
            }
        } else if strong_after < substate {
            Some(strong)
        } else {
            None
        };
        if let Some(id) = sound {
            m.sounds.push(id);
            m.shouted[j] = true;
            return true;
        }
    }
    if until <= substate {
        m.shouted[j] = false;
    }
    false
}

/// Le début de l'image des courbes et de la relance A : le cri et la lecture
/// des entrées, dans l'ordre de la sorte ([`super::Throws::shout_first`]).
/// Rend vrai si le cri est parti.
fn shout_and_read(m: &mut Match, j: usize, cry: Cry) -> bool {
    if profile_of(m, j).throws.shout_first {
        if shout(m, j, cry) {
            return true;
        }
        read_throw(m, j);
        false
    } else {
        read_throw(m, j);
        shout(m, j, cry)
    }
}

/// La lecture des entrées d'un lob, d'une courbe ou d'une relance, qui ne
/// range que l'image dans l'anneau. Dans certains états, le jeu lit celles du
/// joueur 1 avec l'exemplaire du joueur 0 ([`super::P1Strays`]).
fn read_throw(m: &mut Match, j: usize) {
    let strays = &profile_of(m, j).throws.p1_strays;
    let astray = j == 1 && strays.states.contains(&m.players[j].state) && (strays.cpu || !m.p1_cpu);
    if astray && m.has(Flaw::ForeignRing) {
        resolve_move_as(m, 99999, j, 0);
    } else {
        decide(m, 99999, j);
    }
}

/// L'avance de la préparation, sous `until` : une image de plus si la charge
/// vaut 1 ou si le sous-compteur a rattrapé `(charge − 1) × factor`.
fn wind_up(m: &mut Match, j: usize, until: i32, factor: f32) {
    let p = &mut m.players[j];
    if p.substate < until
        && (p.facing_scale == 1.0 || ((p.facing_scale - 1.0) * factor) as i32 <= p.substate)
    {
        p.substate += 1;
    }
}

/// Au moment `at`, tant que la charge reste sous `limit / 10`, l'image se
/// répète et la charge gagne 0,1 : un lancer faible laisse le joueur figé
/// plus longtemps.
pub fn linger(m: &mut Match, j: usize, at: i32, limit: f32) {
    linger_by(m, j, at, limit, 0.1);
}

/// [`linger`], où la charge gagne `step` à chaque image répétée.
pub fn linger_by(m: &mut Match, j: usize, at: i32, limit: f32, step: f32) {
    let p = &mut m.players[j];
    if p.substate == at && 0.0 < limit - p.facing_scale * 10.0 {
        p.substate -= 1;
        p.facing_scale += step;
    }
}

/// Les drapeaux d'un lancer faible.
fn mark_weak(m: &mut Match, j: usize) {
    if m.players[j].facing_scale <= profile_of(m, j).charge.weak {
        m.disc_trail_length = 0x14;
        m.disc_trail_step = 2;
    }
}

/// Ce que la sorte ajoute au lâcher ([`super::Throws::release`]).
fn show_release(m: &mut Match, j: usize, release: Release) {
    if let Some(show) = profile_of(m, j).throws.release {
        show(m, j, release);
    }
}

/// Le lâcher remet le compteur du disque à zéro, si la sorte le fait pour
/// ce joueur.
fn reset_settle(m: &mut Match, j: usize, resets: [bool; 2]) {
    if resets[j] {
        m.disc.settle_timer = 0;
    }
}

/// L'échelle que laisse un lancer parti à charge 1.
pub(crate) fn spend_charge(m: &mut Match, j: usize) {
    m.players[j].facing_scale = profile_of(m, j).charge.spent;
}

/// La gerbe d'un lancer à charge 1 : 50 étincelles bleues à `(x, y, z)`,
/// projetées de `−(rand % 5 + lift)` ; `mirrored` : à l'envers.
pub(crate) fn release_spray(m: &mut Match, j: usize, z: f32, lift: i32, mirrored: bool) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + lift) as f32);
        let speed = m.rand_mod(20) as f32;
        let speed = if mirrored { -speed } else { speed };
        m.fx_emit_a(x, y, z, [0.2, 0.4, 1.0], speed, vz, angle);
    }
}

/// Le sillage bleu d'un lancer à charge 1.
pub(crate) fn wake(m: &mut Match, j: usize, angle: f32, x: f32, y: f32, z: f32) {
    fx(m, j, 0xd, 0, angle, x, y, z, 0.0, 0.2, 0.4, 1.0);
}

/// Où tombe un lob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// Juste derrière le filet.
    Near,
    /// Sur la ligne de but adverse.
    Far,
    /// Entre les deux.
    Middle,
}

/// La visée d'un lob : sa pente (vers le haut ou le bas de l'écran) et où
/// il tombe. Un joueur humain la tient au stick (gauche avant droite) ;
/// l'ordinateur la lit dans la grille de [`Match::ai_move`] : la ligne pour
/// la pente, la colonne (0 l'avant, 2 l'arrière) pour la portée.
fn lob_aim(m: &Match, j: usize) -> (Tilt, Reach) {
    if let Some(choice) = cpu_move(m, j) {
        let slope = match choice {
            0..=2 => Tilt::Up,
            6..=8 => Tilt::Down,
            _ => Tilt::Straight,
        };
        let reach = match choice {
            0 | 3 | 6 => Reach::Far,
            2 | 5 | 8 => Reach::Near,
            _ => Reach::Middle,
        };
        return (slope, reach);
    }
    let input = &m.input[j];
    let slope = if input.up {
        Tilt::Up
    } else if input.down {
        Tilt::Down
    } else {
        Tilt::Straight
    };
    let reach = if input.left {
        if j == 0 { Reach::Near } else { Reach::Far }
    } else if input.right {
        if j == 0 { Reach::Far } else { Reach::Near }
    } else {
        Reach::Middle
    };
    (slope, reach)
}

/// La vitesse en y d'un lob de pente `slope`.
fn lob_vy(tilt: Tilt, slope: f32) -> f32 {
    match tilt {
        Tilt::Up => -slope,
        Tilt::Down => slope,
        Tilt::Straight => 0.0,
    }
}

/// Le point de chute en x d'un lob du joueur `j`.
fn lob_target(m: &Match, j: usize, reach: Reach) -> f32 {
    match (j, reach) {
        (0, Reach::Near) => m.net_right + 30.0,
        (0, Reach::Far) => m.court_right,
        (0, Reach::Middle) => (m.court_right - m.net_right) * 0.5 + m.net_right,
        (_, Reach::Near) => m.net_left - 30.0,
        (_, Reach::Far) => m.court_left,
        (_, Reach::Middle) => (m.net_left - m.court_left) * 0.5 + m.court_left,
    }
}

/// États `0x1e..0x21` : un rattrapage réflexe de huit images, dans une boîte
/// de 25 autour du joueur, sans effets.
pub fn reflex_catch(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    let p = &mut m.players[j];
    p.substate += 1;
    if 7 < p.substate {
        p.state = 10;
        p.substate = 0;
    }
    let (x, y) = (p.x as i32, p.y as i32);
    p.catch_box = [x - 0x19, y - 0x19, x + 0x19, y + 0x19];
    if m.disc.uncatchable || !collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, 30.0) {
        return;
    }
    // Le son commun, pour la sorte 6 aussi.
    m.sounds.push(SOUNDS.catch);
    m.disc.z = -10.0;
    let momentum = m.disc.momentum;
    let frames = super::brain::push_frames(m, j, 0, momentum);
    let push = profile_of(m, j).receive.reflex_push;
    let p = &mut m.players[j];
    p.super_code = m.disc.state;
    m.disc.state = 6;
    p.state = if m.field_2c71 { 0x31 } else { 0x34 };
    m.freeze += 2;
    (p.knock_x, p.knock_y, p.knock_z) = (momentum[0], momentum[1], momentum[2]);
    p.substate = frames;
    if p.substate == 0 {
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
    } else {
        let n = p.substate as f32;
        p.vx = (momentum[0] * push) / n;
        p.vy = (momentum[1] * push) / n;
        p.speed = (momentum[2] * push) / n;
    }
}

/// État `0x27`, le lancer de base (B en tenue) : un lob lâché à la 16e
/// image, qui retombe au bout de son temps de vol sur la cible ; fin après
/// 36 images.
pub fn base_throw(m: &mut Match, j: usize) {
    read_throw(m, j);
    let substate = m.players[j].substate;
    if substate == 9 {
        m.sounds.push(profile_of(m, j).voices.sounds.lob[j]);
    }
    if substate == 0x10 {
        let lob = &profile_of(m, j).throws.lob;
        m.reset_disc_trail();
        m.disc_trail_length = 10;
        m.disc_trail_step = 2;
        let (x, y) = (m.players[j].x, m.players[j].y);
        let (tilt, reach) = lob_aim(m, j);
        let target = lob_target(m, j, reach);
        let d = &mut m.disc;
        let [hand_x, hand_y] = lob.hand[j];
        d.x = x + hand_x * side(j);
        d.y = y + hand_y;
        d.z = lob.height;
        d.settle_timer = 0;
        d.state = 9;
        d.vy = lob_vy(tilt, lob.slope);
        d.vx = (target - x) / lob.frames;
        d.vz = lob.vz;
        d.gravity = lob.gravity;
        d.momentum = [0.0, 0.0, 15.0];
    }
    m.players[j].substate += 1;
    stand_after(m, j, 0x23);
    get_hit(m, j);
}

/// Un joueur humain : l'avant avec le haut ou le bas, puis le haut, le bas.
/// L'ordinateur : 2, 3, 1, 4, le reste tout droit.
/// Quand le haut et le bas ont leurs propres états
/// ([`super::ChargedThrow::apart`]), l'état les donne, et `0x28` ne penche
/// que d'un cran.
fn charged_aim(m: &Match, j: usize) -> Aim {
    if profile_of(m, j).throws.charged.apart {
        return apart_aim(m, j);
    }
    if let Some(choice) = cpu_move(m, j) {
        return match choice {
            2 => Aim::ForwardUp,
            3 => Aim::ForwardDown,
            1 => Aim::Up,
            4 => Aim::Down,
            _ => Aim::Straight,
        };
    }
    let input = &m.input[j];
    let ahead = forward(input, j);
    if ahead && input.up {
        Aim::ForwardUp
    } else if ahead && input.down {
        Aim::ForwardDown
    } else if input.up {
        Aim::Up
    } else if input.down {
        Aim::Down
    } else {
        Aim::Straight
    }
}

fn apart_aim(m: &Match, j: usize) -> Aim {
    match m.players[j].state {
        0x2e => return Aim::Up,
        0x2f => return Aim::Down,
        _ => {}
    }
    let (up, down) = match cpu_move(m, j) {
        Some(choice) => (choice == 2, choice == 3),
        None => (m.input[j].up, m.input[j].down),
    };
    if up {
        Aim::ForwardUp
    } else if down {
        Aim::ForwardDown
    } else {
        Aim::Straight
    }
}

/// État `0x28`, le lancer chargé (C en tenue) : lâché à la 11e image, il
/// glisse au ras du sol (`état 1`, `z = −10`), d'autant plus vite que la
/// charge est faible et d'autant plus lourd qu'elle est forte.
pub fn charged_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    let throw = &profile_of(m, j).throws.charged;
    if shout(m, j, throw.cry) {
        return;
    }
    wind_up(m, j, 10, 10.0);
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        release_charged(m, j);
    }
    linger_by(m, j, throw.linger_at, 20.0, throw.linger_step);
    stand_after(m, j, 0x17);
    get_hit_once(m, j);
}

fn release_charged(m: &mut Match, j: usize) {
    let throw = &profile_of(m, j).throws.charged;
    m.reset_disc_trail();
    mark_weak(m, j);
    let (x, y, charge) = (m.players[j].x, m.players[j].y, m.players[j].facing_scale);
    let s = side(j);
    let aim = charged_aim(m, j);
    let shot = throw.shots.get(aim);
    let flair = throw.flair[j].get(aim);
    let [hand_x, hand_y] = *throw.hands.get(aim);
    m.disc.x = x + hand_x * s;
    m.disc.y = y + hand_y;
    m.disc.vz = 0.0;
    reset_settle(m, j, throw.resets_settle);
    m.disc.state = 1;
    m.disc.z = -10.0;
    let rad = math::DEG2RAD * shot.angle.abs();
    let sign = if shot.angle < 0.0 { -1.0 } else { 1.0 };
    let (c, sn) = (math::cos(rad), math::sin(rad));
    m.disc.vx = s * ((c * f64::from(shot.speed)) as f32) / charge;
    m.disc.vy = if shot.angle == 0.0 {
        0.0
    } else {
        (sign * ((sn * f64::from(shot.speed)) as f32)) / charge
    };
    m.disc.momentum[0] = s * ((c * f64::from(shot.weight)) as f32) * charge;
    m.disc.momentum[1] = if shot.angle == 0.0 {
        0.0
    } else {
        (sign * ((sn * f64::from(shot.weight)) as f32)) * charge
    };
    m.disc.momentum[2] = throw.lift * charge;
    show_release(m, j, Release::Charged(aim));
    if charge == 1.0 {
        let trail = flair.trail[usize::from(m.disc.vx < 0.0)];
        let (dx, dy) = (m.disc.x, m.disc.y);
        m.fx_spawn(
            5,
            0,
            trail,
            dx + flair.trail_dx,
            dy,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        );
        let [angle, wx, wy] = flair.wake;
        wake(m, j, angle, x + wx, y + wy, 0.0);
        spend_charge(m, j);
        release_spray(m, j, 0.0, 3, throw.mirrored_spray[j]);
    }
}

/// État `0x29`, le lancer chargé arrière tenu (C + arrière en tenue) : un
/// lob tendu (`état 10`) lâché à la 16e image, plus haut et plus court que
/// la charge est forte.
pub fn high_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    let throw = &profile_of(m, j).throws.high;
    if shout(m, j, throw.cry) {
        return;
    }
    wind_up(m, j, 0xf, 18.0);
    if m.players[j].substate == 0x10 {
        release_high(m, j);
    }
    linger(m, j, throw.linger_at, 17.0);
    m.players[j].substate += 1;
    stand_after(m, j, 0x23);
    get_hit_once(m, j);
}

fn release_high(m: &mut Match, j: usize) {
    let throw = &profile_of(m, j).throws.high;
    m.reset_disc_trail();
    mark_weak(m, j);
    let (x, y, charge) = (m.players[j].x, m.players[j].y, m.players[j].facing_scale);
    let s = side(j);
    let aim = tilt(m, j);
    let d = &mut m.disc;
    let [hand_x, hand_y] = throw.hand[j];
    d.x = x + hand_x * s;
    d.y = y + hand_y;
    d.z = throw.height;
    d.settle_timer = 0;
    d.state = 10;
    // Le temps de vol grandit avec la charge ; la vitesse en découle.
    let flight = (charge - 1.0) * throw.flight[0] + throw.flight[1];
    let speed = throw.reach / flight;
    let (angle, momentum_angle, sign) = match aim {
        Tilt::Up => (throw.angle, throw.momentum_angle[j], -1.0),
        Tilt::Down => (throw.angle, throw.momentum_angle[j], 1.0),
        Tilt::Straight => (0.0, 0.0, 0.0),
    };
    let rad = math::DEG2RAD * angle;
    d.vx = s * (math::cos(rad) * f64::from(speed)) as f32;
    d.vy = if sign == 0.0 {
        0.0
    } else {
        sign * (math::sin(rad) * f64::from(speed)) as f32
    };
    d.vz = throw.lift[0] - (charge - 1.0) * throw.lift[1];
    d.gravity = d.vz / (flight * 0.5);
    let (mx, my) = polar(momentum_angle, throw.weight);
    d.momentum[0] = s * mx * charge;
    d.momentum[1] = if sign == 0.0 {
        0.0
    } else {
        (sign * my) * charge
    };
    d.momentum[2] = throw.spin * charge;
    show_release(m, j, Release::High);
    if charge == 1.0 {
        spend_charge(m, j);
        let [angle, dx] = throw.wake[j];
        wake(m, j, angle, x + dx, y - 20.0, 0.0);
        release_spray(m, j, 0.0, 8, throw.mirrored_spray[j]);
    }
}

/// États `0x2a`/`0x2b`, les lancers courbes (haut-arrière, avant, A /
/// bas-arrière, avant, A en tenue) : lâchés à la 15e image, le disque tourne
/// en glissant (`état 2`) ; plus la charge est forte, plus il part en
/// biais, tourne lentement et va lentement.
pub fn curve_throw(m: &mut Match, j: usize, up: bool) {
    if shout_and_read(m, j, profile_of(m, j).throws.curve.cry) {
        return;
    }
    wind_up(m, j, 0xe, 17.5);
    m.players[j].substate += 1;
    if m.players[j].substate == 0xf {
        release_curve(m, j, up);
    }
    linger(m, j, if up { 0x19 } else { 0x18 }, 18.0);
    stand_after(m, j, 0x25);
    if up {
        get_hit_once(m, j);
    } else {
        get_hit(m, j);
    }
}

/// Le lâcher de la courbe. Le joueur 1 part du côté opposé de l'angle
/// (`180 −` le biais) avec la rotation inversée.
fn release_curve(m: &mut Match, j: usize, up: bool) {
    let throw = &profile_of(m, j).throws.curve;
    let shape = usize::from(!up);
    m.reset_disc_trail();
    mark_weak(m, j);
    let (x, y, charge) = (m.players[j].x, m.players[j].y, m.players[j].facing_scale);
    let s = side(j);
    let [hand_x, hand_y] = throw.hands[shape];
    let reversed = j == 1 && throw.p1_reversed[shape] && m.has(Flaw::CurveStart);
    let d = &mut m.disc;
    d.z = -10.0;
    let slant = throw.slant[0] - (charge - 1.0) * throw.slant[1];
    let turn = throw.turn.at(charge);
    d.x = x + hand_x * s;
    d.y = y + hand_y;
    (d.spin_angle, d.spin_rate) = match (j, up) {
        (0, _) if throw.inward => if up { (slant, -turn) } else { (-slant, turn) },
        (_, _) if throw.inward => if up { (180.0 - slant, turn) } else { (180.0 + slant, -turn) },
        (0, true) => (-slant, turn),
        (0, false) => (slant, -turn),
        (_, true) if throw.p1_up_past_half_turn => (180.0 + slant, -turn),
        (_, true) => (-(180.0 - slant), -turn),
        (_, false) => (180.0 - slant, turn),
    };
    d.state = 2;
    reset_settle(m, j, throw.resets_settle);
    let d = &mut m.disc;
    d.spin_speed = throw.spin_speed / charge;
    (d.vx, d.vy) = polar(d.spin_angle, d.spin_speed);
    if reversed {
        d.vx = -d.vx;
    }
    d.vz = 0.0;
    (d.momentum[0], d.momentum[1]) = polar(d.spin_angle, throw.weight * d.spin_rate);
    if j == 0 || throw.p1_mirrors_momentum[shape] {
        d.momentum[0] *= s;
    }
    d.field_58 = throw.weight;
    d.momentum[2] = throw.spin * charge;
    show_release(m, j, Release::Curve { up });
    if charge == 1.0 {
        let (angle, dx, dy) = (m.disc.spin_angle, m.disc.x, m.disc.y);
        m.fx_spawn(5, 0, angle, dx, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
        spend_charge(m, j);
        release_spray(m, j, 0.0, 8, throw.mirrored_spray[j]);
        let [angle, wx] = throw.wake[j];
        let wy = if up { -90.0 } else { 40.0 };
        wake(m, j, angle, x + wx, y + wy, 0.0);
    }
}

/// État `0x2d`, la relance A depuis le rattrapage : un tir qui monte
/// (`état 0xd`) lâché à la 11e image depuis la hauteur du joueur ; puis la
/// reprise du saut.
pub fn snap_throw(m: &mut Match, j: usize) {
    if shout_and_read(m, j, profile_of(m, j).throws.snap.cry) {
        return;
    }
    wind_up(m, j, 10, 10.0);
    if m.players[j].substate == 0xb {
        release_snap(m, j);
    }
    let open_from = profile_of(m, j).throws.snap.open_from;
    if open_from.is_some_and(|from| from <= m.players[j].substate) {
        get_hit(m, j);
    }
    m.players[j].substate += 1;
    let (state, substate) = profile_of(m, j).jump.resume;
    end_after(m, j, 0x17, state, substate);
    if open_from.is_none() {
        get_hit(m, j);
    }
}

fn release_snap(m: &mut Match, j: usize) {
    let throw = &profile_of(m, j).throws.snap;
    m.reset_disc_trail();
    mark_weak(m, j);
    let p = &m.players[j];
    let (x, y, z, charge) = (p.x, p.y, p.z, p.facing_scale);
    let s = side(j);
    let aim = tilt(m, j);
    let d = &mut m.disc;
    d.x = x + throw.hand[j] * s;
    d.y = y;
    d.z = z - throw.rise;
    d.state = 0xd;
    reset_settle(m, j, throw.resets_settle);
    let d = &mut m.disc;
    let (angle, sign) = match aim {
        Tilt::Up => (throw.angle, -1.0),
        Tilt::Down => (throw.angle, 1.0),
        Tilt::Straight => (0.0, 0.0),
    };
    let rad = math::DEG2RAD * angle;
    let (c, sn) = (math::cos(rad), math::sin(rad));
    let (speed, weight) = (f64::from(throw.speed), f64::from(throw.weight));
    d.vx = s * ((c * speed) as f32) / charge;
    d.vy = if sign == 0.0 {
        0.0
    } else {
        (sign * (sn * speed) as f32) / charge
    };
    d.vz = throw.drop / charge;
    d.momentum[0] = s * ((c * weight) as f32) * charge;
    d.momentum[1] = if sign == 0.0 {
        0.0
    } else {
        (sign * (sn * weight) as f32) * charge
    };
    d.momentum[2] = throw.spin * charge;
    show_release(m, j, Release::Snap(aim));
    if charge == throw.spray_at {
        spend_charge(m, j);
        let dz = m.disc.z;
        release_spray(m, j, dz, 8, throw.mirrored_spray[j]);
        let (angle, wx) = if j == 0 || (!throw.p1_mirrors_wake && m.has(Flaw::Flair)) {
            (35.0, (x - 20.0) - dz)
        } else {
            (145.0, x + 20.0 + dz)
        };
        wake(m, j, angle, wx, y - 40.0, dz);
    }
}

/// État `0x2e` (`0x26` chez la sorte 6), la relance B depuis le rattrapage :
/// un lob lâché à la 11e image, réglé pour retomber sur la cible au bout du temps de vol que
/// calcule `disc_shadow` ; le joueur ne peut pas être touché pendant le
/// lâcher (images 11 à 15).
pub fn snap_lob(m: &mut Match, j: usize) {
    read_throw(m, j);
    let substate = m.players[j].substate;
    if substate == 4 {
        m.sounds.push(profile_of(m, j).voices.sounds.lob[j]);
    }
    if substate == 0xb {
        let lob = &profile_of(m, j).throws.lob;
        m.reset_disc_trail();
        m.disc_trail_length = 10;
        m.disc_trail_step = 2;
        let p = &m.players[j];
        let (x, y, z) = (p.x, p.y, p.z);
        let d = &mut m.disc;
        d.x = x + lob.snap_hand * side(j);
        d.y = y;
        d.z = z;
        d.settle_timer = 0;
        d.state = 9;
        d.vz = lob.vz;
        d.gravity = lob.gravity;
        m.disc_shadow();
        let (tilt, reach) = lob_aim(m, j);
        m.disc.vy = lob_vy(tilt, lob.slope);
        let target = lob_target(m, j, reach);
        m.disc.vx = (target - m.disc.x) / m.fall_frames;
        m.disc.momentum = [0.0, 0.0, 15.0];
    }
    // Les sortes qui comptent l'image d'abord testent le sous-état suivant.
    let counts_first = profile_of(m, j).throws.lob.counts_first;
    if counts_first {
        m.players[j].substate += 1;
    }
    if !(0xb..=0xf).contains(&m.players[j].substate) {
        get_hit(m, j);
    }
    if !counts_first {
        m.players[j].substate += 1;
    }
    fall_after(m, j, 0x17);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::flaws::Flaws;
    use crate::engine::jet::players;
    use crate::input::Buttons;

    fn arena() -> Match {
        let mut m = Match::new(players(), crate::rng::Rng::new(1));
        m.court_top = 100.0;
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.court_bottom = 400.0;
        m.net_left = 300.0;
        m.net_right = 340.0;
        m.center_x = 320.0;
        m.players[0].x = 100.0;
        m.players[0].y = 250.0;
        m.players[1].x = 540.0;
        m.players[1].y = 250.0;
        m
    }

    #[test]
    fn le_lob_part_a_la_seizieme_image_vers_le_milieu_adverse() {
        let mut m = arena();
        m.players[0].state = 0x27;
        for _ in 0..0x11 {
            crate::engine::fighter::brain::control(&mut m, 0);
        }
        let d = &m.disc;
        assert_eq!(
            (d.state, d.x, d.y, d.z, d.vz),
            (9, 110.0, 240.0, -20.0, 9.0)
        );
        // Milieu entre le filet (340) et la ligne de but (623).
        assert!((d.vx - (481.5 - 100.0) / 55.0).abs() < 1e-5);
        assert_eq!(d.momentum, [0.0, 0.0, 15.0]);
    }

    #[test]
    fn le_lob_du_joueur_1_vise_le_milieu_du_camp_gauche() {
        let mut m = arena();
        m.players[1].state = 0x27;
        for _ in 0..0x11 {
            crate::engine::fighter::brain::control(&mut m, 1);
        }
        let d = &m.disc;
        assert_eq!((d.state, d.x), (9, 530.0));
        // Milieu entre la ligne de but (17) et le filet (300).
        assert!((d.vx - (158.5 - 540.0) / 55.0).abs() < 1e-5);
    }

    #[test]
    fn l_ordinateur_vise_le_lob_dans_sa_grille() {
        let mut m = arena();
        m.p1_cpu = true;
        m.ai_move = 6;
        assert_eq!(lob_aim(&m, 1), (Tilt::Down, Reach::Far));
        m.ai_move = 2;
        assert_eq!(lob_aim(&m, 1), (Tilt::Up, Reach::Near));
        assert_eq!(charged_aim(&m, 1), Aim::ForwardUp);
    }

    #[test]
    fn le_lancer_charge_crie_puis_glisse_au_sol() {
        let mut m = arena();
        m.players[0].state = 0x28;
        m.players[0].facing_scale = 2.2;
        let mut shouted = false;
        for _ in 0..40 {
            crate::engine::fighter::brain::control(&mut m, 0);
            if m.sounds.flush().contains(&0) {
                shouted = true;
            }
            if m.disc.state == 1 {
                break;
            }
        }
        assert!(shouted, "charge forte : le son 0");
        let d = &m.disc;
        assert_eq!((d.state, d.z, d.x), (1, -10.0, 145.0));
        assert!((d.vx - 20.0 / 2.2).abs() < 1e-4, "{}", d.vx);
        assert!((d.momentum[0] - 4.0 * 2.2).abs() < 1e-4);
        assert!((d.momentum[2] - 22.0).abs() < 1e-4);
    }

    #[test]
    fn le_lancer_charge_du_joueur_1_part_vers_la_gauche() {
        let mut m = arena();
        m.players[1].state = 0x28;
        m.players[1].facing_scale = 2.2;
        m.disc.settle_timer = 7;
        for _ in 0..40 {
            crate::engine::fighter::brain::control(&mut m, 1);
            if m.disc.state == 1 {
                break;
            }
        }
        let d = &m.disc;
        assert_eq!((d.state, d.x, d.settle_timer), (1, 495.0, 7));
        assert!((d.vx + 20.0 / 2.2).abs() < 1e-4, "{}", d.vx);
        assert!((d.momentum[0] + 4.0 * 2.2).abs() < 1e-4);
    }

    #[test]
    fn la_courbe_vers_le_haut_part_en_biais() {
        let mut m = arena();
        m.players[0].state = 0x2a;
        m.players[0].facing_scale = 1.5;
        for _ in 0..40 {
            crate::engine::fighter::brain::control(&mut m, 0);
            if m.disc.state == 2 {
                break;
            }
        }
        let d = &m.disc;
        assert_eq!(d.state, 2);
        assert!(
            (d.spin_angle + 10.0).abs() < 1e-5,
            "−20 × 0,5 : {}",
            d.spin_angle
        );
        assert!((d.spin_rate - 1.6).abs() < 1e-5);
        assert!((d.spin_speed - 17.0 / 1.5).abs() < 1e-5);
    }

    #[test]
    fn la_relance_b_regle_sa_portee_sur_le_temps_de_vol() {
        let mut m = arena();
        m.input[0] = Buttons {
            right: true,
            ..Buttons::default()
        };
        m.players[0].state = 0x2e;
        m.players[0].substate = 0xb;
        crate::engine::fighter::brain::control(&mut m, 0);
        let d = &m.disc;
        assert_eq!((d.state, d.vz), (9, 9.0));
        assert!(m.fall_frames > 0.0);
        assert!((d.vx - (623.0 - 140.0) / m.fall_frames).abs() < 1e-4);
    }

    #[test]
    fn la_relance_b_du_second_joueur_avance_son_anneau() {
        for (flaws, rings) in [(Flaws::NONE, [0, 1]), (Flaws::ALL, [1, 0])] {
            let mut m = arena();
            m.flaws = flaws;
            m.players[1].state = 0x2e;
            crate::engine::fighter::brain::control(&mut m, 1);
            assert_eq!(m.cmd_cursor[0], rings);
        }
    }
}
