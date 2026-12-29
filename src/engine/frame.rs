//! L'image de match : `match_update` (`FUN_0040afb0`) et ce qu'il appelle
//! dans l'ordre du jeu.

use crate::engine::kind6::missiles;
use crate::engine::{
    HIDDEN_TRAIL, Match, PLAYER_TRAIL, TrailPoint, disc_brain, fighter, flow, flying, items,
    obstacles, overlays, round, stage,
};

/// Une image de jeu en match, dans l'ordre de l'état 9 de l'application : la
/// caméra, le score du stage, le match, son déroulé, puis ce que son dessin
/// change dans la partie.
pub fn step(m: &mut Match, arcade: bool) {
    stage::camera(m);
    stage::score(m);
    match_update(m, arcade);
    flow::match_flow(m);
    drawn(m);
}

/// Ce que le dessin du match (`FUN_00419540`) écrit dans la partie : pour
/// poser le repère d'atterrissage d'un disque lancé (`+0x48`), hors parade
/// (`0x32`) et rebonds de super (`0x8f`, `0x90`), il prévoit sa position
/// 20 images plus loin, dans [`Match::ai_target`] que l'ordinateur relit à
/// l'image suivante.
pub fn drawn(m: &mut Match) {
    if m.disc.landing_marker != 0 && !matches!(m.disc.state, 0x32 | 0x8f | 0x90) {
        m.predict_disc(LANDING_MARKER_FRAMES);
    }
}

/// L'avance de la prévision du repère d'atterrissage.
const LANDING_MARKER_FRAMES: i32 = 20;

/// `match_update` : une image de match. `arcade` choisit, pour le joueur 1,
/// le cerveau de l'ordinateur plutôt que celui du second joueur.
pub fn match_update(m: &mut Match, arcade: bool) {
    // Ce qui vit même à l'arrêt sur image : la file d'affichage
    // (`FUN_008940c0`), les deux bancs de particules, puis les bannières et
    // les effets de premier plan (`FUN_00478570`).
    overlays::age_queue(m);
    m.particles_a.update();
    m.particles_b.update();
    overlays::age_banners(m);
    m.fx.age_foreground(&m.disc, &mut m.rng, m.flaws);
    if m.freeze != 0 {
        m.freeze -= 1;
        return;
    }
    players_update(m, arcade);
    players_trail(m);
    for i in 0..m.flying.len() {
        flying::timers(m, i);
        flying::physics(m, i);
    }
    for i in 0..m.items.len() {
        if m.items[i].active {
            items::update(m, i);
        }
    }
    missiles::update(m);
    round::round_flow(m);
    round::round_serve(m);
    if m.timer < 0 {
        disc_brain::update(m);
    } else {
        m.timer -= 1;
    }
    // Un obstacle peut se retirer de la liste : le suivant, qui prend sa place,
    // attend alors l'image d'après.
    let mut i = 0;
    while i < m.obstacles.len() {
        obstacles::update(m, i);
        i += 1;
    }
    m.age_effects();
}

/// `players_update` (`FUN_004170f0`) : le cerveau puis la physique de chaque
/// joueur, sauf pendant son gel, qui décompte alors. `arcade` : le joueur 1
/// est l'ordinateur.
pub fn players_update(m: &mut Match, arcade: bool) {
    m.p1_cpu = arcade;
    m.trail_on = [false; 2];
    for j in 0..2 {
        if 0 < m.hitstop[j] {
            m.hitstop[j] -= 1;
            continue;
        }
        fighter::brain::control(m, j);
        fighter::physics::physics(m, j);
    }
}

/// `players_trail` (`FUN_00417a50`) : la traînée de chaque joueur recule
/// d'une entrée ; la première reprend le joueur s'il frappe, cachée sinon.
pub fn players_trail(m: &mut Match) {
    for j in 0..2 {
        let trail = &mut m.player_trail[j];
        trail.copy_within(0..PLAYER_TRAIL - 1, 1);
        let p = &m.players[j];
        trail[0] = if m.trail_on[j] {
            TrailPoint {
                state: p.state,
                x: p.x,
                y: p.y,
                z: p.z,
                settle_timer: p.substate,
            }
        } else {
            HIDDEN_TRAIL
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::player::Player;
    use crate::engine::stage;
    use crate::input::Buttons;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        m
    }

    #[test]
    fn le_gel_saute_le_joueur_et_decompte() {
        let mut m = arena();
        m.hitstop[0] = 2;
        let before = m.players[0].substate;
        players_update(&mut m, false);
        assert_eq!((m.hitstop[0], m.players[0].substate), (1, before));
    }

    #[test]
    fn l_arret_sur_image_fige_tout_le_match() {
        let mut m = arena();
        m.freeze = 1;
        m.timer = 5;
        match_update(&mut m, false);
        assert_eq!((m.freeze, m.timer), (0, 5));
        match_update(&mut m, false);
        assert_eq!(m.timer, 4);
    }

    #[test]
    fn l_eclair_vit_pendant_l_arret_sur_image() {
        let mut m = arena();
        m.freeze = 5;
        m.special_flash(100.0, 200.0, 0.0, 50.0);
        m.fx_emit(0xd, 0, 0.0, 100.0, 200.0, 0.0, 0.0, 0.2, 0.4, 1.0);
        match_update(&mut m, false);
        let timer = |m: &Match, pool: u32, slot: usize| m.fx.slots(pool)[slot].map(|e| e.timer);
        assert_eq!(timer(&m, 0xc04c, 70), Some(1), "l'éclair avance");
        assert_eq!(timer(&m, 0x9490, 0), Some(0), "l'effet du joueur attend");
    }

    #[test]
    fn chaque_stage_tient_une_minute_contre_l_ordinateur() {
        let ported = [1, 2, 3, 4, 5, 6, 7, 8, 9].map(|kind| fighter::profile(kind).unwrap());
        // Un fil par sorte du joueur 0 : les parties sont indépendantes.
        std::thread::scope(|threads| {
            for p0 in ported {
                threads.spawn(move || {
                    for (p1, n) in ported.iter().flat_map(|p1| (0..6).map(move |n| (p1, n))) {
                        holds_a_minute([p0, p1], n);
                    }
                });
            }
        });
    }

    /// Une minute de jeu sur le stage `n`, le joueur 0 sans entrées.
    fn holds_a_minute([p0, p1]: [&'static fighter::Profile; 2], n: usize) {
        let players = [Player::new(p0, 0), Player::new(p1, 1)];
        let mut m = Match::new(players, crate::rng::Rng::new(1));
        stage::setup(&mut m, n);
        for _ in 0..3600 {
            step(&mut m, true);
        }
        assert!(
            m.disc.x.is_finite() && m.disc.y.is_finite(),
            "sortes {} et {}, stage {n}",
            p0.kind,
            p1.kind
        );
    }

    #[test]
    fn deux_joueurs_au_hasard_tiennent_une_minute() {
        std::thread::scope(|threads| {
            for p0 in 1..=9 {
                threads.spawn(move || {
                    for p1 in 1..=9 {
                        holds_at_random([p0, p1]);
                    }
                });
            }
        });
    }

    /// Une minute de touches tirées au hasard des deux côtés, la jauge remplie
    /// toutes les deux secondes pour que les supers partent.
    fn holds_at_random(kinds: [i32; 2]) {
        let players = [0, 1].map(|j| Player::new(fighter::profile(kinds[j]).unwrap(), j));
        let mut m = Match::new(players, crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        let hands = crate::rng::Rng::new((kinds[0] * 10 + kinds[1]) as u32);
        for image in 0..3600 {
            if image % 6 == 0 {
                m.input = random_buttons(&hands);
            }
            fill_and_step(&mut m, image);
        }
        assert!(m.disc.x.is_finite() && m.disc.y.is_finite(), "sortes {kinds:?}");
    }

    /// Les touches des deux joueurs, tirées au hasard.
    fn random_buttons(hands: &crate::rng::Rng) -> [Buttons; 2] {
        let press = || hands.next_u15() < 0x2aaa;
        [0, 1].map(|_| Buttons {
            up: press(),
            down: press(),
            left: press(),
            right: press(),
            a: press(),
            b: press(),
            c: press(),
            start: false,
        })
    }

    /// Une image à deux joueurs, la jauge remplie toutes les deux secondes.
    fn fill_and_step(m: &mut Match, image: usize) {
        if image.is_multiple_of(120) {
            m.players.iter_mut().for_each(|p| p.anim_phase = 100.0);
        }
        step(m, false);
        m.sounds.flush();
    }

    #[test]
    fn un_match_repris_en_arriere_se_rejoue_a_l_identique() {
        std::thread::scope(|threads| {
            for p0 in 1..=9 {
                threads.spawn(move || {
                    for p1 in 1..=9 {
                        replays([p0, p1]);
                    }
                });
            }
        });
    }

    /// Dix secondes de jeu où les touches du joueur 1 arrivent huit images en
    /// retard : à chaque image, le match reprend de sa copie et rejoue les
    /// huit avec les vraies touches.
    fn replays(kinds: [i32; 2]) {
        const LATE: usize = 8;
        let players = [0, 1].map(|j| Player::new(fighter::profile(kinds[j]).unwrap(), j));
        let mut straight = Match::new(players, crate::rng::Rng::new(1));
        stage::setup(&mut straight, (kinds[0] + kinds[1]) as usize % 6);
        // La dernière image dont toutes les touches sont connues.
        let mut settled = straight.clone();
        let hands = crate::rng::Rng::new((kinds[0] * 10 + kinds[1]) as u32);
        let mut inputs = Vec::new();
        for image in 0..600 {
            if image % 6 == 0 {
                straight.input = random_buttons(&hands);
            }
            inputs.push(straight.input);
            fill_and_step(&mut straight, image);
            let Some(known) = (image + 1).checked_sub(LATE) else { continue };
            // Les images supposées, le joueur 1 sans touches, puis les vraies.
            let mut guessed = settled.clone();
            let mut replayed = settled.clone();
            for (k, &input) in inputs.iter().enumerate().skip(known) {
                guessed.input = [input[0], Buttons::default()];
                fill_and_step(&mut guessed, k);
                replayed.input = input;
                fill_and_step(&mut replayed, k);
            }
            if image % 60 == 59 {
                assert!(format!("{replayed:?}") == format!("{straight:?}"), "sortes {kinds:?}, image {image}");
            }
            settled.input = inputs[known];
            fill_and_step(&mut settled, known);
        }
    }

    #[test]
    fn la_traine_d_un_joueur_qui_frappe() {
        let mut m = arena();
        m.players[0].x = 123.0;
        m.mark_trail(0, 10);
        players_trail(&mut m);
        assert_eq!(
            (m.player_trail[0][0].x, m.player_trail[1][0].y),
            (123.0, -1000.0)
        );
    }
}
