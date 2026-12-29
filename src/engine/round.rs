//! La manche (`round_flow`, `FUN_00767370`) et le service par l'arbitre
//! (`round_serve`, `FUN_007677a0`), sur la phase `+0x2d90`, qui est aussi la
//! pose dessinée de l'arbitre :
//!
//! - 0, 1, 2 : l'échange ; la phase dit de quel côté de l'arbitre est le
//!   disque (1 : à droite, 2 : à gauche, 0 : au milieu, à 80 près) ;
//! - 3, 4 : la remise en jeu, servie à la 29e image vers la droite (3) ou
//!   la gauche (4), puis l'échange à la 65e ;
//! - 5, 6 : un point, au joueur 1 (5) ou au joueur 0 (6) : 80 images de
//!   poses, puis la remise en jeu au perdant ;
//! - 7, 8 : la fin de manche (180 images) ; 9 : l'attente.

use crate::engine::Match;

/// Une image de la manche.
pub fn round_flow(m: &mut Match) {
    match m.round_phase {
        0..=2 => {
            m.round_phase = if m.judge_x + 80.0 <= m.disc.x {
                1
            } else if m.judge_x - 80.0 < m.disc.x {
                0
            } else {
                2
            };
        }
        3 | 4 => {
            if m.round_timer == 1 {
                m.reset_disc_trail();
                m.disc_trail_length = 0;
                m.disc_trail_step = 1;
            }
            m.round_timer += 1;
            if 0x3f < m.round_timer {
                m.round_phase = 0;
            }
        }
        5 | 6 => {
            // Le gagnant pose en vainqueur, le perdant en vaincu, dès qu'ils
            // sont libres et au sol.
            let winner = if m.round_phase == 6 { 0 } else { 1 };
            let d = &mut m.disc;
            d.vz = 0.0;
            d.vy = 0.0;
            d.vx = 0.0;
            m.round_timer += 1;
            for (j, p) in m.players.iter_mut().enumerate() {
                if p.state < 10 && p.z == 0.0 {
                    p.state = if j == winner { 200 } else { 0xc9 };
                    p.substate = 0;
                }
            }
            if 0x4f < m.round_timer {
                // Le perdant sert : la phase 3 sert vers la droite.
                m.round_phase = if winner == 1 { 4 } else { 3 };
                m.round_timer = 0;
                for p in &mut m.players {
                    p.substate = 10000;
                }
                m.disc.state = 0x17;
                m.disc.settle_timer = 10000;
            }
        }
        7 | 8 => {
            m.round_timer += 1;
            if 0xb3 < m.round_timer {
                m.round_phase = 0;
                m.round_timer = 0;
                m.disc.state = 0x17;
                m.disc.settle_timer = 10000;
            }
        }
        9 => m.round_timer += 1,
        _ => {}
    }
}

/// Le service, à la 29e image de la remise en jeu : le disque part en cloche
/// (`0x5a`) du milieu, à 20 de la ligne centrale, vers le haut du court.
pub fn round_serve(m: &mut Match) {
    let toward = match m.round_phase {
        3 => 1.0,
        4 => -1.0,
        _ => return,
    };
    if m.round_timer != 0x1c {
        return;
    }
    let rise = -(((m.court_bottom - m.court_top) * 0.5) / 65.0);
    let d = &mut m.disc;
    d.x = if toward > 0.0 {
        m.judge_x + 20.0
    } else {
        m.judge_x - 20.0
    };
    d.y = m.judge_y - 40.0;
    d.z = -30.0;
    d.state = 0x5a;
    d.settle_timer = 0;
    d.vx = 3.0 * toward;
    d.vy = rise;
    d.vz = 8.0;
    d.momentum = [0.0, 0.0, 8.0];
    m.reset_disc_trail();
    m.disc_trail_length = 0x15;
    m.disc_trail_step = 4;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::stage;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        m
    }

    #[test]
    fn le_cote_du_disque() {
        let mut m = arena();
        m.disc.x = 500.0;
        round_flow(&mut m);
        assert_eq!(m.round_phase, 1);
        m.disc.x = 100.0;
        round_flow(&mut m);
        assert_eq!(m.round_phase, 2);
    }

    #[test]
    fn un_point_puis_le_service_du_perdant() {
        let mut m = arena();
        m.round_phase = 6;
        for p in &mut m.players {
            p.state = 0;
            p.z = 0.0;
        }
        round_flow(&mut m);
        assert_eq!((m.players[0].state, m.players[1].state), (200, 0xc9));
        for _ in 0..0x4f {
            round_flow(&mut m);
        }
        assert_eq!((m.round_phase, m.disc.state), (3, 0x17));
        for _ in 0..0x1c {
            round_flow(&mut m);
            round_serve(&mut m);
        }
        assert_eq!((m.disc.state, m.disc.vx, m.disc.z), (0x5a, 3.0, -30.0));
    }
}
