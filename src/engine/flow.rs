//! Le déroulé du match (`FUN_00406b80`), sur la phase `+0x2bfc` :
//!
//! - 0 : la présentation de la manche, puis le premier service ;
//! - 1 : l'échange ; la manche va au premier à 15 points, ou, le chrono
//!   (`+0x2c00`, 999 décompté toutes les 4 images) écoulé et le disque au
//!   repos, à celui qui en a le plus (aux deux à égalité) ;
//! - 2, 3 : la manche gagnée par le joueur 0 ou le joueur 1 dans l'échange ;
//!   6, 7, 8 : la même au chrono (8 : égalité) ;
//! - 4, 5 : le match gagné par le joueur 0 ou le joueur 1 ; 100 : fini ;
//! - 9, 10 : la manche décisive après deux égalités, au premier point.
//!
//! Le match se joue en deux manches gagnantes (`+0x2c08`, `+0x2c0c`).

use crate::engine::Match;

/// Les états de pose des joueurs.
const POSE_WIN: i32 = 200;
const POSE_LOSE: i32 = 0xc9;
pub const POSE_MATCH_WIN: i32 = 0xca;

/// Les manches qu'il faut gagner.
const GAMES_TO_WIN: i32 = 2;

/// Les marques de stage posées au début du match, côté droit (le côté
/// gauche en est le miroir) : position et variante.
const STAGE_MARKS: [&[(f32, f32, f32)]; 6] = [
    &[
        (580.0, 150.0, 0.0),
        (580.0, 350.0, 0.0),
        (580.0, 250.0, 2.0),
        (470.0, 300.0, 1.0),
    ],
    &[
        (580.0, 150.0, 2.0),
        (580.0, 350.0, 2.0),
        (580.0, 250.0, 2.0),
        (470.0, 300.0, 2.0),
    ],
    &[
        (580.0, 120.0, 2.0),
        (580.0, 380.0, 2.0),
        (580.0, 250.0, 0.0),
        (470.0, 320.0, 1.0),
    ],
    &[
        (580.0, 120.0, 2.0),
        (580.0, 380.0, 2.0),
        (580.0, 250.0, 0.0),
        (470.0, 320.0, 1.0),
    ],
    &[
        (580.0, 140.0, 2.0),
        (580.0, 360.0, 2.0),
        (580.0, 250.0, 0.0),
        (470.0, 300.0, 1.0),
    ],
    &[
        (540.0, 130.0, 2.0),
        (600.0, 170.0, 0.0),
        (540.0, 210.0, 2.0),
        (600.0, 250.0, 0.0),
        (540.0, 290.0, 2.0),
        (600.0, 330.0, 0.0),
        (440.0, 330.0, 1.0),
        (540.0, 370.0, 2.0),
    ],
];

/// `FUN_00406b80` : une image du déroulé du match.
pub fn match_flow(m: &mut Match) {
    match m.flow_phase {
        0 => {
            m.flow_timer += 1;
            m.clock = 999;
            presentation(m, m.games[0] + m.games[1]);
            if m.flow_timer == 0xbe {
                // Le premier service va au mené, au hasard à égalité.
                m.round_phase = if m.games[1] < m.games[0] {
                    3
                } else if m.games[0] < m.games[1] || m.rand_mod(2) == 1 {
                    4
                } else {
                    3
                };
                m.flow_phase = 1;
                m.flow_timer = 0;
            }
        }
        1 => rally(m),
        2 => game_won(m, 0),
        3 => game_won(m, 1),
        4 => match_won(m, 0),
        5 => match_won(m, 1),
        6 => game_on_time(m, [POSE_WIN, POSE_LOSE], Some(0)),
        7 => game_on_time(m, [POSE_LOSE, POSE_WIN], Some(1)),
        8 => game_on_time(m, [POSE_LOSE, POSE_LOSE], None),
        9 => {
            m.flow_timer += 1;
            countdown(m);
            if m.flow_timer == 0xbe {
                go(m);
                // Le service décisif part au hasard d'un côté.
                if m.rand_mod(2) == 0 {
                    m.round_phase = 4;
                    m.disc.vx = -2.0;
                } else {
                    m.round_phase = 3;
                    m.disc.vx = 2.0;
                }
                m.disc.vy = -2.0;
                m.disc.vz = 12.0;
                m.flow_phase = 10;
                m.flow_timer = 0;
            }
        }
        10 => {
            if 1 <= m.score[0] {
                win_game(m, 0);
            } else if 0 < m.score[1] {
                win_game(m, 1);
            }
        }
        _ => {}
    }
}

/// La présentation d'une manche (`played` manches déjà jouées) : les
/// bandeaux, les marques du stage au premier match, le numéro de la manche,
/// puis le décompte.
fn presentation(m: &mut Match, played: i32) {
    if m.flow_timer == 8 {
        banners(m);
        if let (0, Some(marks)) = (played, STAGE_MARKS.get(m.stage)) {
            for &(x, y, variant) in marks.iter() {
                m.overlay(0x79, x, y, variant, 360.0, [1.0; 3]);
            }
            for &(x, y, variant) in marks.iter() {
                m.overlay(0x79, 640.0 - x, y, variant, 360.0, [0.0; 3]);
            }
        }
    }
    if m.flow_timer == 10 {
        m.overlay(0x66, 320.0, 500.0, 0.0, 0.0, [0.0; 3]);
        match played {
            0 => m.overlay(0x67, 320.0, -20.0, 0.0, 0.0, [0.0; 3]),
            1 => m.overlay(0x67, 320.0, -20.0, 1.0, 0.0, [0.0; 3]),
            _ => m.overlay(0x68, 320.0, -20.0, 0.0, 0.0, [0.0; 3]),
        }
    }
    countdown(m);
    if m.flow_timer == 0xbe {
        go(m);
    }
}

/// Les deux bandeaux qui traversent l'écran.
fn banners(m: &mut Match) {
    m.overlay(0x74, 840.0, 216.0, 0.0, 180.0, [0.0; 3]);
    m.overlay(0x74, -200.0, 264.0, 0.0, 0.0, [0.0; 3]);
}

/// Le décompte avant le service : les voix, « READY » et les bandeaux.
fn countdown(m: &mut Match) {
    match m.flow_timer {
        0x28 => m.sounds.push(0x26),
        0xaf => m.sounds.push(0x27),
        0xb6 => m.sounds.push(0xd),
        _ => {}
    }
    if m.flow_timer == 0x78 {
        m.overlay(0x74, 296.0, -280.0, 0.0, 90.0, [0.0; 3]);
        m.overlay(0x74, 344.0, 760.0, 0.0, 270.0, [0.0; 3]);
        m.overlay(0x69, 320.0, 240.0, 0.0, 0.0, [0.0; 3]);
    }
    if m.flow_timer == 0xb8 {
        m.overlay(0x74, 1040.0, 760.0, 0.0, 225.0, [0.0; 3]);
        m.overlay(0x74, -400.0, -280.0, 0.0, 45.0, [0.0; 3]);
        m.overlay(0x74, 1040.0, -280.0, 0.0, 135.0, [0.0; 3]);
        m.overlay(0x74, -400.0, 760.0, 0.0, 315.0, [0.0; 3]);
    }
}

/// « GO » et son éclair.
fn go(m: &mut Match) {
    m.overlay(0x6a, 320.0, 240.0, 0.0, 0.0, [0.0; 3]);
    m.special_flash(320.0, 240.0, 0.0, 80.0);
}

/// L'échange : 15 points gagnent la manche ; le chrono écoulé, le disque au
/// repos la donne au mieux placé.
fn rally(m: &mut Match) {
    if 0xe < m.score[0] {
        win_game(m, 0);
    } else if 0xe < m.score[1] {
        win_game(m, 1);
    }
    m.flow_timer += 1;
    if m.flow_timer % 4 == 0 {
        m.clock -= 1;
        if m.clock < 1 {
            m.clock = 0;
        }
    }
    let d = &m.disc;
    let at_rest = d.state == 0 || d.state == 6 || (d.state == 0x16 && 2 < d.settle_timer);
    if m.clock < 1 && at_rest {
        m.freeze += 6;
        m.sounds.push(0x1f);
        m.overlay(0x6c, 320.0, 140.0, 0.0, 0.0, [0.0; 3]);
        let [a, b] = m.score;
        if b < a {
            time_up(m, 6, [true, false], 8);
        } else if a < b {
            time_up(m, 7, [false, true], 7);
        } else {
            time_up(m, 8, [true, true], 0);
        }
    }
}

/// La manche gagnée dans l'échange par le joueur `j`.
fn win_game(m: &mut Match, j: usize) {
    m.games[j] += 1;
    m.flow_phase = 2 + j as i32;
    m.flow_timer = 0;
    m.round_phase = 8 - j as i32;
    m.round_timer = 0;
}

/// La manche donnée au chrono : `phase`, les joueurs qui la gagnent, la
/// phase de manche qui suit.
fn time_up(m: &mut Match, phase: i32, winners: [bool; 2], round_phase: i32) {
    for (games, won) in m.games.iter_mut().zip(winners) {
        if won {
            *games += 1;
        }
    }
    m.flow_phase = phase;
    m.flow_timer = 0;
    m.round_phase = round_phase;
    m.round_timer = 0;
}

/// Phases 2 et 3 : le joueur `j` a gagné la manche dans l'échange.
fn game_won(m: &mut Match, j: usize) {
    m.flow_timer += 1;
    let poses = if j == 0 {
        [POSE_WIN, POSE_LOSE]
    } else {
        [POSE_LOSE, POSE_WIN]
    };
    for (p, pose) in m.players.iter_mut().zip(poses) {
        if p.state < 10 && p.z == 0.0 {
            p.state = pose;
            p.substate = 0;
        }
    }
    if m.games[j] < GAMES_TO_WIN {
        if m.flow_timer == 0x32 {
            game_jingle(m);
        }
    } else if m.flow_timer == 0x46 {
        m.overlay(0x6e, 320.0, 240.0, 0.0, 720.0, [0.0; 3]);
        m.flow_phase = 4 + j as i32;
        m.flow_timer = 0;
    }
    if 199 < m.flow_timer {
        next_game(m);
    }
}

/// Phases 6, 7 et 8 : la manche donnée au chrono, au joueur `winner` (aux
/// deux à égalité).
fn game_on_time(m: &mut Match, poses: [i32; 2], winner: Option<usize>) {
    // L'égalité avance son compteur dès l'entrée, les autres à la fin.
    if winner.is_none() {
        m.flow_timer += 1;
    }
    let d = &m.disc;
    if d.state == 0 || d.state == 6 || d.state == 0x17 || (d.state == 0x16 && 2 < d.settle_timer) {
        for (p, pose) in m.players.iter_mut().zip(poses) {
            if p.state != pose && p.z == 0.0 {
                p.state = pose;
                p.substate = 0;
            }
        }
    }
    let d = &mut m.disc;
    if d.state == 0 || d.state == 6 {
        d.z = 0.0;
        d.gravity = 0.0;
        d.vz = 0.0;
        d.state = 0x16;
        d.settle_timer = 3;
    }
    let won = match winner {
        Some(j) => (m.games[j] >= GAMES_TO_WIN).then_some(j),
        // L'égalité : deux manches chacun mènent à la décisive.
        None if m.games == [GAMES_TO_WIN; 2] => None,
        None if m.games[0] < GAMES_TO_WIN => (GAMES_TO_WIN <= m.games[1]).then_some(1),
        None => Some(0),
    };
    match won {
        None if m.flow_timer == 0x46 => {
            if winner.is_some() {
                game_jingle(m);
            } else {
                m.sounds.push(0x20);
                m.overlay(0x76, 320.0, 260.0, 0.0, 0.0, [0.0; 3]);
            }
        }
        Some(j) if m.flow_timer == 0x46 => {
            m.overlay(0x6e, 320.0, 240.0, 0.0, 720.0, [0.0; 3]);
            m.players[j].state = 0;
            m.players[j].substate = 0;
            m.flow_phase = 4 + j as i32;
            m.flow_timer = 0;
        }
        _ => {}
    }
    match winner {
        Some(j) => {
            m.flow_timer += 1;
            if 199 < m.flow_timer {
                if j == 1 {
                    m.field_2c75 = true;
                }
                next_game(m);
            }
        }
        None => {
            if 0xb3 < m.flow_timer {
                m.field_2c75 = true;
                let decider = m.games == [GAMES_TO_WIN; 2];
                next_game(m);
                if decider {
                    // Deux égalités : la manche décisive, au premier point.
                    m.sounds.push(0x21);
                    m.sounds.push(0xc);
                    banners(m);
                    m.overlay(0x6d, 320.0, 240.0, 0.0, 720.0, [0.0; 3]);
                    m.flow_phase = 9;
                    m.clock = 999;
                }
            }
        }
    }
}

/// La musique et le bandeau d'une manche gagnée.
fn game_jingle(m: &mut Match) {
    m.sounds.push(0x10);
    m.sounds.push(0x24);
    m.overlay(0x6b, 320.0, 610.0, 0.0, 360.0, [0.0; 3]);
}

/// La manche suivante : points à zéro, joueurs et disque remis en place.
fn next_game(m: &mut Match) {
    m.flow_phase = 0;
    m.flow_timer = 0;
    m.score = [0; 2];
    for p in &mut m.players {
        p.substate = 10000;
    }
    m.disc.state = 0x17;
    m.disc.settle_timer = 10000;
}

/// Phases 4 et 5 : le joueur `j` a gagné le match ; les poses, le panneau
/// de victoire et la secousse, puis la fin.
fn match_won(m: &mut Match, j: usize) {
    let poses = if j == 0 {
        [POSE_MATCH_WIN, POSE_LOSE]
    } else {
        [POSE_LOSE, POSE_MATCH_WIN]
    };
    for (p, pose) in m.players.iter_mut().zip(poses) {
        if p.z == 0.0 {
            p.state = pose;
            p.substate = 0;
            p.z = 1.0;
        }
    }
    // Les panneaux du vainqueur viennent de son côté ; leurs variantes.
    let mirror = |x: f32| if j == 0 { x } else { 640.0 - x };
    let (a, b) = if j == 0 { (0.0, 3.0) } else { (2.0, 1.0) };
    match m.flow_timer {
        1 => {
            m.sounds.push(0x25);
            m.overlay(0x75, 320.0, 240.0, j as f32, 0.0, [0.0; 3]);
            m.overlay(0x6f, mirror(-20.0), 260.0, a, 0.0, [0.0; 3]);
            m.overlay(0x6f, mirror(660.0), 220.0, b, 0.0, [0.0; 3]);
            m.round_phase = 9;
            m.round_timer = 0;
        }
        0xb => {
            m.overlay(0x71, mirror(-60.0), 300.0, j as f32, 0.0, [0.0; 3]);
            m.overlay(0x72, mirror(700.0), 180.0, 1.0 - j as f32, 0.0, [0.0; 3]);
        }
        0x15 => {
            m.overlay(0x70, mirror(-100.0), 340.0, a, 0.0, [0.0; 3]);
            m.overlay(0x70, mirror(740.0), 140.0, b, 0.0, [0.0; 3]);
        }
        0x16 => {
            m.shake_b = 0x28;
            m.shake_on = true;
            m.shake_a = 10;
        }
        0x1f => {
            let (c, d) = if j == 0 { (0.0, 1.0) } else { (3.0, 2.0) };
            m.overlay(0x73, mirror(-130.0), 370.0, c, 0.0, [0.0; 3]);
            m.overlay(0x73, mirror(770.0), 110.0, d, 0.0, [0.0; 3]);
        }
        _ => {}
    }
    m.flow_timer += 1;
    if 0xf9 < m.flow_timer {
        m.flow_phase = 100;
        m.flow_timer = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{frame, stage};

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        m
    }

    #[test]
    fn la_presentation_puis_le_service_au_mene() {
        let mut m = arena();
        m.games = [0, 1];
        for _ in 0..0xbe {
            match_flow(&mut m);
        }
        // Le joueur 0 est mené : le service part vers la gauche, chez lui.
        assert_eq!((m.flow_phase, m.round_phase, m.clock), (1, 4, 999));
        assert!(m.queue.slots(0x67).iter().flatten().any(|o| o.z == 1.0));
    }

    #[test]
    fn quinze_points_gagnent_la_manche() {
        let mut m = arena();
        m.flow_phase = 1;
        m.clock = 999;
        m.score = [3, 15];
        match_flow(&mut m);
        assert_eq!((m.games, m.flow_phase, m.round_phase), ([0, 1], 3, 7));
        for _ in 0..200 {
            match_flow(&mut m);
        }
        assert_eq!((m.flow_phase, m.score, m.disc.state), (0, [0, 0], 0x17));
    }

    #[test]
    fn la_seconde_manche_gagne_le_match() {
        let mut m = arena();
        m.flow_phase = 1;
        m.clock = 999;
        m.games = [1, 0];
        m.score = [15, 0];
        for _ in 0..0x48 {
            match_flow(&mut m);
        }
        assert_eq!(m.flow_phase, 4);
        for _ in 0..0xfa {
            match_flow(&mut m);
        }
        assert_eq!(m.flow_phase, 100);
    }

    #[test]
    fn le_chrono_ecoule_a_egalite_donne_la_manche_aux_deux() {
        let mut m = arena();
        m.flow_phase = 1;
        m.clock = 1;
        m.flow_timer = 3;
        m.score = [4, 4];
        m.disc.state = 0;
        match_flow(&mut m);
        assert_eq!((m.games, m.flow_phase, m.freeze), ([1, 1], 8, 6));
    }

    #[test]
    fn deux_egalites_menent_a_la_manche_decisive() {
        let mut m = arena();
        m.flow_phase = 8;
        m.games = [2, 2];
        for _ in 0..0xb4 {
            match_flow(&mut m);
        }
        assert_eq!((m.flow_phase, m.clock), (9, 999));
        for _ in 0..0xbe {
            match_flow(&mut m);
        }
        assert_eq!((m.flow_phase, m.disc.vz), (10, 12.0));
        m.score = [0, 3];
        match_flow(&mut m);
        assert_eq!((m.games, m.flow_phase), ([2, 3], 3));
    }

    #[test]
    fn un_match_entier_va_jusqu_au_bout() {
        // Deux joueurs immobiles : chacun prend les buts de l'autre.
        let mut m = arena();
        let mut frames = 0;
        while m.flow_phase != 100 && frames < 30000 {
            frame::step(&mut m, false);
            frames += 1;
        }
        assert_eq!(m.flow_phase, 100);
        assert!(m.games.contains(&GAMES_TO_WIN));
    }
}
