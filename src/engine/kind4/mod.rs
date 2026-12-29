//! La sorte 4 : ses commandes, ses coups spéciaux
//! ([`specials`], [`commands`], [`physics`]), ceux de son ordinateur
//! ([`cpu`]), les états du disque qu'ils lancent ([`disc`]) et ce que le
//! moteur commun ([`crate::engine::fighter`]) a besoin de savoir d'elle. Ses
//! fonctions dans le jeu : les commandes `FUN_005f4850` (joueur 0) et
//! `FUN_0060d6b0` (joueur 1), le cerveau `FUN_005f4b40`, `FUN_0060d9a0` et
//! `FUN_00625d00` (ordinateur), la lecture des entrées `FUN_006098b0` et
//! `FUN_00621f00`, la décision de l'ordinateur `FUN_00636ca0` (sa parade
//! `FUN_0063bf30`), la physique `FUN_006064d0` et `FUN_0061eb20`.
//!
//! Elle est vive : elle court et plonge vite, s'élance d'un coup dans huit
//! directions, et sa charge lui garde la jauge pleine un long moment. Elle
//! plane en fin de saut en s'y dirigeant.
//!
//! Son dessin est dans [`crate::body::kind4`], sur ses feuilles `T_*`.

pub mod commands;
pub mod cpu;
pub mod disc;
pub mod physics;
pub mod specials;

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

/// Un bloc de commande : `seq` à saisir en `window` images.
const fn block(window: i32, seq: &'static [i32]) -> CommandBlock {
    CommandBlock { window, seq }
}

/// Les blocs de commande du joueur 0, tels que `FUN_005f4850` les remplit.
/// Le dernier (l'avant seul) n'est cherché nulle part.
pub const COMMANDS: [CommandBlock; 8] = [
    block(10, &[B]),
    block(10, &[A]),
    block(15, &[UP | LEFT, RIGHT, A]),
    block(15, &[DOWN | LEFT, RIGHT, A]),
    block(10, &[C]),
    block(10, &[RIGHT, LEFT, C]),
    block(10, &[DOWN, UP, C]),
    block(10, &[RIGHT]),
];

/// Les mêmes pour le joueur 1 (`FUN_0060d6b0`), gauche et droite échangées.
pub const COMMANDS_P1: [CommandBlock; 8] = [
    block(10, &[B]),
    block(10, &[A]),
    block(15, &[UP | RIGHT, LEFT, A]),
    block(15, &[DOWN | RIGHT, LEFT, A]),
    block(10, &[C]),
    block(10, &[LEFT, RIGHT, C]),
    block(10, &[DOWN, UP, C]),
    block(10, &[LEFT]),
];

/// Les deux joueurs de la sorte 4, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 4 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 4,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x14, -0x19, 0x14, 0xf),
    reach_box: Around::new(-0x1e, -0x1e, 0x1e, 0x1e),
    ready: Ready {
        catch_box: Around::new(-0x26, -0x3c, 0x26, 0x19),
        halts: false,
        idle_cycle: None,
        run_cycle: None,
        idle_push: 0.9,
        run_push: 1.3,
        recovery: 3,
    },
    catch: Catch {
        push_scale: 0.29,
        anim_rates: [0.5, 0.4, 0.5],
        spray: [CatchSpray::Right; 2],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x10,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x1f,
        counts_late: true,
        catch_momentum: [0.1, 0.1, 0.07],
        p1_flash: JumpFlash::Mirrored,
        // Elle se dirige en planant ; le joueur 1 lit l'avant et l'arrière
        // à l'envers.
        glide: Some(Glide {
            after: 0xf,
            steering: Steering::Mode(0x1f),
            ways: GlideWays::P1Swapped,
        }),
        resume: (0xb, 0xd),
    },
    dive: Some(Dive {
        mode: 0x3c,
        frames: 0xd,
        vulnerable: [11..0xd, 11..0xd],
        catch_boxes: [
            Around::new(-0x46, -0x3c, 10, 0x14),
            Around::new(-10, -0x3c, 0x46, 0x14),
            Around::new(-0x28, -0x46, 0x28, 10),
            Around::new(-0x28, -10, 0x28, 0x46),
            Around::new(-0x3c, -0x3c, 10, 10),
            Around::new(-10, -0x3c, 0x3c, 10),
            Around::new(-0x3c, -10, 10, 0x3c),
            Around::new(-10, -10, 0x3c, 0x3c),
        ],
        catch_until: 0xb,
        anim_rate: 0.2,
        brake: 0.6,
        receptions: [0x38, 0x37, 0x39, 0x3a, 0x39, 0x39, 0x3a, 0x3a],
        push: 1.6,
        whirl: None,
        p1_brakes_forward: false,
    }),
    p1_dive_trail: P1DiveTrail::DIAGONALS,
    resolve: Resolve {
        run_speed: 5.2,
        jump_lift: [12.5, 11.8],
        jump_speed: 2.8,
        dive_speed: 26.0,
        relaunch_keep: 0.3,
        relaunch_lift: 4.0,
        super_limit: 1.47,
        dash_speed: 11.0,
        steer_modes: 0x33..0x3d,
        steer_cone: 30.0,
        steer_speed: 6.5,
        steer_lift: 10.5,
        glide_halts: [false; 2],
        hold_special: 100,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: true,
    },
    charge: Charge {
        starts: 2,
        base: 1.45,
        max: 2.4,
        weak: 1.49,
        spent: -0.4,
    },
    voices: Voices {
        sounds: SOUNDS,
        shout: [0x92, 0x93],
        super_shout: false,
        parry: [&[0x94]; 2],
        knocked: 0x9f,
        victory: [0x9d, 0x9e],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[0x27, 0x2e], cpu: true },
        lob: Lob {
            height: -20.0,
            hand: [[10.0, 0.0], [-10.0, 0.0]],
            snap_hand: 40.0,
            slope: 2.5,
            frames: 50.0,
            vz: 8.0,
            gravity: 0.36,
            counts_first: true,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([50.0, 0.0]),
            resets_settle: [true, false],
            shots: Aims {
                forward_up: shot(-25.0, 18.0, 3.8),
                forward_down: shot(25.0, 18.0, 3.8),
                up: shot(-50.0, 18.0, 3.8),
                down: shot(50.0, 18.0, 3.8),
                straight: shot(0.0, 19.0, 3.5),
            },
            lift: 10.0,
            // Le tir avant-bas pose sa traînée sur le disque, et non 400 en
            // arrière.
            flair: [
                Aims {
                    forward_up: flair([-25.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([25.0; 2], 0.0, [30.0, -20.0, 0.0]),
                    up: flair([-50.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([50.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([205.0; 2], -400.0, [205.0, 20.0, 40.0]),
                    forward_down: flair([155.0; 2], 0.0, [150.0, 20.0, 0.0]),
                    up: flair([230.0; 2], -400.0, [230.0, -60.0, 10.0]),
                    down: flair([130.0; 2], -400.0, [130.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [false, false],
            linger_at: 0x12,
            linger_step: 0.1,
        },
        high: HighThrow {
            cry: cry(0x11, 4, 7),
            hand: [[30.0, 0.0], [35.0, 0.0]],
            height: -20.0,
            flight: [14.0, 22.0],
            reach: 300.0,
            angle: 25.0,
            momentum_angle: [20.0; 2],
            lift: [10.0, 4.0],
            weight: 2.5,
            spin: 13.0,
            wake: [[-45.0, -60.0], [225.0, 60.0]],
            mirrored_spray: [false, false],
            linger_at: 0x15,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[40.0, -50.0], [40.0, 50.0]],
            slant: [-60.0, -15.0],
            turn: Turn::FromOne([-3.0, -1.5]),
            spin_speed: 17.0,
            weight: 3.0,
            spin: 10.0,
            resets_settle: [true, false],
            inward: false,
            p1_reversed: [false, true],
            p1_mirrors_momentum: [false, false],
            p1_up_past_half_turn: true,
            wake: [[0.0, -20.0], [180.0, 20.0]],
            mirrored_spray: [false; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [60.0; 2],
            rise: 0.0,
            angle: 16.0,
            speed: 14.5,
            drop: -8.5,
            weight: 2.5,
            spin: 9.0,
            resets_settle: [false, false],
            spray_at: 1.0,
            mirrored_spray: [false; 2],
            p1_mirrors_wake: true,
            open_from: None,
        },
        // Le joueur 1 garde le disque plus près, et plus haut.
        super_reach: [[90.0, 80.0], [50.0, 60.0]],
        super_rise: 0.0,
        super_air_rise: 0.0,
        super_linger_at: 0x12,
        p1_super_flair: SuperFlair::Turned,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 1.6,
        goal_slack: 6.0,
        p1_goal_rescales: [true; 2],
        cpu_dashes_blind: false,
        slide_unscales: [false, false],
        slide_reads_last: true,
        parry: Parry {
            opens: 0,
            closes: 9,
            last: 0x12,
            catch_box: Around::new(-0x2b, -0x3c, 0x2b, 0x14),
            scatter: 35,
            lift: 0.4,
            decay: 0.5,
            hit_silences: false,
            spray: [ParrySpray::Right; 2],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(160.0, -20.0), (200.0, -10.0)]],
            halo: [80.0, 100.0],
            p1_turned: true,
            p1_flash_stays: false,
            p1_halo_varies: true,
            p1_glows_stay: false,
            p1_smoke_dy: 20.0,
        },
        knocked_loop: None,
        grounded_trail: [true; 2],
        reception_skid: Some(Skid {
            front: [30.0, 25.0],
            back: [-30.0, 0.0],
        }),
        hit_gains: 1,
    },
    pose: Some(Pose {
        win_flash_at: 9,
        win_flash: [[-70.0, 5.0], [250.0, -5.0]],
    }),
    physics: Physics {
        margin: 30.0,
        air_control: None,
        landing_shakes: false,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.88,
        p1_dive_walls: P1DiveWalls::NET_SHAKES,
        relaunch_lands_aloud: true,
        air_catch_lands_aloud: false,
        p1_air_catch_overruns: false,
        p1_mirrors_skids: true,
        slide_skid: Skid {
            front: [30.0, 25.0],
            back: [-30.0, 0.0],
        },
        parried_skid: Skid {
            front: [40.0, -13.0],
            back: [-40.0, 16.0],
        },
        // Le joueur 1 se tient par sa boîte de portée, atteinte en y, là où
        // le joueur 0 l'atteint aussi en x ; contre les côtés de son camp,
        // il est ramené dès que la boîte y est, ou la dépasse.
        holds: Holds {
            common: [Hold::PAST; 2],
            base_throw: [Hold::Position, Hold::Position],
            throws: [Hold::Position, Hold::Position],
            relaunch: [Hold::REACHED, Hold::REACHED],
            parry: [Hold::Position, Hold::Position],
            holding: [Hold::PAST, Hold::PAST],
            parried: [
                Hold::REACHED,
                Hold::Reach {
                    reached_x: false,
                    reached_y: true,
                },
            ],
            air_catch: [
                Hold::REACHED,
                Hold::Reach {
                    reached_x: false,
                    reached_y: true,
                },
            ],
            bounce: [
                Hold::REACHED,
                Hold::Reach {
                    reached_x: false,
                    reached_y: true,
                },
            ],
            walls: [[Wall::Reached; 2], [Wall::Inside, Wall::Past]],
        },
    },
    constant_trail: None,
    p1_marks_p0_trail: false,
    moves: Moves {
        brain: specials::brain,
        physics: physics::physics,
        after: Some(specials::power),
        commands: commands::commands,
    },
    cpu: cpu::CPU,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fighter::brain::control;
    use crate::engine::fighter::resolve::resolve_move;
    use crate::engine::{Match, disc_brain};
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
        m.net_box = [300, 140, 340, 420];
        for (p, x) in m.players.iter_mut().zip([150.0, 490.0]) {
            p.x = x;
            p.y = 280.0;
        }
        m
    }

    #[test]
    fn c_et_une_direction_lancent_l_elan() {
        let mut m = arena();
        m.players[0].anim_phase = 50.0;
        m.input[0] = Buttons {
            c: true,
            up: true,
            right: true,
            ..Buttons::default()
        };
        resolve_move(&mut m, 0, 0);
        let p = &m.players[0];
        assert_eq!((p.state, p.anim_phase), (0x7d, 20.0));
        assert!(0.0 < p.vx && p.vy < 0.0);
    }

    #[test]
    fn sans_jauge_l_elan_la_fige() {
        let mut m = arena();
        m.players[0].anim_phase = 20.0;
        m.input[0] = Buttons {
            c: true,
            left: true,
            ..Buttons::default()
        };
        resolve_move(&mut m, 0, 0);
        assert_eq!(m.players[0].state, 0x62);
    }

    #[test]
    fn l_elan_attrape_le_disque_et_glisse() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.substate) = (0x79, 6);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z) = (1, 160.0, 280.0, -10.0);
        d.hitbox = [142, 262, 178, 298];
        d.momentum = [-2.0, 0.0, 10.0];
        control(&mut m, 0);
        let p = &m.players[0];
        assert_eq!((p.state, m.disc.state, m.hitstop[0]), (0x80, 6, 4));
        assert_eq!(p.vx, -10.0);
    }

    #[test]
    fn la_charge_garde_la_jauge_pleine_puis_s_eteint() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.substate) = (0x96, 1);
        control(&mut m, 0);
        assert!(m.players[0].powered);
        assert_eq!(m.players[0].anim_phase, 99.9);
        m.players[0].power_timer = 0;
        let p = &mut m.players[0];
        (p.state, p.substate) = (0, 0);
        control(&mut m, 0);
        let p = &m.players[0];
        assert!(!p.powered);
        assert_eq!(p.anim_phase, 0.0);
    }

    #[test]
    fn gagner_la_manche_retire_la_charge() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.substate, p.powered, p.power_timer) = (200, 0, true, 900);
        control(&mut m, 0);
        let p = &m.players[0];
        assert!(!p.powered);
        assert_eq!((p.power_timer, p.anim_phase), (0, 0.0));
    }

    #[test]
    fn le_tir_en_biais_ricoche_sur_le_mur_du_bas() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vx, d.vy) = (0x7d, 400.0, 400.0, -10.0, 6.0, 18.0);
        disc_brain::update(&mut m);
        let d = &m.disc;
        assert_eq!((d.state, d.y), (0x7d, 403.0));
        assert!(0.0 < d.vx && d.vy < 0.0);
        assert_eq!((m.bump_bottom, m.timer), (10, 2));
        assert!(m.sounds.flush().contains(&0x90));
    }

    /// Chaque coup joué jusqu'au bout, par chaque joueur, avec le disque
    /// qu'il lance : tous leurs effets ont leur place.
    #[test]
    fn chaque_coup_se_joue_jusqu_au_bout() {
        for state in [100, 0x6e, 0x78, 0x7d, 0x7e, 0x80, 0x81, 0x8c, 0x96] {
            for j in 0..2 {
                let mut m = arena();
                let p = &mut m.players[j];
                (p.state, p.substate, p.anim_phase) = (state, 0, 100.0);
                if state == 0x80 {
                    p.vx = 20.0 * crate::engine::fighter::side(j);
                }
                for _ in 0..200 {
                    control(&mut m, j);
                    crate::engine::fighter::physics::physics(&mut m, j);
                    disc_brain::update(&mut m);
                    m.age_effects();
                }
                assert!(m.disc.x.is_finite(), "état {state:#x}, joueur {j}");
            }
        }
    }

    #[test]
    fn le_super_part_en_trombe_apres_68_images() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vx) = (0x7f, 230.0, 280.0, -40.0, -3.0);
        d.settle_timer = 0x43;
        disc_brain::update(&mut m);
        let d = &m.disc;
        // Parti à 50, il a déjà freiné de 4 % dans la même image.
        assert_eq!((d.state, d.vx, d.vz), (0x80, 48.0, 0.0));
        assert_eq!((m.shake_b, m.shake_a), (100, 4));
    }
}
