//! Ce qui suit un rattrapage (états `0x30..0x3d`) : la poussée du disque
//! reçu, la tenue et sa charge, la parade, la ruée, et la projection.

use crate::engine::flaws::Flaw;
use super::hit::{get_hit, get_hit_once};
use super::physics::skid_marks;
use super::{Charge, ParrySpray, cpu_move, decide, fx, profile_of};
use crate::engine::{Match, collide_box};

/// Le joueur passe en tenue (`0x33`), immobile, le disque tenu.
fn settle_into_hold(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.knock_x = 0.0;
    p.knock_y = 0.0;
    p.knock_z = 0.0;
    p.vx = 0.0;
    p.vy = 0.0;
    p.speed = 0.0;
    p.state = 0x33;
    p.substate = 0;
    m.disc.state = 6;
    m.disc.settle_timer = 0;
}

/// Repoussé derrière sa propre ligne de but (sa boîte de portée la dépasse
/// de [`super::Receive::goal_slack`]), le joueur est projeté (`0x3c`) à
/// l'envers de l'élan du disque, qui est posé dans ce but (`x = 0` à gauche,
/// `640` à droite).
fn pushed_behind_goal(m: &Match, j: usize) -> bool {
    let slack = profile_of(m, j).receive.goal_slack;
    let reach = &m.players[j].reach_box;
    if j == 0 {
        (reach[0] as f32) < m.court_left - slack
    } else {
        m.court_right + slack < reach[2] as f32
    }
}

fn thrown_back(m: &mut Match, j: usize, can_dash: bool) {
    let momentum = m.disc.momentum;
    let p = &mut m.players[j];
    p.vx = 0.0;
    p.vy = 0.0;
    p.speed = 0.0;
    p.state = 0x3c;
    p.substate = 0;
    p.knock_x = -momentum[0];
    p.knock_y = momentum[1];
    p.knock_z = if momentum[2] == 0.0 {
        0.0
    } else {
        momentum[2] * 0.5
    };
    m.freeze += 10;
    m.disc.x = [0.0, 640.0][j];
    if j == 1 && profile_of(m, j).receive.p1_goal_rescales[usize::from(can_dash)] {
        m.players[j].facing_scale = 1.0;
    }
}

/// État `0x30` (et les réceptions de plongeon `0x37..0x3a`, qui laissent
/// des traces de pas chez certaines sortes) : la poussée dure tant que
/// `knock_z`, que la physique décompte, reste positif.
/// `can_dash` : en reculant derrière sa ligne, le joueur peut encore partir
/// en ruée (l'avant tenu) au lieu d'être projeté.
pub fn pushed(m: &mut Match, j: usize, can_dash: bool) {
    decide(m, 99999, j);
    let profile = profile_of(m, j);
    if let (true, Some(skid)) = (can_dash, profile.receive.reception_skid) {
        skid_marks(m, j, skid);
    }
    m.players[j].substate += 1;
    if m.players[j].knock_z <= 0.0 {
        settle_into_hold(m, j);
    }
    check_goal_line(m, j, can_dash);
}

/// États `0x31`, `0x34` : la poussée dure tant que le sous-compteur, que la
/// physique décompte, reste positif.
pub fn sliding(m: &mut Match, j: usize, can_dash: bool) {
    let reads_last = can_dash && profile_of(m, j).receive.slide_reads_last;
    if !reads_last {
        decide(m, 99999, j);
    }
    if m.players[j].substate < 1 {
        settle_into_hold(m, j);
        if can_dash && profile_of(m, j).receive.slide_unscales[j] {
            m.players[j].facing_scale = 1.0;
        }
    }
    check_goal_line(m, j, can_dash);
    if reads_last && m.players[j].state != 0x3b {
        decide(m, 99999, j);
    }
}

/// Repoussé derrière sa ligne de but, le joueur est projeté, sauf s'il part
/// en ruée (`can_dash`). Rend vrai s'il est projeté.
pub fn check_goal_line(m: &mut Match, j: usize, can_dash: bool) -> bool {
    if !pushed_behind_goal(m, j) {
        return false;
    }
    if can_dash {
        decide(m, 0x29, j);
        if m.players[j].state == 0x3b {
            return false;
        }
    }
    thrown_back(m, j, can_dash);
    true
}

/// État `0x35`, la fin de la parade : immobile jusqu'à ce que le
/// sous-compteur, décompté par la physique, s'épuise, puis l'état prêt.
pub fn parried(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    let p = &mut m.players[j];
    if p.substate < 1 {
        p.knock_x = 0.0;
        p.knock_y = 0.0;
        p.knock_z = 0.0;
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
        p.state = 0;
        p.substate = 0;
    }
}

/// L'échelle de la pose qui suit un rattrapage : 1 les premières images, la
/// charge de base au sous-état où elle part ([`Charge::starts`]), puis `+step`
/// par image jusqu'au maximum.
fn grow_pose(facing_scale: &mut f32, substate: i32, step: f32, charge: &Charge) {
    if substate < charge.starts {
        *facing_scale = 1.0;
    } else if substate == charge.starts {
        *facing_scale = charge.base;
    } else if *facing_scale < charge.max {
        *facing_scale += step;
        if charge.max < *facing_scale {
            *facing_scale = charge.max;
        }
    }
}

/// État `0x33`, la tenue : la charge monte, les commandes de la tenue sont
/// lues ([`resolve_move`](super::resolve::resolve_move) mode `0x1e`) ; au bout de 80 images, le disque
/// part tout seul (lancer chargé `0x28`).
pub fn holding(m: &mut Match, j: usize) {
    if m.players[j].substate == 0 {
        let p = &m.players[j];
        let (x, y, z) = (p.x, p.y, p.z);
        fx(
            m,
            j,
            0xf,
            0,
            10.0,
            x,
            y,
            z,
            f32::from_bits(10),
            1.0,
            0.8,
            0.6,
        );
    }
    let charge = &profile_of(m, j).charge;
    let p = &mut m.players[j];
    grow_pose(&mut p.facing_scale, p.substate, 0.02, charge);
    decide(m, 0x1e, j);
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x4f < p.substate {
        p.state = 0x28;
        p.substate = 0;
        m.disc_trail_length = 0;
        m.disc_trail_step = 1;
    }
}

/// État `0x36`, la pose du rattrapage en l'air : l'échelle enfle
/// deux fois plus vite qu'en tenue ; dès la troisième image, les commandes
/// du rattrapage sont lues ([`resolve_move`](super::resolve::resolve_move) mode 10).
pub fn catch_pose(m: &mut Match, j: usize) {
    let charge = &profile_of(m, j).charge;
    let p = &mut m.players[j];
    grow_pose(&mut p.facing_scale, p.substate, 0.04, charge);
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    let p = &mut m.players[j];
    p.substate += 1;
    if 1 < p.substate {
        decide(m, 10, j);
    }
}

/// État `0x3b`, la ruée : 18 images, puis la tenue. Le cerveau ordinateur
/// n'y consulte pas l'IA.
pub fn dashing(m: &mut Match, j: usize) {
    if cpu_move(m, j).is_none() || !profile_of(m, j).receive.cpu_dashes_blind {
        decide(m, 99999, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x11 < p.substate {
        p.knock_x = 0.0;
        p.knock_y = 0.0;
        p.knock_z = 0.0;
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
        p.state = 0x33;
        p.substate = 0;
    }
}

/// États `0x3c` (projeté) et `0x3d` (au sol) : la physique mène la
/// trajectoire ; ici, le cri, et les coups reçus (après 10 images en `0x3c`).
pub fn knocked(m: &mut Match, j: usize, grounded: bool) {
    decide(m, 99999, j);
    let receive = &profile_of(m, j).receive;
    if !grounded || receive.grounded_trail[j] {
        m.mark_trail(j, 10);
    }
    let substate = m.players[j].substate;
    if !grounded && substate == 1 {
        m.sounds.push(profile_of(m, j).voices.knocked);
    }
    if grounded || 9 < substate {
        get_hit(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if let (false, Some([last, back])) = (grounded, receive.knocked_loop)
        && last < p.substate
    {
        p.substate = back;
    }
}

/// État `0x32`, la parade (A sans direction) : une boîte autour du joueur
/// renvoie le disque pendant quelques images ; aux autres, il peut être
/// touché ; à la fin, l'état prêt ([`super::Parry`]).
pub fn parrying(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    let profile = profile_of(m, j);
    let parry = &profile.receive.parry;
    let p = &mut m.players[j];
    p.substate += 1;
    if parry.last < p.substate {
        p.state = 0;
    }
    if !parry.hit_silences {
        parry_cry(m, j);
    }
    let p = &mut m.players[j];
    if (parry.opens..parry.closes).contains(&p.substate) {
        p.catch_box = parry.catch_box.at(p.x, p.y);
    } else {
        get_hit_once(m, j);
    }
    if parry.hit_silences {
        parry_cry(m, j);
    }
    let p = &m.players[j];
    if !m.disc.field_5f && collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, 30.0) {
        deflect(m, j, 1.5, parry.spray[j], true);
    }
}

/// Le cri de la parade, à sa deuxième image.
fn parry_cry(m: &mut Match, j: usize) {
    if m.players[j].substate == 2 {
        for &voice in profile_of(m, j).voices.parry[j] {
            m.sounds.push(voice);
        }
    }
}

/// Le disque renvoyé par la parade : le joueur recule (`0x35`), poussé par
/// la quantité de mouvement du disque, et le compteur d'animation prend
/// `anim_rate` par unité de vitesse du disque ; la gerbe part selon `spray`.
/// Le disque repart renvoyé
/// (`0x14` ou `0x15`), sauf, si `stills_kind5`, celui du super de la sorte 5,
/// qui s'immobilise. C'est aussi le début du plongeon des sortes 3 et 6.
pub(crate) fn deflect(m: &mut Match, j: usize, anim_rate: f32, spray: ParrySpray, stills_kind5: bool) {
    let parry = &profile_of(m, j).receive.parry;
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    let angle = m.rand_mod(360) as f32;
    let smoke_dy = if j == 0 { 20.0 } else { parry.p1_smoke_dy };
    m.overlay(0x77, dx, dy + dz + smoke_dy, 0.0, angle, [0.0; 3]);
    m.sounds.push(8);
    m.players[j].substate = 0;
    m.players[j].state = 0x35;
    m.freeze += 5;
    m.shake_b = 0xf;
    m.shake_on = true;
    m.shake_a = 4;
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let (dx, way) = match spray {
        ParrySpray::Right => (60.0, 1.0),
        ParrySpray::Left => (-60.0, 1.0),
        ParrySpray::LeftReversed => (-60.0, -1.0),
    };
    for _ in 0..40 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 5) as f32);
        let speed = m.rand_mod(10) as f32 * way;
        m.fx_emit_a(x + dx, y, 0.0, [0.4, 0.8, 1.0], speed, vz, angle);
    }
    // Les éclats du joueur 1 partent en miroir, si la sorte les retourne ; la
    // gerbe et le halo restent du même côté.
    let (turn, s) = if j == 1 && (parry.p1_turned || !m.has(Flaw::Flair)) { (180.0, -1.0) } else { (0.0, 1.0) };
    let halo = if j == 1 && parry.p1_halo_varies && m.rand_mod(2) != 0 {
        0x16
    } else {
        0x15
    };
    fx(
        m,
        j,
        halo,
        0,
        parry.halo[j],
        x,
        y - 30.0,
        0.0,
        0.0,
        1.0,
        0.6,
        0.2,
    );
    fx(m, j, 7, 0, turn, x, y - 30.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let glows = if parry.p1_glows_stay && m.has(Flaw::Flair) { 1.0 } else { s };
    for _ in 0..8 {
        let angle = m.rand_mod(360) as f32;
        fx(
            m,
            j,
            8,
            0,
            angle,
            x + 10.0 * glows,
            y - 25.0,
            0.0,
            0.0,
            0.5,
            1.0,
            0.3,
        );
    }
    for (angle, dy) in parry.bolts[j] {
        fx(m, j, 10, 0, angle, x, y + dy, 0.0, 0.0, 1.0, 0.4, 0.2);
    }
    let (turn, s) = if parry.p1_flash_stays && m.has(Flaw::Flair) { (0.0, 1.0) } else { (turn, s) };
    fx(m, j, 0xb, 0, turn, x + 50.0 * s, y - 10.0, 0.0, 0.0, 0.2, 0.2, 1.0);
    for _ in 0..20 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(10) as f32 + 2.0;
        m.fx_emit_b(x, y, z, [0.1, 0.5, 1.0], speed, angle);
    }
    let d = &mut m.disc;
    if d.vx < 0.0 {
        d.vx = -d.vx;
    }
    if d.vy < 0.0 {
        d.vy = -d.vy;
    }
    let momentum = d.momentum;
    let p = &mut m.players[j];
    p.anim_phase += (d.vx + d.vy) * anim_rate;
    (p.knock_x, p.knock_y, p.knock_z) = (momentum[0], momentum[1], momentum[2]);
    let mut n = p.substate;
    for axis in momentum {
        if 0.0 < axis {
            n += axis as i32;
        } else {
            n -= axis as i32;
        }
    }
    p.substate = (n as f32 * 0.3) as i32;
    if p.substate == 0 {
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
    } else {
        let n = p.substate as f32;
        p.vx = momentum[0] / n;
        p.vy = momentum[1] / n;
        p.speed = momentum[2] / n;
    }
    if stills_kind5
        && (m.disc.state == 0x85 || (m.disc.state == 0x86 && m.disc.spin_speed <= 100.0))
    {
        // Le super de la sorte 5 : le disque s'immobilise devant le joueur.
        let d = &mut m.disc;
        d.state = 0x86;
        d.settle_timer = 0;
        d.vx = 0.0;
        d.vy = 0.0;
        d.z = -10.0;
        d.spin_angle = if j == 0 { -10.0 } else { 10.0 };
        return;
    }
    let r = m.rand_mod(parry.scatter) as f32;
    let d = &mut m.disc;
    d.vx = -((r * 0.01) * d.momentum[0]);
    d.momentum[0] = -d.momentum[0];
    let r = m.rand_mod(parry.scatter) as f32;
    let d = &mut m.disc;
    d.vy = (r * 0.01) * d.momentum[1];
    d.vz = d.momentum[2] * parry.lift;
    d.momentum[2] *= parry.decay;
    let mut force = 1.0;
    for axis in d.momentum {
        if 0.0 < axis {
            force += axis;
        } else {
            force -= axis;
        }
    }
    d.state = if force < 25.0 { 0x14 } else { 0x15 };
    m.players[j].facing_scale = 1.0;
    d.momentum[0] *= parry.decay;
    d.momentum[1] *= parry.decay;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fighter::brain::control;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.court_top = 100.0;
        m.court_bottom = 400.0;
        m.players[0].x = 100.0;
        m.players[0].y = 250.0;
        m
    }

    #[test]
    fn la_tenue_charge_puis_lance_seule_au_bout_de_80_images() {
        let mut m = arena();
        m.players[0].state = 0x33;
        control(&mut m, 0);
        control(&mut m, 0);
        control(&mut m, 0);
        assert_eq!(m.players[0].facing_scale, 1.55);
        for _ in 0..80 {
            control(&mut m, 0);
            if m.players[0].state != 0x33 {
                break;
            }
        }
        assert_eq!(m.players[0].state, 0x28);
        assert_eq!(m.players[0].facing_scale, 2.2);
    }

    #[test]
    fn la_glissade_0x34_de_jet_remet_l_echelle_du_joueur_1_seul() {
        let mut m = arena();
        m.players[1].x = 500.0;
        m.players[1].y = 250.0;
        for j in 0..2 {
            let p = &mut m.players[j];
            p.state = 0x34;
            p.substate = 0;
            p.facing_scale = 1.6;
            control(&mut m, j);
        }
        assert_eq!(m.players[0].state, 0x33);
        assert_eq!(m.players[1].state, 0x33);
        assert_eq!(m.players[0].facing_scale, 1.6);
        assert_eq!(m.players[1].facing_scale, 1.0);
    }

    #[test]
    fn repousse_derriere_sa_ligne_il_offre_le_but() {
        let mut m = arena();
        m.players[0].state = 0x34;
        m.players[0].substate = 5;
        m.players[0].x = 30.0;
        m.disc.momentum = [-8.0, 0.0, 4.0];
        control(&mut m, 0);
        let p = &m.players[0];
        assert_eq!((p.state, p.knock_x, p.knock_z), (0x3c, 8.0, 2.0));
        assert_eq!((m.disc.x, m.freeze), (0.0, 10));
    }

    #[test]
    fn la_parade_renvoie_le_disque() {
        let mut m = arena();
        m.players[0].state = 0x32;
        m.disc.x = 130.0;
        m.disc.y = 250.0;
        m.disc.hitbox = [112, 232, 148, 268];
        m.disc.vx = -10.0;
        m.disc.momentum = [-10.0, 0.0, 5.0];
        control(&mut m, 0);
        let p = &m.players[0];
        assert_eq!(p.state, 0x35);
        assert_eq!(m.disc.momentum[0], 6.0, "renversé puis × 0,6");
        assert!(m.disc.vx >= 0.0);
        assert_eq!(m.disc.state, 0x14);
        assert_eq!(m.sounds.flush(), vec![8]);
    }
}
