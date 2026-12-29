//! `resolve_move` (pour jet, `FUN_00548ee0` pour le joueur 0, `FUN_00560930`
//! pour le joueur 1) : la lecture des entrées d'un joueur humain. Elle range
//! l'image dans l'anneau des commandes, puis, selon le `mode` que lui passe
//! l'état courant, cherche les commandes de ce mode et pose l'état, la
//! vitesse et la charge qui en découlent.
//!
//! Les commandes des coups spéciaux, propres à chaque sorte
//! ([`super::Moves::commands`]), sont cherchées les premières ; puis celles
//! du tronc commun, par tranche de mode : `< 10` l'état prêt (coups, puis
//! marche), `< 0x15` le rattrapage, `< 0x1f` la tenue du disque, `< 0x29` le
//! saut, `< 0x33` l'entrée en tenue (la ruée), puis le plongeon dirigé
//! ([`super::Resolve::steer_modes`]) ; au-delà (99999…), l'anneau seul.

use super::{
    CMD_A, CMD_B, CMD_C, CMD_CURVE_DOWN, CMD_CURVE_UP, Charge, Profile, back, forward, profile_of,
    side,
};
use crate::engine::Match;
use crate::engine::math::{self, polar};
use crate::engine::player::Player;
use crate::input::Buttons;

/// Ce que la charge gagne par image d'avance de la commande.
const CHARGE_STEP: f32 = 0.02;
/// L'angle « aucun » du plongeon dirigé.
const NO_ANGLE: f32 = 999.0;
/// L'`owner` de l'exemplaire de la sorte 9 (`FUN_007f2170`), que le cerveau
/// du joueur 0 de la sorte 6 appelle pendant son super : un anneau à part, où
/// rien n'est cherché ([`super::Throws::p0_super_strays`]).
pub const STRAY_OWNER: usize = 2;
/// La fenêtre de B qui ouvre le plané.
const GLIDE_WINDOW: i32 = 4;

/// `resolve_move(mode, j)` : l'exemplaire du joueur `j`.
pub fn resolve_move(m: &mut Match, mode: i32, j: usize) {
    resolve_move_as(m, mode, j, j);
}

/// L'exemplaire de `resolve_move` écrit pour le joueur `owner`, appliqué au
/// joueur `j` : `owner` fixe l'anneau courant, le miroir et les écarts du jeu
/// entre ses deux exemplaires ; `j`, le bloc joueur et ses entrées. Ils ne
/// diffèrent que dans certains lancers, où le jeu appelle pour le joueur 1
/// l'exemplaire du joueur 0 ([`super::P1Strays`]), et dans le super d'une
/// sorte, où il appelle celui de la sorte 9 ([`STRAY_OWNER`]).
pub fn resolve_move_as(m: &mut Match, mode: i32, j: usize, owner: usize) {
    let profile = profile_of(m, j);
    let input = m.input[j];
    let cursor = m.cursor(j, owner);
    m.players[j].record(&input, cursor);
    let recognised = if let Some(clears) = (profile.moves.commands)(m, mode, j, owner, &input) {
        clears
    } else if mode < 10 {
        ready(m, j, owner, &input)
    } else if mode < 0x15 {
        catching(m, j, owner, &input)
    } else if mode < 0x1f {
        holding(m, j, owner, &input)
    } else if mode < 0x29 {
        mode == 0x20 && glide(m, j, owner)
    } else if mode < 0x33 {
        entering_hold(m, j, owner, &input);
        false
    } else if profile.resolve.steer_modes.contains(&mode) {
        steering(m, j, owner)
    } else {
        false
    };
    m.advance_cursor(j, owner);
    if recognised {
        m.players[j].clear_buttons();
    }
}

/// Un coup spécial payé sur la jauge (`anim_phase`) : vrai, et la jauge
/// entamée de `cost`, si elle suffit.
pub fn pay(p: &mut Player, cost: f32) -> bool {
    if p.anim_phase < cost {
        false
    } else {
        p.anim_phase -= cost;
        true
    }
}

/// Un coup spécial payé `cost` de jauge part dans l'état `state`, la traînée
/// du disque coupée ; sans assez de jauge, le joueur relance ou lâche le
/// disque (`fallback`) à pleine charge. Rend vrai si le coup part.
pub fn paid_strike(m: &mut Match, j: usize, cost: f32, state: i32, fallback: i32) -> bool {
    let max_charge = profile_of(m, j).charge.max;
    let p = &mut m.players[j];
    p.substate = 0;
    if !pay(p, cost) {
        p.facing_scale = max_charge;
        p.state = fallback;
        return false;
    }
    p.state = state;
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    true
}

/// Mode `< 10`, l'état prêt : le saut (B), le plongeon (A), puis la marche.
fn ready(m: &mut Match, j: usize, owner: usize, input: &Buttons) -> bool {
    let resolve = &profile_of(m, j).resolve;
    let cursor = m.cursor(j, owner);
    let p = &mut m.players[j];
    if p.scan(CMD_B, cursor).is_some() {
        // Le saut : l'état et l'angle selon la direction tenue ; `speed` est
        // l'élan vertical, sur place puis en avançant.
        let (state, angle) = match (input.left, input.right, input.up, input.down) {
            (false, false, false, false) => {
                p.substate = 0;
                p.state = 0xb;
                p.speed = resolve.jump_lift[0];
                p.vx = 0.0;
                p.vy = 0.0;
                return true;
            }
            (false, false, false, true) => (0xf, 90.0),
            (false, false, true, _) => (0xe, 270.0),
            (false, true, false, false) => (0xd, 0.0),
            (false, true, false, true) => (0x13, 45.0),
            (false, true, true, _) => (0x11, 315.0),
            (true, _, false, false) => (0xc, 180.0),
            (true, _, false, true) => (0x12, 135.0),
            (true, _, true, _) => (0x10, 225.0),
        };
        p.substate = 0;
        p.state = state;
        p.speed = resolve.jump_lift[1];
        (p.vx, p.vy) = polar(angle, resolve.jump_speed);
        return true;
    }
    if p.scan(CMD_A, cursor).is_some() {
        // Le plongeon ; A sans direction (`0x32`) garde l'angle précédent.
        match (input.left, input.right, input.up, input.down) {
            (false, false, false, false) => p.state = 0x32,
            (false, false, false, true) => (p.state, p.knock_x) = (0x18, 90.0),
            (false, false, true, _) => (p.state, p.knock_x) = (0x17, 270.0),
            (false, true, false, false) => (p.state, p.knock_x) = (0x16, 0.0),
            (false, true, false, true) => (p.state, p.knock_x) = (0x1c, 45.0),
            (false, true, true, _) => (p.state, p.knock_x) = (0x1a, 315.0),
            (true, _, false, false) => (p.state, p.knock_x) = (0x15, 180.0),
            (true, _, false, true) => (p.state, p.knock_x) = (0x1b, 135.0),
            (true, _, true, _) => (p.state, p.knock_x) = (0x19, 225.0),
        }
        p.substate = 0;
        (p.vx, p.vy) = polar(p.knock_x, resolve.dive_speed);
        return true;
    }
    // La marche. Une diagonale qui prolonge l'une de ses deux directions
    // garde le sous-compteur (l'animation continue).
    let (state, angle, keeps): (i32, f32, [i32; 2]) =
        match (input.up, input.down, input.left, input.right) {
            (true, _, true, _) => (5, 225.0, [3, 1]),
            (true, _, false, true) => (6, 315.0, [3, 2]),
            (false, true, true, _) => (7, 135.0, [4, 1]),
            (false, true, false, true) => (8, 45.0, [4, 2]),
            (_, _, true, _) => (1, 180.0, [5, 7]),
            (_, _, false, true) => (2, 0.0, [6, 8]),
            (true, _, false, false) => (3, 270.0, [-1, -1]),
            (false, true, false, false) => (4, 90.0, [-1, -1]),
            (false, false, false, false) => {
                if resolve.stop_keeps_substate {
                    p.state = 0;
                    p.vx = 0.0;
                    p.vy = 0.0;
                } else if p.state != 0 {
                    p.substate = 0;
                    p.state = 0;
                    p.vx = 0.0;
                    p.vy = 0.0;
                }
                return false;
            }
        };
    if p.state != state {
        if !keeps.contains(&p.state) {
            p.substate = 0;
        }
        p.state = state;
        (p.vx, p.vy) = polar(angle, resolve.run_speed);
    }
    false
}

/// La charge prise d'une commande reconnue `depth` images plus tôt : plus la
/// commande est ancienne, plus la charge est forte (rien si `depth` vaut 0).
fn charge_from(facing_scale: &mut f32, depth: i32, charge: &Charge) {
    if depth != 0 {
        *facing_scale = depth as f32 * CHARGE_STEP + charge.base;
        if charge.max < *facing_scale {
            *facing_scale = charge.max;
        }
    }
}

/// Le super n'est lancé que sans direction tenue, avec un code de super d'au
/// moins 100 et une charge faible (A pressé tôt).
fn wants_super(profile: &Profile, super_code: i32, input: &Buttons, facing_scale: f32) -> bool {
    !(super_code < 100
        || input.right
        || input.left
        || input.up
        || input.down
        || profile.resolve.super_limit < facing_scale)
}

/// Le joueur qui relance aussitôt garde une part de l'élan du disque.
pub(crate) fn take_momentum(m: &mut Match, j: usize) {
    let resolve = &profile_of(m, j).resolve;
    let momentum = m.disc.momentum;
    let p = &mut m.players[j];
    if momentum[0] != 0.0 {
        p.vx -= momentum[0] * resolve.relaunch_keep;
    }
    if momentum[1] != 0.0 {
        p.vy += momentum[1] * resolve.relaunch_keep;
    }
    if momentum[2] != 0.0 {
        p.speed += resolve.relaunch_lift;
    }
}

/// Mode `< 0x15`, le rattrapage : B relance aussitôt (`0x2e`), A lance un
/// lancer (`0x2d`) ou le super en l'air (`0x47`).
fn catching(m: &mut Match, j: usize, owner: usize, input: &Buttons) -> bool {
    let profile = profile_of(m, j);
    let cursor = m.cursor(j, owner);
    if m.players[j].scan(CMD_B, cursor).is_some() {
        m.disc_trail_length = 0;
        m.disc_trail_step = 1;
        let p = &mut m.players[j];
        p.substate = 0;
        p.state = profile.throws.snap_lob_state();
        take_momentum(m, j);
        return true;
    }
    if let Some(found) = m.players[j].scan(CMD_A, cursor) {
        let p = &mut m.players[j];
        charge_from(&mut p.facing_scale, found.depth, &profile.charge);
        if p.facing_scale == 1.0 {
            p.anim_phase += 5.0;
        }
        m.disc_trail_length = 0;
        m.disc_trail_step = 1;
        let p = &m.players[j];
        if wants_super(profile, p.super_code, input, p.facing_scale) {
            m.players[j].substate = 0;
            m.players[j].state = 0x47;
            m.super_resets_disc_air(j);
            if m.disc.state == 0 {
                m.players[j].state = 0x2d;
            }
        } else {
            m.players[j].substate = 0;
            m.players[j].state = 0x2d;
        }
        take_momentum(m, j);
        return true;
    }
    false
}

/// Mode `< 0x1f`, la tenue : C lance (`0x28`, ou `0x29` arrière tenu ; avec
/// une jauge assez pleine, le coup spécial de la sorte), les lancers courbes
/// `0x2a`/`0x2b`, B le lancer de base `0x27`, A un lancer ou le super au sol
/// `0x46`.
fn holding(m: &mut Match, j: usize, owner: usize, input: &Buttons) -> bool {
    let profile = profile_of(m, j);
    let cursor = m.cursor(j, owner);
    if m.players[j].scan(CMD_C, cursor).is_some() {
        m.disc_trail_length = 0;
        m.disc_trail_step = 1;
        let p = &mut m.players[j];
        p.substate = 0;
        if pay(p, 30.0) {
            p.state = profile.resolve.hold_special;
            if let Some(scale) = profile.resolve.special_scale {
                p.facing_scale = scale[owner];
            }
        } else {
            p.facing_scale = profile.charge.max;
            p.state = if back(input, owner) { 0x29 } else { 0x28 };
        }
        return true;
    }
    for (block, state) in [(CMD_CURVE_UP, 0x2a), (CMD_CURVE_DOWN, 0x2b)] {
        if let Some(found) = m.players[j].scan(block, cursor) {
            let p = &mut m.players[j];
            charge_from(&mut p.facing_scale, found.button_depth, &profile.charge);
            let pays_first = owner == 1 && state == 0x2b && profile.resolve.p1_curve_pays_first;
            if pays_first && p.facing_scale == 1.0 {
                p.anim_phase += 5.0;
            }
            if profile.charge.base < p.facing_scale {
                p.facing_scale -= CHARGE_STEP;
            } else {
                p.facing_scale = 1.0;
            }
            if !pays_first && p.facing_scale == 1.0 {
                p.anim_phase += 5.0;
            }
            m.disc_trail_length = 0;
            m.disc_trail_step = 1;
            let p = &mut m.players[j];
            p.substate = 0;
            p.state = state;
            return true;
        }
    }
    if m.players[j].scan(CMD_B, cursor).is_some() {
        m.disc_trail_length = 0;
        m.disc_trail_step = 1;
        let p = &mut m.players[j];
        p.substate = 0;
        p.state = 0x27;
        return true;
    }
    if let Some(found) = m.players[j].scan(CMD_A, cursor) {
        let p = &mut m.players[j];
        charge_from(&mut p.facing_scale, found.depth, &profile.charge);
        if p.facing_scale == 1.0 {
            p.anim_phase += 5.0;
        }
        m.disc_trail_length = 0;
        m.disc_trail_step = 1;
        let p = &m.players[j];
        if wants_super(profile, p.super_code, input, p.facing_scale) {
            m.players[j].substate = 0;
            m.players[j].state = 0x46;
            m.super_resets_disc_ground(j);
            if m.disc.state == 0 {
                m.players[j].state = 0x28;
            }
        } else {
            m.players[j].substate = 0;
            m.players[j].state = if back(input, owner) {
                0x29
            } else if profile.throws.charged.apart && !forward(input, owner) && input.up {
                0x2e
            } else if profile.throws.charged.apart && !forward(input, owner) && input.down {
                0x2f
            } else {
                0x28
            };
        }
        return true;
    }
    false
}

/// Mode `0x20`, la fin du saut chez les sortes qui planent : B, dans les
/// quatre dernières images, ouvre le plané (`9`).
fn glide(m: &mut Match, j: usize, owner: usize) -> bool {
    let halts = profile_of(m, j).resolve.glide_halts[owner];
    let cursor = m.cursor(j, owner);
    let p = &mut m.players[j];
    if p.scan_within(CMD_B, cursor, GLIDE_WINDOW).is_none() {
        return false;
    }
    p.substate = 0;
    p.state = 9;
    p.speed = 0.0;
    if halts {
        p.vx = 0.0;
        p.vy = 0.0;
    }
    true
}

/// Mode `< 0x33`, l'entrée en tenue : l'avant tenu, la ruée (`0x3b`) depuis
/// sa propre ligne de but, avec secousse, arrêt sur image et une gerbe de
/// 50 étincelles bleues.
fn entering_hold(m: &mut Match, j: usize, owner: usize, input: &Buttons) {
    if forward(input, owner) {
        let sound = profile_of(m, j).voices.sounds.dash;
        dash(m, j, owner, sound);
    }
}

/// La ruée (`0x3b`) du joueur `j` depuis la ligne de but du côté `owner`, au
/// son `sound`.
pub(crate) fn dash(m: &mut Match, j: usize, owner: usize, sound: u32) {
    let speed = profile_of(m, j).resolve.dash_speed;
    m.sounds.push(sound);
    m.shake_b = 4;
    m.shake_on = true;
    m.shake_a = 6;
    let goal_line = if owner == 0 {
        m.court_left
    } else {
        m.court_right
    };
    let p = &mut m.players[j];
    p.x = goal_line;
    p.substate = 0;
    p.state = 0x3b;
    p.vx = speed * side(owner);
    p.vy = 0.0;
    p.speed = 0.0;
    p.knock_x = 0.5 * side(owner);
    p.knock_y = 0.0;
    p.knock_z = 20.0;
    m.freeze += 6;
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        let (x, y) = (m.players[j].x, m.players[j].y);
        m.fx_emit_a(x, y, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
    }
}

/// Le plongeon dirigé : B oriente le plongeon dans la direction de la
/// course, ramenée vers le point de chute prévu du disque s'il est dans le
/// cône de la sorte, sinon vers celui des deux bords du cône le plus proche
/// de lui.
fn steering(m: &mut Match, j: usize, owner: usize) -> bool {
    let cursor = m.cursor(j, owner);
    if m.players[j].scan(CMD_B, cursor).is_none() {
        return false;
    }
    steer_dive(m, j);
    true
}

/// Le saut qui sort du plongeon, orienté dans la direction de la course et
/// ramené vers le point de chute prévu du disque.
pub(crate) fn steer_dive(m: &mut Match, j: usize) {
    let resolve = &profile_of(m, j).resolve;
    {
        let p = &mut m.players[j];
        if p.vx < -1.0 {
            p.substate = 0;
            p.state = 0xc;
            if p.vy < -1.0 {
                (p.state, p.knock_x) = (0x10, 225.0);
            } else if 1.0 < p.vy {
                (p.state, p.knock_x) = (0x12, 135.0);
            } else {
                p.knock_x = 180.0;
            }
        } else if 1.0 < p.vx {
            p.substate = 0;
            p.state = 0xd;
            if p.vy < -1.0 {
                (p.state, p.knock_x) = (0x11, 315.0);
            } else if 1.0 < p.vy {
                (p.state, p.knock_x) = (0x13, 45.0);
            } else {
                p.knock_x = 0.0;
            }
        } else if p.vy < -1.0 {
            p.substate = 0;
            p.state = 0xe;
            p.knock_x = 270.0;
        } else if 1.0 < p.vy {
            p.substate = 0;
            p.state = 0xf;
            p.knock_x = 90.0;
        }
    }
    let mut high = m.players[j].knock_x + resolve.steer_cone;
    let mut low = m.players[j].knock_x - resolve.steer_cone;
    m.predict_disc(6);
    let target = m.ai_target;
    let p = &mut m.players[j];
    p.knock_y = math::angle_to(p.x, p.y, target[0], target[1]);
    let to_disc = p.knock_y;
    if 360.0 < high || low < 0.0 {
        if 360.0 < high {
            high -= 360.0;
        }
        if low < 0.0 {
            low += 360.0;
        }
        p.knock_x = if (to_disc < low || 360.0 <= to_disc) && (to_disc < 0.0 || high < to_disc) {
            NO_ANGLE
        } else {
            to_disc
        };
    } else if to_disc < low || high <= to_disc {
        p.knock_x = NO_ANGLE;
    } else {
        p.knock_x = to_disc;
    }
    if p.knock_x == NO_ANGLE {
        let (dx, dy) = unit(to_disc);
        let (hx, hy) = unit(high);
        let (lx, ly) = unit(low);
        let to_high = math::distance(hx, hy, dx, dy).abs();
        let to_low = math::distance(lx, ly, dx, dy).abs();
        p.knock_x = if to_low <= to_high { low } else { high };
    }
    (p.vx, p.vy) = polar(p.knock_x, resolve.steer_speed);
    // Le jeu pose déjà cet élan en tête, dans les deux premières branches ;
    // il n'est lu qu'ici.
    p.speed = resolve.steer_lift;
    let (x, y, z) = (p.x, p.y, p.z);
    m.fx_emit(0xf, 0, 20.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
}

/// Le point du cercle unité à l'angle `angle` (degrés), comme le jeu le
/// calcule pour comparer deux directions.
fn unit(angle: f32) -> (f32, f32) {
    let rad = angle * math::DEG2RAD;
    (math::cos(rad) as f32, math::sin(rad) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::jet::players;

    fn arena() -> Match {
        let mut m = Match::new(players(), crate::rng::Rng::new(1));
        m.court_top = 100.0;
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.court_bottom = 400.0;
        m.center_x = 320.0;
        m
    }

    fn press(m: &mut Match, mode: i32, b: Buttons) {
        m.input[0] = b;
        resolve_move(m, mode, 0);
    }

    #[test]
    fn la_marche_normale_est_a_la_vitesse_5() {
        let mut m = arena();
        press(
            &mut m,
            0,
            Buttons {
                right: true,
                ..Buttons::default()
            },
        );
        let p = &m.players[0];
        assert_eq!(p.state, 2);
        assert!((p.vx - 5.0).abs() < 1e-4 && p.vy.abs() < 1e-6);
        press(&mut m, 0, Buttons::default());
        assert_eq!(m.players[0].state, 0, "relâché : l'état prêt");
    }

    #[test]
    fn une_diagonale_prolonge_l_animation() {
        let mut m = arena();
        press(
            &mut m,
            0,
            Buttons {
                right: true,
                ..Buttons::default()
            },
        );
        m.players[0].substate = 7;
        press(
            &mut m,
            0,
            Buttons {
                right: true,
                down: true,
                ..Buttons::default()
            },
        );
        assert_eq!(m.players[0].state, 8);
        assert_eq!(
            m.players[0].substate, 7,
            "droite → bas-droite : l'animation continue"
        );
        press(
            &mut m,
            0,
            Buttons {
                left: true,
                ..Buttons::default()
            },
        );
        assert_eq!(m.players[0].substate, 0, "demi-tour : elle repart");
    }

    #[test]
    fn b_saute() {
        let mut m = arena();
        press(
            &mut m,
            0,
            Buttons {
                b: true,
                up: true,
                ..Buttons::default()
            },
        );
        let p = &m.players[0];
        assert_eq!(p.state, 0xe);
        assert_eq!(p.speed, 11.5);
        assert!((p.vy + 3.0).abs() < 1e-3, "vers le haut à 3 : {}", p.vy);
        assert_eq!(p.ring_btn, [0; 60], "la commande reconnue est effacée");
    }

    #[test]
    fn a_plonge_a_22() {
        let mut m = arena();
        press(
            &mut m,
            0,
            Buttons {
                a: true,
                left: true,
                ..Buttons::default()
            },
        );
        let p = &m.players[0];
        assert_eq!((p.state, p.knock_x), (0x15, 180.0));
        assert!((p.vx + 22.0).abs() < 1e-3);
    }

    #[test]
    fn en_tenue_c_lance_et_b_fait_le_lancer_de_base() {
        let mut m = arena();
        press(
            &mut m,
            0x1e,
            Buttons {
                c: true,
                ..Buttons::default()
            },
        );
        assert_eq!((m.players[0].state, m.players[0].facing_scale), (0x28, 2.2));
        let mut m = arena();
        press(
            &mut m,
            0x1e,
            Buttons {
                b: true,
                ..Buttons::default()
            },
        );
        assert_eq!(m.players[0].state, 0x27);
    }

    #[test]
    fn le_lancer_courbe_prend_la_charge_de_son_bouton() {
        let mut m = arena();
        let frames = [
            Buttons {
                up: true,
                left: true,
                ..Buttons::default()
            },
            Buttons {
                right: true,
                ..Buttons::default()
            },
            Buttons {
                a: true,
                ..Buttons::default()
            },
        ];
        for f in frames {
            press(&mut m, 0x1e, f);
        }
        let p = &m.players[0];
        assert_eq!(p.state, 0x2a);
        assert_eq!(
            p.facing_scale, 1.0,
            "A sur l'image courante : pas de charge"
        );
        assert_eq!(p.anim_phase, 5.0);
    }

    #[test]
    fn la_ruee_part_de_la_ligne_de_but() {
        let mut m = arena();
        m.players[0].x = 200.0;
        press(
            &mut m,
            0x29,
            Buttons {
                right: true,
                ..Buttons::default()
            },
        );
        let p = &m.players[0];
        assert_eq!((p.state, p.x, p.vx), (0x3b, 17.0, 10.0));
        assert_eq!(m.freeze, 6);
        assert_eq!(m.particles_a.iter().count(), 50);
        assert_eq!(m.sounds.flush(), vec![4]);
    }

    #[test]
    fn chaque_joueur_a_son_anneau() {
        let mut m = arena();
        press(&mut m, 99999, Buttons::default());
        m.input[1] = Buttons::default();
        resolve_move(&mut m, 99999, 1);
        assert_eq!(m.cmd_cursor[0], [1, 1]);
    }

    #[test]
    fn la_ruee_du_joueur_1_part_de_la_ligne_de_but_droite() {
        let mut m = arena();
        m.input[1] = Buttons {
            left: true,
            ..Buttons::default()
        };
        resolve_move(&mut m, 0x29, 1);
        let p = &m.players[1];
        assert_eq!((p.state, p.x, p.vx, p.knock_x), (0x3b, 623.0, -10.0, -0.5));
    }

    #[test]
    fn au_joueur_1_le_coup_c_efface_l_anneau() {
        let mut m = arena();
        m.input[1] = Buttons {
            c: true,
            ..Buttons::default()
        };
        resolve_move(&mut m, 0, 1);
        assert_eq!(m.players[1].state, 0x62);
        assert_eq!(m.players[1].ring_btn, [0; 60]);
        press(
            &mut m,
            0,
            Buttons {
                c: true,
                ..Buttons::default()
            },
        );
        assert_eq!(m.players[0].ring_btn[0], 0x60, "le joueur 0 le garde");
    }

    #[test]
    fn le_plongeon_dirige_vise_le_disque_dans_son_cone() {
        let mut m = arena();
        m.players[0].x = 200.0;
        m.players[0].y = 250.0;
        m.players[0].vx = 5.0;
        // Disque posé un peu en dessous à droite : 20 degrés environ.
        m.disc.x = 300.0;
        m.disc.y = 286.0;
        press(
            &mut m,
            0x3c,
            Buttons {
                b: true,
                ..Buttons::default()
            },
        );
        let p = &m.players[0];
        assert_eq!(p.state, 0xd);
        let expected = math::angle_to(200.0, 250.0, 300.0, 286.0);
        assert_eq!(
            p.knock_x, expected,
            "dans le cône de ±30 : droit sur le disque"
        );
        // Disque à la verticale : hors du cône, on prend le bord le plus proche.
        let mut m = arena();
        m.players[0].x = 200.0;
        m.players[0].y = 250.0;
        m.players[0].vx = 5.0;
        m.disc.x = 200.0;
        m.disc.y = 350.0;
        press(
            &mut m,
            0x3c,
            Buttons {
                b: true,
                ..Buttons::default()
            },
        );
        assert_eq!(m.players[0].knock_x, 30.0);
    }
}
