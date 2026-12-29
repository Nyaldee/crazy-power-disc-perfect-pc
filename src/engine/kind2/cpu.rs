//! Les coups propres de l'ordinateur de la sorte 2 (`FUN_00512330`) : la
//! ruée, à l'état prêt ou en saut, sur un disque qui arrive à sa portée ; au
//! rattrapage, le disque téléguidé (`0x96`) ou le rebond (`0x78`) ; en
//! tenue, le super (`0x8c`) ou le lancer piloté (`0x82`). Ses tranches de
//! mode au-delà de `0x3d` dirigent ces coups par la boussole de
//! [`Match::ai_move`] (`Heading`).

use crate::engine::ai::{face_target, sector};
use crate::engine::fighter::{Cpu, FollowDive};
use crate::engine::{Match, math};

/// La décision de la sorte 2.
pub const CPU: Cpu = Cpu {
    back_odds: [20, 70],
    jump_band: [-49.0, -70.0],
    jump_margin: [35.0, 45.0, 35.0, 35.0],
    near_dive: 120.0,
    follow_dive: FollowDive::Ahead { reach: 80.0, remeasures: true },
    dive_leap: [80.0, 140.0, 75.0],
    landing_reach: 30.0,
    wait_line: 80.0,
    waits: None,
    hold_specials_first: true,
    hold_runs_on: true,
    ready,
    high_disc: None,
    close_jump: None,
    catch: Some(catch),
    hold,
    jump,
    moves: Some(moves),
};

/// La boussole d'un angle : 1 vers la droite de l'écran, puis dans le sens
/// des aiguilles d'une montre jusqu'à 8 ; `None` hors de `[0, 360)`.
fn compass(angle: f32) -> Option<i32> {
    sector(angle).map(|s| s as i32 + 1)
}

/// Le disque prévu arrive-t-il à portée de la ruée : de 95 derrière à 50
/// devant, à 95 au-dessus ou au-dessous ?
fn within_rush(m: &Match, j: usize) -> bool {
    let p = &m.players[j];
    let [tx, ty, _] = m.ai_target;
    (p.x - 50.0) - 45.0 <= tx
        && tx <= p.x + 50.0
        && (p.y - 50.0) - 45.0 <= ty
        && ty <= p.y + 50.0 + 45.0
}

/// À l'état prêt : la ruée (100), une fois sur `niveau + 20`, sur un disque
/// au ras du sol qui descend, dans le camp adverse et à sa portée. Elle ne
/// coûte rien à l'ordinateur.
fn ready(m: &mut Match, j: usize, patience: i32) -> bool {
    m.predict_disc(6);
    let rushes = -30.0 < m.ai_target[2]
        && m.disc.vz <= 0.0
        && m.center_x <= m.ai_target[0]
        && patience <= m.disc.settle_timer
        && m.rand_mod(m.cpu_level + 20) == 0
        && !m.field_2c75
        && within_rush(m, j);
    if rushes {
        let p = &mut m.players[j];
        p.substate = 0;
        p.state = 100;
    }
    rushes
}

/// Au rattrapage : le disque téléguidé (`0x96`), la jauge pleine, une fois
/// sur `2 × niveau + 2`, pour 40 ; sinon le rebond (`0x78`), 30 de jauge,
/// sur un adversaire à 250 ou plus, avec un lâcher tiré au hasard.
fn catch(m: &mut Match, j: usize) -> bool {
    if 100.0 <= m.players[j].anim_phase && m.rand_mod(m.cpu_level * 2 + 2) == 0 {
        let p = &mut m.players[j];
        p.anim_phase -= 40.0;
        p.substate = 0;
        p.state = 0x96;
        p.speed = 7.0;
        return true;
    }
    if 30.0 <= m.players[j].anim_phase && 250.0 <= m.ai_target[0] && m.rand_mod(m.cpu_level + 4) < 2
    {
        let p = &mut m.players[j];
        p.anim_phase -= 30.0;
        p.substate = 0;
        p.state = 0x78;
        m.ai_move = m.rand_mod(3);
        m.players[j].facing_scale = 1.0;
        return true;
    }
    false
}

/// En tenue, sur un adversaire à 200 ou plus : le super (`0x8c`), la jauge
/// pleine, une fois sur `2 × niveau + 2` ; sinon le lancer piloté (`0x82`),
/// 30 de jauge, avec un lâcher tiré au hasard.
fn hold(m: &mut Match, j: usize) -> bool {
    let far = 200.0 <= m.ai_target[0];
    if 100.0 <= m.players[j].anim_phase && far && m.rand_mod(m.cpu_level * 2 + 2) == 0 {
        let p = &mut m.players[j];
        p.anim_phase -= 100.0;
        p.substate = 0;
        p.state = 0x8c;
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
        p.facing_scale = 1.0;
        return true;
    }
    if 30.0 <= m.players[j].anim_phase && far && m.rand_mod(m.cpu_level + 4) < 2 {
        let p = &mut m.players[j];
        p.anim_phase -= 30.0;
        p.substate = 0;
        p.state = 0x82;
        m.ai_move = m.rand_mod(3);
        let p = &mut m.players[j];
        (p.speed, p.vy, p.vx) = (0.0, 0.0, 0.0);
        p.facing_scale = 1.0;
        return true;
    }
    false
}

/// Mode `< 0x29`, le saut : la ruée en l'air (`0x6e`), une fois sur
/// `niveau + 10`, sur un disque à sa portée et à moins de 40 de sa hauteur.
fn jump(m: &mut Match, j: usize, patience: i32) {
    m.predict_disc(6);
    m.ai_target[2] = m.players[j].z - m.ai_target[2];
    if m.center_x <= m.ai_target[0]
        && !m.field_2c75
        && patience <= m.disc.settle_timer
        && m.rand_mod(m.cpu_level + 10) == 0
        && within_rush(m, j)
        && m.ai_target[2].abs() <= 40.0
    {
        let p = &mut m.players[j];
        p.substate = 0;
        p.state = 0x6e;
    }
}

/// Les tranches des coups de la sorte 2, chacune passée par son état.
fn moves(m: &mut Match, mode: i32, j: usize) {
    if mode < 0x47 || (0x51..0x5b).contains(&mode) {
        // `0x46`, `0x5a` : la ruée, au sol et en l'air.
        chase(m, j);
    } else if mode < 0x51 || (0x5b..0x65).contains(&mode) {
        // `0x50`, 100 : la ruée disque en main, au sol et en l'air.
        carry_course(m);
    } else if mode < 0x6f {
        // `0x6e` : le super suivi.
        if m.cpu_level * 5 + 30 <= m.rand_mod(100) {
            let p = &mut m.players[j];
            p.substate = 0;
            p.state = 0x94;
        }
    } else if mode < 0x79 {
        // `0x78` : le disque téléguidé.
        remote_course(m);
    }
}

/// La ruée file vers le disque prévu quatre images plus loin.
fn chase(m: &mut Match, j: usize) {
    m.predict_disc(4);
    face_target(m, j);
    if let Some(heading) = compass(m.ai_angle) {
        m.ai_move = heading;
    }
}

/// Disque en main, elle file vers la moitié du court (haute ou basse) où se
/// tient l'adversaire : droit vers le haut ou le bas une fois sur
/// `7 × niveau + 10` pour 100, sinon en biais vers lui.
fn carry_course(m: &mut Match) {
    m.ai_target[1] = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
    let above = m.players[0].y < m.ai_target[1];
    m.ai_move = if m.rand_mod(100) < m.cpu_level * 7 + 10 {
        if above { 7 } else { 3 }
    } else if above {
        6
    } else {
        4
    };
}

/// Le disque téléguidé file vers l'adversaire. Elle le tire (10) quand
/// `rand % 50 + 6 × niveau` est nul : jamais, aux niveaux que donne le jeu
/// (6 à 18).
fn remote_course(m: &mut Match) {
    let (d, p0) = (&m.disc, &m.players[0]);
    m.ai_angle = math::angle_to(d.x, d.y, p0.x, p0.y);
    if let Some(heading) = compass(m.ai_angle) {
        m.ai_move = heading;
    }
    if m.rand_mod(50) + m.cpu_level * 6 == 0 {
        m.ai_move = 10;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fighter::brain::control;
    use crate::engine::stage;

    fn arena() -> Match {
        let mut m = Match::new(super::super::players(), crate::rng::Rng::new(7));
        stage::setup(&mut m, 0);
        m.p1_cpu = true;
        m.cpu_level = 6;
        m
    }

    #[test]
    fn la_boussole_part_de_la_droite_en_sens_horaire() {
        assert_eq!(compass(0.0), Some(1));
        assert_eq!(compass(90.0), Some(3), "vers le bas de l'écran");
        assert_eq!(compass(180.0), Some(5));
        assert_eq!(compass(350.0), Some(1));
        assert_eq!(compass(-10.0), None);
    }

    #[test]
    fn la_ruee_file_vers_le_disque() {
        let mut m = arena();
        let p = &mut m.players[1];
        (p.state, p.anim_phase, p.x, p.y) = (100, 50.0, 450.0, 280.0);
        let d = &mut m.disc;
        (d.x, d.y, d.z, d.vx, d.vy) = (350.0, 180.0, -10.0, 0.0, 0.0);
        control(&mut m, 1);
        assert_eq!(m.ai_move, 6, "en haut à gauche");
        let p = &m.players[1];
        assert_eq!((p.vx, p.vy), (-1.0, -1.0));
    }

    #[test]
    fn disque_cueilli_l_ordinateur_pousse_vers_l_avant() {
        let mut m = arena();
        let p = &mut m.players[1];
        (p.state, p.substate, p.x) = (0x69, 5, 450.0);
        m.ai_move = 1;
        control(&mut m, 1);
        assert_eq!(m.players[1].vx, -1.0, "la boussole n'y est pas lue");
    }

    #[test]
    fn en_tenue_jauge_pleine_l_ordinateur_lance_son_super() {
        let mut m = arena();
        m.players[1].anim_phase = 100.0;
        m.ai_target[0] = 300.0;
        let mut tries = 0;
        while !hold(&mut m, 1) {
            tries += 1;
            assert!(tries < 1000);
        }
        let p = &m.players[1];
        assert!(matches!(p.state, 0x8c | 0x82));
        assert_eq!(p.facing_scale, 1.0);
    }

    #[test]
    fn le_disque_teleguide_file_vers_l_adversaire_et_part_sur_la_variante_10() {
        let mut m = arena();
        let p = &mut m.players[1];
        (p.state, p.z, p.anim_phase) = (0x97, -50.0, 50.0);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z) = (0x72, 400.0, 280.0, 0.0);
        (m.players[0].x, m.players[0].y) = (150.0, 280.0);
        m.ai_move = 5;
        control(&mut m, 1);
        assert_eq!((m.disc.vx, m.disc.vy), (-0.2, 0.0));
        assert_eq!(m.ai_move, 5, "sa décision vise l'adversaire");
        m.ai_move = 10;
        control(&mut m, 1);
        assert_eq!(m.disc.state, 0x74, "tiré");
    }
}
