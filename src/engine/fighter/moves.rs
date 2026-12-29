//! Les états communs qui ne lisent pas le disque : l'attente d'un coup trop
//! tôt (`0x62`, 99), le super (`0x46`, `0x47`) et les poses de fin de manche
//! (`200..0xca`).

use crate::engine::flaws::Flaw;
use super::hit::get_hit;
use super::resolve::{STRAY_OWNER, resolve_move_as};
use super::throws::linger;
use super::{SuperFlair, cpu_move, decide, fx, profile_of, side};
use crate::engine::math;
use crate::engine::{Match, supers};

/// Le cri d'un coup : `first`, puis l'une de `voices` au hasard.
pub fn shout(m: &mut Match, first: u32, voices: [u32; 2]) {
    m.sounds.push(first);
    let voice = if m.rand_mod(2) == 0 {
        voices[0]
    } else {
        voices[1]
    };
    m.sounds.push(voice);
}

/// La gerbe de 50 étincelles d'un lâcher, à `(x, y, z)` ; `mirrored` : le
/// joueur 1 la projette à l'envers.
pub fn spray(m: &mut Match, x: f32, y: f32, z: f32, color: [f32; 3], mirrored: bool) {
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        let speed = if mirrored { -speed } else { speed };
        m.fx_emit_a(x, y, z, color, speed, vz, angle);
    }
}

/// État `0x62`, l'attente d'un coup trop tôt : 16 images, puis la reprise.
pub fn whiff(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    let p = &mut m.players[j];
    p.substate += 1;
    if 0xf < p.substate {
        p.state = 10;
        p.substate = 0;
    }
    get_hit(m, j);
}

/// État 99, la même attente en saut : puis la reprise du saut.
pub fn jumping_whiff(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    let resume = profile_of(m, j).jump.resume;
    let p = &mut m.players[j];
    p.substate += 1;
    if 0xf < p.substate {
        (p.state, p.substate) = resume;
    }
    get_hit(m, j);
}

/// Les effets du départ d'un super, à la deuxième image : la partie et les
/// deux joueurs se figent dix images, une auréole et un cercle d'étincelles
/// entourent le joueur. `ground` : au sol, avec un éclat de plus. Le super
/// en l'air du joueur 1 trace ses six rayons avec les effets du joueur 0, sauf
/// si la sorte a les siens ([`super::Throws::p1_super_flair`]).
fn super_aura(m: &mut Match, j: usize, ground: bool) {
    m.sounds.push(0x12);
    m.mark_trail(j, 10);
    m.hitstop[0] += 10;
    m.hitstop[1] += 10;
    let p = &m.players[j];
    let (x, y, pz) = (p.x, p.y, p.z);
    let z = if ground { 0.0 } else { pz };
    let angle = m.rand_mod(360) as f32;
    m.overlay(0x7a, x, y, pz, angle, [0.0; 3]);
    fx(m, j, 0x16, 0, 50.0, x, y, z, 0.0, 1.0, 1.0, 0.5);
    fx(
        m,
        j,
        0x17,
        0,
        50.0,
        x,
        y,
        z,
        f32::from_bits(10),
        1.0,
        0.5,
        1.0,
    );
    if ground {
        let angle = m.rand_mod(360) as f32;
        fx(m, j, 0x13, 0, angle, x, y, 0.0, 0.0, 0.5, 0.5, 1.0);
    }
    let borrows = !ground && profile_of(m, j).throws.p1_super_flair == SuperFlair::Turned;
    let rays = if borrows { m.effects_owner(j) } else { j };
    for i in 0..6 {
        fx(
            m,
            rays,
            0x1a,
            0,
            i as f32 * 60.0,
            x,
            y + 200.0,
            z - 200.0,
            0.0,
            0.6,
            0.6,
            1.0,
        );
    }
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let reach = m.rand_mod(20) as f32 + 10.0;
        let rad = angle * math::DEG2RAD;
        let sx = ((math::cos(rad) * f64::from(reach)) as f32) * 18.0 + x;
        let sy = ((math::sin(rad) * f64::from(reach)) as f32) * 18.0 + y;
        m.fx_emit_b(sx, sy, z, [0.5, 0.5, 1.0], reach, angle + 180.0);
    }
}

/// États `0x46` (au sol, A en tenue) et `0x47` (en l'air, A au
/// rattrapage), le super : l'aura à la deuxième image, le cri à la
/// troisième, puis le lâcher à la onzième ([`supers`], ou les lâchers de
/// l'ordinateur [`ai`]).
pub fn super_throw(m: &mut Match, j: usize, ground: bool) {
    let profile = profile_of(m, j);
    if j == 0 && profile.throws.p0_super_strays && m.has(Flaw::ForeignRing) {
        resolve_move_as(m, 99999, j, STRAY_OWNER);
    } else {
        decide(m, 99999, j);
    }
    let substate = m.players[j].substate;
    if substate == 1 {
        super_aura(m, j, ground);
    } else if substate == 2 {
        if profile.voices.super_shout {
            shout(m, 2, profile.voices.shout);
        } else {
            m.sounds.push(2);
        }
    }
    let p = &mut m.players[j];
    if 2 < p.substate && p.substate < 10 {
        p.substate += 1;
    }
    if ground {
        p.substate += 1;
    }
    if m.players[j].substate == 0xb {
        let s = side(j);
        let cpu = cpu_move(m, j).is_some();
        let p = &m.players[j];
        let (x, y, z) = (p.x, p.y, p.z);
        // Le sens des éclats du lâcher.
        let flair = match j {
            0 => SuperFlair::Kept,
            _ if m.has(Flaw::Flair) => profile.throws.p1_super_flair,
            _ => SuperFlair::Mirrored,
        };
        if ground {
            let tag = if j == 0 { 1 } else { 0 };
            let (turn, way) = match flair {
                SuperFlair::Kept => (0.0, 1.0),
                SuperFlair::Shifted => (0.0, -1.0),
                SuperFlair::Turned | SuperFlair::Mirrored => (180.0, -1.0),
            };
            fx(
                m,
                j,
                3,
                tag,
                0.0,
                x + 70.0 * way,
                y - 20.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            );
            fx(
                m,
                j,
                0xd,
                0,
                turn,
                x - 20.0 * way,
                y + 10.0,
                0.0,
                0.0,
                0.2,
                0.4,
                1.0,
            );
            fx(m, j, 0x12, 0, turn, x, y, 0.0, 0.0, 1.0, 0.7, 0.4);
            m.disc.x = x + profile.throws.super_reach[j][0] * s;
            m.disc.y = y - profile.throws.super_rise;
            m.disc.z = -10.0;
            m.disc.settle_timer = 0;
            supers::launch_ground(m, j, cpu);
            m.players[j].facing_scale = profile.charge.spent;
            for _ in 0..50 {
                let angle = m.rand_mod(360) as f32;
                let vz = -((m.rand_mod(5) + 3) as f32);
                let speed = m.rand_mod(20) as f32;
                m.fx_emit_a(x, y, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
            }
        } else {
            m.disc.x = x + profile.throws.super_reach[j][1] * s;
            m.disc.y = y;
            m.disc.z = z - profile.throws.super_air_rise;
            m.disc.settle_timer = 0;
            supers::launch_air(m, j, cpu);
            m.players[j].facing_scale = profile.charge.spent;
            let dz = m.disc.z;
            spray(m, x, y, dz, [0.2, 0.4, 1.0], false);
            // Le recul de l'éclair suit la hauteur, du côté du joueur.
            let (angle, wx) = match flair {
                SuperFlair::Kept | SuperFlair::Shifted => (35.0, x - 20.0 - dz * s),
                SuperFlair::Turned => (145.0, x - 20.0 - dz),
                SuperFlair::Mirrored => (215.0, x + 20.0 + dz),
            };
            fx(
                m,
                j,
                0xd,
                0,
                angle,
                wx,
                y - 40.0,
                dz,
                0.0,
                0.2,
                0.4,
                1.0,
            );
        }
    }
    if ground {
        // Le super au sol se fige comme le lancer chargé.
        linger(m, j, profile.throws.super_linger_at, 20.0);
    }
    let p = &mut m.players[j];
    if ground {
        if 0x17 < p.substate {
            p.facing_scale = 1.0;
            p.state = 0;
            p.substate = 0;
        }
    } else {
        p.substate += 1;
        if 0x17 < p.substate {
            p.facing_scale = 1.0;
            p.state = 0xb;
            p.substate = 0xd;
        }
    }
}

/// États 200 (gagné), `0xc9` (perdu) et `0xca` (victoire du match) : la pose
/// tient (10 000 images), avec sa voix pour la victoire.
pub fn pose(m: &mut Match, j: usize) -> bool {
    pose_with(m, j, |_, _| {})
}

/// [`pose`], avec `settle` passé juste après la lecture des entrées (la
/// sorte 4 y perd sa charge).
pub fn pose_with(m: &mut Match, j: usize, settle: impl FnOnce(&mut Match, usize)) -> bool {
    m.players[j].field_6b = true;
    decide(m, 99999, j);
    settle(m, j);
    let profile = profile_of(m, j);
    let p = &m.players[j];
    let (x, y, state, substate) = (p.x, p.y, p.state, p.substate);
    if state == 200
        && let Some(flash) = &profile.pose
        && substate == flash.win_flash_at
    {
        let [angle, dx] = flash.win_flash[j];
        fx(
            m,
            j,
            0xd,
            0,
            angle,
            x + dx,
            y - 10.0,
            0.0,
            0.0,
            0.4,
            0.4,
            0.4,
        );
    }
    if state == 0xca && substate == 0x1e {
        let [first, second] = profile.voices.victory;
        let voice = if m.rand_mod(2) == 0 { first } else { second };
        m.sounds.push(voice);
    }
    hold_pose(m, j)
}

/// La pose tenue une image de plus ; rend vrai à la fin, où le cerveau
/// s'arrête.
pub(crate) fn hold_pose(m: &mut Match, j: usize) -> bool {
    let p = &mut m.players[j];
    p.substate += 1;
    if 9999 < p.substate {
        p.state = 10;
        p.substate = 0;
        return true;
    }
    false
}
