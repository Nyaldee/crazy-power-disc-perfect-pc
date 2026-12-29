//! La sorte 2 (feuilles `C_*`) : ses commandes, ses coups spéciaux
//! ([`specials`], ses deux supers [`super_throw`] et [`remote`],
//! [`commands`], [`physics`]), ceux de son ordinateur ([`cpu`]), les états
//! du disque qu'ils lancent ([`disc`]) et ce que le moteur commun
//! ([`crate::engine::fighter`]) a besoin de savoir d'elle. Ses fonctions dans
//! le jeu : les commandes `FUN_004b8420` (joueur 0) et `FUN_004d95b0`
//! (joueur 1), le cerveau `FUN_004b86d0`, `FUN_004d9860` et `FUN_004f9ed0`
//! (ordinateur), la lecture des entrées `FUN_004d57f0` et `FUN_004f6130`, la
//! décision de l'ordinateur `FUN_00512330`, la physique `FUN_004d1880` et
//! `FUN_004f21d0`.
//!
//! Elle saute plus haut que jet, se dirige en l'air et plane en fin de saut
//! (B) ; son plongeon est plus vif, ses lancers plus légers.
//!
//! Son cerveau, son ordinateur et sa physique sont entièrement portés ; il
//! lui manque encore le dessin de son corps et son choix dans les menus :
//! elle n'est pas encore proposée en jeu.

pub mod commands;
pub mod cpu;
pub mod disc;
pub mod physics;
pub mod remote;
pub mod specials;
pub mod super_throw;

use super::fighter::{
    Aims, Around, Catch, CatchSpray, Charge, ChargedThrow, CurveThrow, Dive, Glide, GlideWays,
    HighThrow, Hold, Holds, Jump, JumpFlash, Lob, Moves, P1DiveTrail, P1DiveWalls, P1Strays, Parry, ParrySpray, Physics,
    Pose, Profile, Ready, Receive, Resolve, Skid, SnapThrow, Steering, SuperFlair, Throws, Turn,
    Voices, Wall, ONE_RING, SOUNDS, cry, flair, shot,
};
use super::player::{CommandBlock, Player};

/// Les masques des commandes.
const UP: i32 = 2;
const DOWN: i32 = 4;
const LEFT: i32 = 8;
const RIGHT: i32 = 0x10;
const A: i32 = 0x20;
const B: i32 = 0x40;
const C: i32 = 0x60;

/// Aucun coup : le jeu laisse ce bloc vide.
const NONE: CommandBlock = CommandBlock {
    window: 0,
    seq: &[],
};

/// Les blocs de commande du joueur 0, tels que `FUN_004b8420` les remplit.
pub const COMMANDS: [CommandBlock; 8] = [
    CommandBlock {
        window: 10,
        seq: &[B],
    },
    CommandBlock {
        window: 10,
        seq: &[A],
    },
    CommandBlock {
        window: 20,
        seq: &[UP | LEFT, RIGHT, A],
    },
    CommandBlock {
        window: 20,
        seq: &[DOWN | LEFT, RIGHT, A],
    },
    CommandBlock {
        window: 10,
        seq: &[C],
    },
    CommandBlock {
        window: 20,
        seq: &[LEFT, RIGHT, C],
    },
    CommandBlock {
        window: 20,
        seq: &[UP, DOWN, C],
    },
    NONE,
];

/// Les mêmes pour le joueur 1 (`FUN_004d95b0`), gauche et droite échangées.
pub const COMMANDS_P1: [CommandBlock; 8] = [
    CommandBlock {
        window: 10,
        seq: &[B],
    },
    CommandBlock {
        window: 10,
        seq: &[A],
    },
    CommandBlock {
        window: 20,
        seq: &[UP | RIGHT, LEFT, A],
    },
    CommandBlock {
        window: 20,
        seq: &[DOWN | RIGHT, LEFT, A],
    },
    CommandBlock {
        window: 10,
        seq: &[C],
    },
    CommandBlock {
        window: 20,
        seq: &[RIGHT, LEFT, C],
    },
    CommandBlock {
        window: 20,
        seq: &[UP, DOWN, C],
    },
    NONE,
];

/// Les deux joueurs de la sorte 2, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 2 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 2,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x10, -0x10, 0x10, 0x10),
    reach_box: Around::new(-0x19, -0x19, 0x19, 0x19),
    ready: Ready {
        catch_box: Around::new(-0x23, -0x3c, 0x23, 0x19),
        halts: true,
        idle_cycle: Some(0x36),
        run_cycle: Some(0x18),
        idle_push: 1.1,
        run_push: 1.6,
        recovery: 1,
    },
    catch: Catch {
        push_scale: 0.32,
        anim_rates: [0.5, 0.4, 0.5],
        spray: [CatchSpray::Right, CatchSpray::Left],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x15,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x20,
        counts_late: false,
        catch_momentum: [0.1, 0.1, 0.2],
        p1_flash: JumpFlash::Mirrored,
        glide: Some(Glide {
            after: 0x16,
            steering: Steering::Cycle(Some(6)),
            ways: GlideWays::Mirrored,
        }),
        resume: (9, 0),
    },
    dive: Some(Dive {
        mode: 0x46,
        frames: 0xc,
        // Le joueur 1 peut être touché dès la 9e image, le joueur 0 à la 11e
        // seulement.
        vulnerable: [11..12, 9..12],
        catch_boxes: [
            Around::new(-0x41, -0x26, 0x28, 0x26),
            Around::new(-0x28, -0x26, 0x41, 0x26),
            Around::new(-0x26, -0x41, 0x26, 0x28),
            Around::new(-0x26, -0x28, 0x26, 0x41),
            Around::new(-0x41, -0x41, 0x28, 0x28),
            Around::new(-0x28, -0x41, 0x41, 0x28),
            Around::new(-0x41, -0x28, 0x28, 0x41),
            Around::new(-0x28, -0x28, 0x41, 0x41),
        ],
        catch_until: 0xb,
        anim_rate: 0.3,
        brake: 0.6,
        receptions: [0x38, 0x37, 0x39, 0x3a, 0x38, 0x39, 0x38, 0x3a],
        push: 2.0,
        whirl: None,
        p1_brakes_forward: false,
    }),
    p1_dive_trail: P1DiveTrail::MIRRORED,
    resolve: Resolve {
        run_speed: 5.5,
        jump_lift: [13.0, 12.5],
        jump_speed: 4.0,
        dive_speed: 35.0,
        relaunch_keep: 0.5,
        relaunch_lift: 4.0,
        super_limit: 1.24,
        dash_speed: 14.0,
        steer_modes: 0x3d..0x47,
        steer_cone: 35.0,
        steer_speed: 7.0,
        steer_lift: 11.5,
        // Le joueur 1 garde sa vitesse en ouvrant le plané.
        glide_halts: [true, false],
        hold_special: 0x82,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: false,
    },
    charge: Charge {
        starts: 2,
        base: 1.2,
        max: 1.8,
        weak: 1.24,
        spent: -0.4,
    },
    voices: Voices {
        sounds: SOUNDS,
        shout: [0x5a, 0x5b],
        super_shout: false,
        parry: [&[0x5c]; 2],
        knocked: 0x67,
        victory: [0x65, 0x66],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[0x27, 0x2a, 0x2b, 0x2e], cpu: true },
        lob: Lob {
            height: -20.0,
            hand: [[0.0, 0.0]; 2],
            snap_hand: 30.0,
            slope: 4.0,
            frames: 40.0,
            vz: 11.0,
            gravity: 0.6,
            counts_first: false,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([30.0, 0.0]),
            resets_settle: [false, false],
            shots: Aims {
                forward_up: shot(-20.0, 16.0, 3.5),
                forward_down: shot(20.0, 16.0, 3.5),
                up: shot(-60.0, 16.0, 3.5),
                down: shot(60.0, 16.0, 3.5),
                straight: shot(0.0, 16.5, 3.0),
            },
            lift: 8.0,
            // Le joueur 1 pose la traînée de son tir avant-bas sur le disque,
            // et non 400 en arrière.
            flair: [
                Aims {
                    forward_up: flair([-20.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([20.0; 2], -400.0, [30.0, -20.0, 0.0]),
                    up: flair([-60.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([60.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([200.0; 2], -400.0, [210.0, 20.0, 40.0]),
                    forward_down: flair([160.0; 2], 0.0, [150.0, 20.0, 0.0]),
                    up: flair([240.0; 2], -400.0, [250.0, -60.0, 10.0]),
                    down: flair([120.0; 2], -400.0, [110.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [false, false],
            linger_at: 0x13,
            linger_step: 0.1,
        },
        high: HighThrow {
            cry: cry(0x11, 4, 7),
            hand: [[35.0, 0.0]; 2],
            height: -20.0,
            flight: [12.0, 25.0],
            reach: 300.0,
            angle: 25.0,
            momentum_angle: [20.0; 2],
            lift: [18.0, 9.0],
            weight: 1.0,
            spin: 10.0,
            wake: [[-45.0, 20.0], [225.0, -20.0]],
            mirrored_spray: [false, false],
            linger_at: 0x1a,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[30.0, -20.0], [30.0, 20.0]],
            slant: [70.0, 30.0],
            turn: Turn::Offset([4.0, 2.0, 1.4]),
            spin_speed: 17.5,
            weight: 2.0,
            spin: 10.0,
            resets_settle: [false, false],
            inward: false,
            p1_reversed: [true, true],
            p1_mirrors_momentum: [true, true],
            p1_up_past_half_turn: false,
            wake: [[0.0, -20.0], [180.0, 20.0]],
            mirrored_spray: [false; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [40.0; 2],
            rise: 0.0,
            angle: 25.0,
            speed: 13.0,
            drop: -10.5,
            weight: 2.0,
            spin: 9.0,
            resets_settle: [true, false],
            spray_at: 1.1,
            mirrored_spray: [false; 2],
            p1_mirrors_wake: true,
            open_from: None,
        },
        super_reach: [[30.0, 40.0]; 2],
        super_rise: 0.0,
        super_air_rise: 0.0,
        super_linger_at: 0x13,
        p1_super_flair: SuperFlair::Turned,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 2.0,
        goal_slack: 4.0,
        p1_goal_rescales: [true; 2],
        cpu_dashes_blind: false,
        slide_unscales: [false, false],
        slide_reads_last: false,
        parry: Parry {
            opens: 0,
            closes: 10,
            last: 0x12,
            catch_box: Around::new(-0x28, -0x37, 0x28, 0x14),
            scatter: 0x23,
            lift: 0.55,
            decay: 0.3,
            hit_silences: false,
            spray: [ParrySpray::Right; 2],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(160.0, -10.0), (200.0, -20.0)]],
            halo: [80.0, 80.0],
            p1_turned: true,
            p1_flash_stays: false,
            p1_halo_varies: false,
            p1_glows_stay: false,
            p1_smoke_dy: 20.0,
        },
        knocked_loop: Some([0x18, 0x13]),
        grounded_trail: [true; 2],
        reception_skid: None,
        hit_gains: 1,
    },
    pose: Some(Pose {
        win_flash_at: 10,
        win_flash: [[-80.0, 20.0], [260.0, -20.0]],
    }),
    physics: Physics {
        margin: 25.0,
        air_control: Some(1.5),
        landing_shakes: false,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.88,
        p1_dive_walls: P1DiveWalls::GOAL_SHAKES,
        relaunch_lands_aloud: true,
        air_catch_lands_aloud: false,
        p1_air_catch_overruns: true,
        p1_mirrors_skids: true,
        slide_skid: Skid {
            front: [14.0, 6.0],
            back: [-10.0, -10.0],
        },
        parried_skid: Skid {
            front: [20.0, -10.0],
            back: [-10.0, 10.0],
        },
        // Le joueur 1 se tient partout par des bords stricts.
        holds: Holds {
            common: [Hold::PAST; 2],
            base_throw: [Hold::PAST, Hold::PAST],
            throws: [Hold::PAST, Hold::PAST],
            relaunch: [Hold::REACHED, Hold::PAST],
            parry: [Hold::PAST, Hold::PAST],
            holding: [Hold::PAST, Hold::PAST],
            parried: [Hold::REACHED, Hold::PAST],
            air_catch: [Hold::REACHED, Hold::PAST],
            bounce: [Hold::REACHED, Hold::PAST],
            walls: [[Wall::Reached; 2]; 2],
        },
    },
    constant_trail: None,
    p1_marks_p0_trail: false,
    moves: Moves {
        brain: specials::brain,
        physics: physics::physics,
        after: None,
        commands: commands::commands,
    },
    cpu: cpu::CPU,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Match;
    use crate::engine::fighter::brain::control;
    use crate::engine::fighter::physics::physics;
    use crate::engine::fighter::resolve::resolve_move;
    use crate::input::Buttons;

    fn arena() -> Match {
        let mut m = Match::new(players(), crate::rng::Rng::new(1));
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.court_top = 140.0;
        m.court_bottom = 420.0;
        m.net_left = 300.0;
        m.net_right = 340.0;
        m.center_x = 320.0;
        for (p, x) in m.players.iter_mut().zip([150.0, 490.0]) {
            p.x = x;
            p.y = 280.0;
        }
        m
    }

    fn press(m: &mut Match, j: usize, mode: i32, input: Buttons) {
        m.input[j] = input;
        resolve_move(m, mode, j);
    }

    #[test]
    fn elle_saute_plus_haut_que_jet() {
        let mut m = arena();
        let b = Buttons {
            b: true,
            ..Buttons::default()
        };
        press(&mut m, 0, 0, b);
        assert_eq!((m.players[0].state, m.players[0].speed), (0xb, 13.0));
        let mut m = arena();
        press(&mut m, 0, 0, Buttons { right: true, ..b });
        let p = &m.players[0];
        assert_eq!((p.state, p.speed), (0xd, 12.5));
        assert!((p.vx - 4.0).abs() < 1e-4);
    }

    #[test]
    fn c_a_l_etat_pret_coute_20_de_jauge() {
        let c = Buttons {
            c: true,
            ..Buttons::default()
        };
        let mut m = arena();
        m.players[0].anim_phase = 10.0;
        press(&mut m, 0, 0, c);
        assert_eq!(m.players[0].state, 0x62, "jauge trop basse : figé");
        let mut m = arena();
        m.players[0].anim_phase = 30.0;
        press(&mut m, 0, 0, c);
        assert_eq!((m.players[0].state, m.players[0].anim_phase), (100, 10.0));
    }

    #[test]
    fn b_en_fin_de_saut_ouvre_le_plane_le_joueur_1_garde_sa_vitesse() {
        let mut m = arena();
        for j in 0..2 {
            m.players[j].vx = 3.0;
            press(
                &mut m,
                j,
                0x20,
                Buttons {
                    b: true,
                    ..Buttons::default()
                },
            );
            assert_eq!(m.players[j].state, 9);
        }
        assert_eq!(m.players[0].vx, 0.0);
        assert_eq!(m.players[1].vx, 3.0);
    }

    fn hold_c() -> Buttons {
        Buttons {
            c: true,
            ..Buttons::default()
        }
    }

    #[test]
    fn la_ruee_paie_sa_jauge_tant_que_c_est_tenu() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.anim_phase) = (100, 50.0);
        m.input[0] = hold_c();
        control(&mut m, 0);
        assert!((m.players[0].anim_phase - 49.81).abs() < 1e-4);
        m.input[0] = Buttons::default();
        for _ in 0..8 {
            control(&mut m, 0);
            assert_eq!(m.players[0].state, 100);
        }
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 0, "C relâché : fin après dix images");
        let mut m = arena();
        (m.players[0].state, m.players[0].anim_phase) = (100, 0.5);
        m.input[0] = hold_c();
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 0x62, "jauge vide : essoufflée");
    }

    #[test]
    fn la_ruee_cueille_le_disque_et_l_emporte() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.anim_phase) = (100, 50.0);
        m.input[0] = hold_c();
        let d = &mut m.disc;
        (d.x, d.y, d.z, d.state) = (160.0, 280.0, -10.0, 1);
        d.hitbox = [142, 262, 178, 298];
        d.vx = -8.0;
        d.momentum = [-12.0, 3.5, 10.0];
        control(&mut m, 0);
        let p = &m.players[0];
        assert_eq!((p.state, m.disc.state, m.freeze), (0x69, 6, 3));
        // |−12| + |3| + |10| = 25, × 0,2 = 5 images d'élan.
        assert_eq!(p.substate, 5);
        assert!((p.vx + 19.2).abs() < 1e-4 && (p.vy - 5.6).abs() < 1e-4);
        assert_eq!(m.disc.hitbox, [0; 4]);
    }

    #[test]
    fn le_halo_suit_la_ruee() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.anim_phase) = (100, 50.0);
        m.input[0] = hold_c();
        control(&mut m, 0);
        assert_eq!(m.fx.each_mut(0x1d, 0).count(), 1);
        m.players[0].x = 200.0;
        control(&mut m, 0);
        assert!(m.fx.each_mut(0x1d, 0).all(|e| e.x == 200.0));
    }

    #[test]
    fn la_ruee_lache_le_disque_en_courbe_vers_le_bas() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.anim_phase) = (0x65, 50.0);
        m.input[0] = Buttons {
            down: true,
            ..Buttons::default()
        };
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 0x68);
        for _ in 0..8 {
            control(&mut m, 0);
        }
        let d = &m.disc;
        assert_eq!((d.state, d.settle_timer, d.spin_angle), (2, 0xe, 60.0));
        assert_eq!((d.x, d.y), (180.0, 310.0));
    }

    #[test]
    fn la_ruee_rebondit_sur_le_filet() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.x, p.vx, p.vy) = (100, 270.0, 9.0, -9.0);
        physics(&mut m, 0);
        let p = &m.players[0];
        assert_eq!((p.state, p.vx, p.vy, p.x), (0x6a, -30.0, -6.0, 275.0));
        assert_eq!(m.bump_net, 10);
        let p = &mut m.players[1];
        (p.state, p.x, p.vx) = (0x65, 370.0, -9.0);
        physics(&mut m, 1);
        let p = &m.players[1];
        assert_eq!((p.state, p.vx, p.x), (0x6b, 30.0, 365.0));
    }

    #[test]
    fn en_l_air_la_ruee_cueille_le_disque_a_sa_hauteur() {
        let mut m = arena();
        let p = &mut m.players[1];
        (p.state, p.anim_phase, p.z) = (0x6e, 50.0, -40.0);
        m.input[1] = hold_c();
        let d = &mut m.disc;
        (d.x, d.y, d.z, d.state) = (480.0, 280.0, -45.0, 1);
        d.hitbox = [462, 262, 498, 298];
        d.momentum = [10.0, 0.0, 10.0];
        control(&mut m, 1);
        let p = &m.players[1];
        assert_eq!((p.state, p.substate, m.disc.state), (0x73, 4, 0x32));
        assert_eq!((m.disc.z, p.vx), (-50.0, 16.0));
    }

    #[test]
    fn la_ruee_en_l_air_retombe_en_ruee_au_sol() {
        let mut m = arena();
        let p = &mut m.players[0];
        // L'élan perd 0,56 : de −0,3, le joueur touche le sol.
        (p.state, p.z, p.speed, p.vx) = (0x6e, -0.3, 0.0, 7.0);
        physics(&mut m, 0);
        let p = &m.players[0];
        assert_eq!((p.state, p.z, p.speed, p.vx), (100, 0.0, 0.0, 4.0));
    }

    #[test]
    fn le_lacher_en_l_air_part_en_lob_a_la_onzieme_image() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.z, p.speed) = (0x70, -60.0, 6.0);
        m.input[0] = Buttons {
            left: true,
            ..Buttons::default()
        };
        // Le sous-compteur avance de deux jusqu'à 10, puis de un : 11 à la
        // septième image.
        for _ in 0..7 {
            control(&mut m, 0);
        }
        let d = &m.disc;
        assert_eq!(
            (d.state, d.vz, d.momentum[2], d.settle_timer),
            (0xe, 11.0, 6.0, 10)
        );
        assert!((d.vx - 10.833).abs() < 1e-3 && d.vy == 0.0);
        assert_eq!(d.x, 230.0);
    }

    #[test]
    fn c_au_rattrapage_pose_le_disque_devant_dans_des_eclats() {
        let mut m = arena();
        let p = &mut m.players[1];
        (p.state, p.z) = (0x78, -30.0);
        m.input[1] = Buttons {
            left: true,
            ..Buttons::default()
        };
        for _ in 0..12 {
            control(&mut m, 1);
        }
        let d = &m.disc;
        assert_eq!((d.state, d.x, d.z, d.vz), (0x98, 410.0, -40.0, 2.0));
        assert_eq!((d.vx, d.momentum[0]), (-6.0, -5.0), "l'avant tenu");
        let p = &m.players[1];
        assert_eq!((p.speed, p.vx), (5.0, 4.0), "elle recule vers son but");
        assert_eq!(m.fx.shards(1).count(), 10);
        assert_eq!(m.fx.shards(0).count(), 0);
    }

    #[test]
    fn c_en_tenue_lance_le_disque_pilote_a_la_onzieme_image() {
        let mut m = arena();
        m.players[1].state = 0x82;
        m.input[1] = Buttons {
            up: true,
            ..Buttons::default()
        };
        for _ in 0..10 {
            control(&mut m, 1);
        }
        assert_eq!(m.disc.state, 0, "pas encore");
        control(&mut m, 1);
        let d = &m.disc;
        assert_eq!(
            (d.state, d.x, d.z, d.momentum[2]),
            (0x6b, 445.0, -10.0, 15.0)
        );
        assert!((d.vx + 3.759).abs() < 1e-3 && (d.vy + 1.368).abs() < 1e-3);
        assert_eq!(m.disc_trail_length, 0x1e);
    }

    #[test]
    fn le_disque_pilote_file_tant_que_c_est_tenu_puis_vire() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.vx) = (0x6a, 200.0, 280.0, 4.0);
        m.players[0].held[2] = true;
        m.input[0] = Buttons {
            up: true,
            ..Buttons::default()
        };
        disc::piloted(&mut m);
        assert_eq!(m.disc.state, 0x6a, "C tenu : il file");
        m.players[0].held[2] = false;
        disc::piloted(&mut m);
        let d = &m.disc;
        assert_eq!((d.state, d.z, d.settle_timer), (0x97, -10.0, 10));
        // Vers le haut, à 30° : il n'allait ni en haut ni en bas.
        assert!((d.vx - 13.856).abs() < 1e-2 && (d.vy + 8.0).abs() < 1e-2);
        assert_eq!(m.disc_trail_length, 0x14);
    }

    #[test]
    fn l_arriere_renvoie_le_disque_pilote_vers_son_lanceur() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.vx, d.vy, d.settle_timer) = (0x6b, 400.0, 280.0, -4.0, -1.0, 3);
        m.input[1] = Buttons {
            right: true,
            ..Buttons::default()
        };
        disc::piloted(&mut m);
        let d = &m.disc;
        // 200° : il montait. Le joueur 1 ne pose pas le compteur.
        assert_eq!((d.state, d.settle_timer), (0x97, 4));
        assert!((d.vx - 9.403).abs() < 1e-3 && (d.vy + 3.404).abs() < 1e-3);
        assert!((d.momentum[0] + 15.045).abs() < 1e-3);
    }

    #[test]
    fn le_super_fige_la_partie_et_lance_un_disque_qui_accelere() {
        let mut m = arena();
        m.players[0].state = 0x8c;
        for _ in 0..11 {
            control(&mut m, 0);
        }
        assert_eq!(m.freeze, 0x28);
        assert!(m.banners[0].is_some());
        let d = &m.disc;
        assert_eq!(
            (d.state, d.x, d.vx, d.momentum),
            (0x6c, 195.0, 3.0, [3.0, 0.0, 8.0])
        );
        crate::engine::disc_brain::update(&mut m);
        assert_eq!((m.disc.x, m.disc.vx), (198.0, 3.0 * 1.05));
        for _ in 0..13 {
            control(&mut m, 0);
        }
        assert_eq!(m.players[0].state, 0x8d, "la sorte 2 suit son disque");
    }

    #[test]
    fn arrete_le_disque_du_super_se_relance_100_plus_haut() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.vx) = (0x6c, 250.0, 280.0, 5.0);
        m.players[0].state = 0x94;
        let c = Buttons {
            c: true,
            ..Buttons::default()
        };
        m.input[0] = c;
        for _ in 0..4 {
            control(&mut m, 0);
        }
        assert!(m.disc.state == 0x6e && m.disc.no_shadow, "arrêté");
        for _ in 0..4 {
            control(&mut m, 0);
        }
        assert_eq!(m.players[0].state, 0x93, "la charge");
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 0x93, "C tenu : elle charge encore");
        m.input[0] = Buttons {
            up: true,
            ..Buttons::default()
        };
        control(&mut m, 0);
        assert_eq!((m.players[0].state, m.shake_a, m.shake_b), (0x91, 6, 6));
        for _ in 0..4 {
            control(&mut m, 0);
        }
        let d = &m.disc;
        assert_eq!(
            (d.state, d.y, d.vx),
            (0x6c, 180.0, 5.0),
            "sa vitesse gardée"
        );
        assert_eq!(m.fx.shards(crate::engine::effects::SCENE).count(), 20);
    }

    #[test]
    fn le_super_s_interrompt_quand_le_disque_est_perdu() {
        let mut m = arena();
        m.players[0].state = 0x8d;
        m.disc.state = 1;
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 10);
    }

    #[test]
    fn le_disque_teleguide_part_en_lob_puis_elle_flotte() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.speed) = (0x96, 7.0);
        for _ in 0..12 {
            control(&mut m, 0);
            physics(&mut m, 0);
        }
        assert_eq!((m.freeze, m.hitstop[1]), (0x24, 6));
        let d = &m.disc;
        assert_eq!((d.state, d.vz, d.momentum[2]), (0x70, 10.0, 16.0));
        assert_eq!(d.vx, 6.0);
        let p = &m.players[0];
        assert_eq!((p.state, p.speed, p.vx), (0x97, 0.0, 0.0));
        assert!(p.z < 0.0, "en l'air");
    }

    fn hovering() -> Match {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.z, p.anim_phase) = (0x97, -50.0, 50.0);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z) = (0x6f, 250.0, 280.0, 0.0);
        m
    }

    #[test]
    fn les_fleches_dirigent_le_disque_et_a_le_tire() {
        let mut m = hovering();
        m.input[0] = Buttons {
            right: true,
            up: true,
            ..Buttons::default()
        };
        control(&mut m, 0);
        assert_eq!((m.disc.vx, m.disc.vy), (0.2, -0.2));
        m.input[0] = Buttons {
            a: true,
            right: true,
            ..Buttons::default()
        };
        control(&mut m, 0);
        let d = &m.disc;
        assert_eq!(d.state, 0x71, "tiré");
        assert!((d.vx - 3.2).abs() < 1e-5, "poussé encore, puis × 8");
        // 50 − 5 − 2 × 0,1, plus la recharge commune de 0,01 par image.
        assert!((m.players[0].anim_phase - 44.82).abs() < 1e-4);
    }

    #[test]
    fn jauge_vide_le_disque_teleguide_est_lache() {
        let mut m = hovering();
        m.players[0].anim_phase = 0.05;
        control(&mut m, 0);
        assert_eq!((m.players[0].state, m.players[0].substate), (0x98, 10));
        assert_eq!((m.disc.state, m.disc.vz, m.disc.z), (0x14, 12.0, -20.0));
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 9, "elle plane");
    }

    #[test]
    fn le_disque_teleguide_renverse_l_adversaire() {
        let mut m = hovering();
        let (x, y) = (m.players[1].x as i32, m.players[1].y as i32);
        m.players[1].body_box = [x - 16, y - 16, x + 16, y + 16];
        let d = &mut m.disc;
        (d.x, d.y, d.vx) = (490.0, 280.0, 2.0);
        d.hitbox = [x - 25, y - 25, x + 25, y + 25];
        crate::engine::disc_brain::update(&mut m);
        assert_eq!(m.players[1].state, 0x3c);
        assert_eq!(
            (m.disc.state, m.disc.vx),
            (0x15, -1.0),
            "renvoyé en arrière"
        );
        assert_eq!(m.freeze, 8);
    }

    #[test]
    fn tire_contre_un_mur_b_le_relobe() {
        let mut m = hovering();
        let d = &mut m.disc;
        (d.state, d.y, d.vx, d.vy) = (0x71, 145.0, 10.0, -10.0);
        m.input[0] = Buttons {
            b: true,
            ..Buttons::default()
        };
        crate::engine::disc_brain::update(&mut m);
        let d = &m.disc;
        assert_eq!((d.state, d.y, d.vz), (0x70, 161.0, 5.0 - 0.7));
        assert_eq!(m.players[0].anim_phase, 45.0);
        assert_eq!(m.bump_top, 10);
    }

    #[test]
    fn sa_marge_au_filet_est_de_25() {
        let mut m = arena();
        m.players[0].x = 265.0;
        m.input[0] = Buttons {
            right: true,
            ..Buttons::default()
        };
        for _ in 0..20 {
            control(&mut m, 0);
            physics(&mut m, 0);
        }
        assert_eq!(m.players[0].x, 275.0);
    }
}
