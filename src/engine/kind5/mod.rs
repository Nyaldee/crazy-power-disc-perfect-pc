//! La sorte 5 : ses commandes, ses coups spéciaux
//! ([`specials`], [`commands`], [`physics`]), ceux de son ordinateur
//! ([`cpu`]), les états du disque qu'ils lancent ([`disc`]) et ce que le
//! moteur commun ([`crate::engine::fighter`]) a besoin de savoir d'elle. Ses
//! fonctions dans le jeu : les commandes `FUN_00651170` (joueur 0) et
//! `FUN_006678a0` (joueur 1), le cerveau `FUN_00651550`, `FUN_00667c80` et
//! `FUN_0067d750` (ordinateur), la lecture des entrées `FUN_00663ce0` et
//! `FUN_00679b90`, la décision de l'ordinateur `FUN_0068ca70` (sa parade
//! `FUN_00691820`), la physique `FUN_00661220` et `FUN_00677070`, le coup
//! reçu `FUN_006608f0`.
//!
//! Elle plie la trajectoire du disque : spirale, créneau, rebonds au sol.
//! Elle plonge en vrille, et la toucher rapporte à son adversaire le double
//! de jauge.
//!
//! Son dessin est dans [`crate::body::kind5`], sur ses feuilles `H_*`.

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

/// Les blocs de commande du joueur 0, tels que `FUN_00651170` les remplit.
/// Les deux derniers (↓↑C et l'avant seul) ne sont cherchés nulle part.
pub const COMMANDS: [CommandBlock; 10] = [
    block(10, &[B]),
    block(2, &[A]),
    block(20, &[UP | LEFT, RIGHT, A]),
    block(20, &[DOWN | LEFT, RIGHT, A]),
    block(10, &[C]),
    block(16, &[UP, RIGHT, C]),
    block(16, &[DOWN, RIGHT, C]),
    block(10, &[LEFT, RIGHT, C]),
    block(10, &[DOWN, UP, C]),
    block(10, &[RIGHT]),
];

/// Les mêmes pour le joueur 1 (`FUN_006678a0`), gauche et droite échangées.
pub const COMMANDS_P1: [CommandBlock; 10] = [
    block(10, &[B]),
    block(2, &[A]),
    block(20, &[UP | RIGHT, LEFT, A]),
    block(20, &[DOWN | RIGHT, LEFT, A]),
    block(10, &[C]),
    block(16, &[UP, LEFT, C]),
    block(16, &[DOWN, LEFT, C]),
    block(10, &[RIGHT, LEFT, C]),
    block(10, &[DOWN, UP, C]),
    block(10, &[LEFT]),
];

/// Les deux joueurs de la sorte 5, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 5 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 5,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x14, -0x19, 0x14, 0xf),
    reach_box: Around::new(-0x1b, -0x1b, 0x1b, 0x1b),
    ready: Ready {
        catch_box: Around::new(-0x26, -0x41, 0x26, 0x14),
        halts: false,
        idle_cycle: None,
        run_cycle: None,
        idle_push: 1.1,
        run_push: 1.5,
        recovery: 3,
    },
    catch: Catch {
        push_scale: 0.28,
        anim_rates: [0.5, 0.4, 0.5],
        // Les étincelles du joueur 0 partent derrière lui, à l'envers.
        spray: [CatchSpray::LeftReversed, CatchSpray::Right],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x10,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x1f,
        counts_late: true,
        catch_momentum: [0.25, 0.25, 0.1],
        p1_flash: JumpFlash::Behind,
        glide: Some(Glide {
            after: 0xf,
            steering: Steering::Mode(0x1f),
            ways: GlideWays::Mirrored,
        }),
        resume: (0xb, 0xd),
    },
    dive: Some(Dive {
        mode: 0x3c,
        frames: 0xd,
        vulnerable: [12..0xd, 12..0xd],
        catch_boxes: [
            Around::new(-0x41, -0x2a, 10, 0x2a),
            Around::new(-10, -0x2a, 0x41, 0x2a),
            Around::new(-0x2a, -0x41, 0x2a, 10),
            Around::new(-0x2a, -10, 0x2a, 0x41),
            Around::new(-0x41, -0x41, 0x16, 10),
            Around::new(-0x16, -0x41, 0x41, 10),
            Around::new(-0x41, -10, 0x16, 0x41),
            Around::new(-0x16, -10, 0x41, 0x41),
        ],
        catch_until: 0xc,
        anim_rate: 0.3,
        brake: 0.65,
        receptions: [0x38, 0x37, 0x39, 0x3a, 0x39, 0x39, 0x3a, 0x3a],
        push: 1.9,
        whirl: Some(0xab),
        p1_brakes_forward: false,
    }),
    p1_dive_trail: P1DiveTrail { swaps_dust: true, ..P1DiveTrail::DIAGONALS },
    resolve: Resolve {
        run_speed: 5.2,
        jump_lift: [12.5, 12.2],
        jump_speed: 3.5,
        dive_speed: 29.0,
        relaunch_keep: 0.3,
        relaunch_lift: 4.0,
        super_limit: 1.37,
        dash_speed: 12.0,
        steer_modes: 0x33..0x3d,
        steer_cone: 30.0,
        steer_speed: 6.5,
        steer_lift: 11.0,
        glide_halts: [false; 2],
        hold_special: 100,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: true,
    },
    charge: Charge {
        starts: 2,
        base: 1.35,
        max: 2.0,
        weak: 1.39,
        spent: -0.4,
    },
    voices: Voices {
        sounds: SOUNDS,
        shout: [0xb1, 0xb2],
        super_shout: false,
        parry: [&[0xb3]; 2],
        knocked: 0xbe,
        victory: [0xbc, 0xbd],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[0x27, 0x2e], cpu: true },
        lob: Lob {
            height: -20.0,
            hand: [[10.0, 0.0], [-10.0, 0.0]],
            snap_hand: 40.0,
            slope: 3.0,
            frames: 45.0,
            vz: 9.0,
            gravity: 0.444_444_45,
            counts_first: true,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([40.0, 0.0]),
            resets_settle: [true, false],
            shots: Aims {
                forward_up: shot(-25.0, 17.0, 4.0),
                forward_down: shot(25.0, 17.0, 4.0),
                up: shot(-50.0, 17.0, 4.0),
                down: shot(50.0, 17.0, 4.0),
                straight: shot(0.0, 18.0, 3.8),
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
                    forward_up: flair([205.0; 2], -400.0, [210.0, 20.0, 40.0]),
                    forward_down: flair([155.0; 2], 0.0, [150.0, 20.0, 0.0]),
                    up: flair([230.0; 2], -400.0, [250.0, -60.0, 10.0]),
                    down: flair([130.0; 2], -400.0, [110.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [true, false],
            linger_at: 0x12,
            linger_step: 0.1,
        },
        high: HighThrow {
            cry: cry(0x11, 4, 7),
            hand: [[20.0, 0.0], [20.0, 0.0]],
            height: -20.0,
            flight: [14.0, 25.0],
            reach: 320.0,
            angle: 25.0,
            momentum_angle: [20.0, 25.0],
            lift: [15.0, 7.0],
            weight: 1.5,
            spin: 11.0,
            wake: [[-45.0, -60.0], [225.0, 60.0]],
            mirrored_spray: [true, false],
            linger_at: 0x15,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[30.0, -30.0], [30.0, 30.0]],
            slant: [50.0, 60.0],
            turn: Turn::Offset([4.0, 2.0, 0.8]),
            spin_speed: 18.0,
            weight: 3.0,
            spin: 10.0,
            resets_settle: [true, false],
            inward: false,
            p1_reversed: [false, true],
            p1_mirrors_momentum: [true, true],
            p1_up_past_half_turn: false,
            wake: [[0.0, -20.0], [180.0, 20.0]],
            mirrored_spray: [true, false],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [50.0; 2],
            rise: 0.0,
            angle: 20.0,
            speed: 14.0,
            drop: -9.5,
            weight: 1.5,
            spin: 8.0,
            resets_settle: [true, false],
            spray_at: 1.0,
            mirrored_spray: [true, false],
            p1_mirrors_wake: true,
            open_from: None,
        },
        super_reach: [[40.0, 50.0], [40.0, 50.0]],
        super_rise: 0.0,
        super_air_rise: 0.0,
        super_linger_at: 0x12,
        p1_super_flair: SuperFlair::Turned,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 1.9,
        goal_slack: 5.0,
        p1_goal_rescales: [true; 2],
        cpu_dashes_blind: false,
        slide_unscales: [false, false],
        slide_reads_last: true,
        parry: Parry {
            opens: 0,
            closes: 9,
            last: 0x12,
            catch_box: Around::new(-0x2b, -0x41, 0x2b, 0xf),
            scatter: 40,
            lift: 0.45,
            decay: 0.3,
            hit_silences: false,
            spray: [ParrySpray::LeftReversed, ParrySpray::Right],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(160.0, -20.0), (200.0, -10.0)]],
            halo: [80.0, 80.0],
            p1_turned: true,
            p1_flash_stays: false,
            p1_halo_varies: false,
            p1_glows_stay: false,
            p1_smoke_dy: 20.0,
        },
        knocked_loop: None,
        grounded_trail: [true, true],
        reception_skid: Some(Skid {
            front: [30.0, 25.0],
            back: [-30.0, 0.0],
        }),
        hit_gains: 2,
    },
    pose: Some(Pose {
        win_flash_at: 9,
        win_flash: [[-70.0, 5.0], [250.0, -5.0]],
    }),
    physics: Physics {
        margin: 27.0,
        air_control: None,
        landing_shakes: false,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.87,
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
        // Le joueur 1 se tient par sa position là où le joueur 0 l'est par sa
        // boîte, et son lancer de base ne le tient pas du tout.
        holds: Holds {
            common: [Hold::PAST, Hold::Position],
            base_throw: [Hold::Position, Hold::Free],
            throws: [Hold::Position, Hold::Position],
            relaunch: [Hold::REACHED, Hold::REACHED],
            parry: [Hold::Position, Hold::Position],
            holding: [Hold::PAST, Hold::Position],
            parried: [Hold::REACHED, Hold::REACHED],
            air_catch: [Hold::REACHED, Hold::REACHED],
            bounce: [Hold::REACHED, Hold::REACHED],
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
    use crate::engine::fighter::brain::control;
    use crate::engine::fighter::resolve::resolve_move;
    use crate::engine::fighter::{hit, side};
    use crate::engine::{Match, disc_brain, stage};
    use crate::input::Buttons;

    fn arena() -> Match {
        let mut m = Match::new(players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        for (p, x) in m.players.iter_mut().zip([150.0, 490.0]) {
            p.x = x;
            (p.y, p.z) = (280.0, 0.0);
            (p.state, p.substate) = (0, 0);
        }
        m
    }

    /// Les entrées d'une image, l'une après l'autre, en tenue.
    fn press(m: &mut Match, j: usize, steps: &[Buttons]) {
        for &b in steps {
            m.input[j] = b;
            resolve_move(m, 0x15, j);
        }
    }

    const UP: Buttons = Buttons { up: true, ..NONE };
    const RIGHT: Buttons = Buttons {
        right: true,
        ..NONE
    };
    const LEFT: Buttons = Buttons { left: true, ..NONE };
    const C: Buttons = Buttons { c: true, ..NONE };
    const NONE: Buttons = Buttons {
        up: false,
        down: false,
        left: false,
        right: false,
        a: false,
        b: false,
        c: false,
        start: false,
    };

    #[test]
    fn haut_avant_c_lance_la_spirale_de_chaque_cote() {
        for (j, ahead) in [(0, RIGHT), (1, LEFT)] {
            let mut m = arena();
            m.players[j].anim_phase = 30.0;
            press(&mut m, j, &[UP, ahead, C]);
            let p = &m.players[j];
            assert_eq!((p.state, p.anim_phase, p.facing_scale), (0x65, 5.0, 0.0));
        }
    }

    #[test]
    fn arriere_avant_c_lance_le_super_jauge_pleine() {
        let mut m = arena();
        m.players[0].anim_phase = 100.0;
        press(&mut m, 0, &[LEFT, RIGHT, C]);
        assert_eq!((m.players[0].state, m.players[0].anim_phase), (0x8c, 0.0));
    }

    #[test]
    fn sans_jauge_c_en_tenue_lance_a_pleine_charge() {
        let mut m = arena();
        m.players[0].anim_phase = 10.0;
        press(&mut m, 0, &[C]);
        let p = &m.players[0];
        assert_eq!((p.state, p.facing_scale, p.anim_phase), (0x28, 2.0, 10.0));
    }

    /// Le disque du créneau n'a jamais qu'une direction à la fois, et avance
    /// vers l'adversaire.
    #[test]
    fn le_creneau_tourne_a_angle_droit() {
        for (rate, s) in [(0.0, 1.0), (10.0, -1.0)] {
            let mut m = arena();
            let d = &mut m.disc;
            (d.state, d.settle_timer, d.spin_rate, d.field_10) = (0x82, 2, rate, 8.0);
            (d.x, d.y, d.z, d.vy) = (320.0, 280.0, -10.0, 14.0);
            let mut turns = 0;
            let mut last = (d.vx, d.vy);
            for _ in 0..32 {
                disc_brain::update(&mut m);
                let d = &m.disc;
                assert!(d.vx == 0.0 || d.vy == 0.0);
                turns += i32::from(last != (d.vx, d.vy));
                last = (d.vx, d.vy);
            }
            assert_eq!(turns, 4);
            assert!(0.0 < (m.disc.x - 320.0) * s);
        }
    }

    #[test]
    fn la_frappe_en_saut_rebondit_de_moins_en_moins() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vz) = (0x83, 320.0, 280.0, -5.0, -15.0);
        (d.field_58, d.gravity) = (1.0, 1.4);
        disc_brain::update(&mut m);
        assert!(m.sounds.flush().contains(&0xad));
        // La pesanteur s'applique dans la même image.
        assert!((m.disc.vz - 15.6).abs() < 1e-4);
        assert!((m.disc.field_58 - 0.8).abs() < 1e-6);
    }

    #[test]
    fn le_super_vide_la_jauge_de_son_lanceur() {
        for (speed, j) in [(10.0, 0), (-10.0, 1)] {
            let mut m = arena();
            m.players[0].anim_phase = 50.0;
            m.players[1].anim_phase = 50.0;
            (m.disc.state, m.disc.x, m.disc.y) = (0x85, 320.0, 280.0);
            m.disc.spin_speed = speed;
            disc_brain::update(&mut m);
            assert_eq!(m.players[j].anim_phase, 0.0);
            assert_eq!(m.players[1 - j].anim_phase, 50.0);
            assert!(m.disc.uncatchable);
        }
    }

    #[test]
    fn la_toucher_rapporte_deux_fois() {
        for (hit, expected) in [(hit::get_hit_once as fn(&mut Match, usize), 20.0), (hit::get_hit, 40.0)] {
            let mut m = arena();
            let p = &mut m.players[0];
            p.body_box = [130, 260, 170, 300];
            let d = &mut m.disc;
            (d.state, d.x, d.y, d.z) = (1, 150.0, 280.0, -10.0);
            d.hitbox = [132, 262, 168, 298];
            hit(&mut m, 0);
            assert_eq!(m.players[1].anim_phase, expected);
        }
    }

    /// Chaque coup joué jusqu'au bout, par chaque joueur puis par
    /// l'ordinateur, avec le disque qu'il lance : tous leurs effets ont leur
    /// place, et le disque part vers l'adversaire.
    #[test]
    fn chaque_coup_se_joue_jusqu_au_bout() {
        let strikes = [
            (100, 0x81),
            (0x65, 0x81),
            (0x6e, 0x82),
            (0x78, 0x83),
            (0x8c, 0x85),
            (0x96, 0x84),
        ];
        for (state, launched) in strikes {
            for (j, cpu) in [(0, false), (1, false), (1, true)] {
                let mut m = arena();
                m.p1_cpu = cpu;
                m.disc.field_10 = 8.0;
                let p = &mut m.players[j];
                (p.state, p.substate, p.anim_phase, p.facing_scale) = (state, 0, 100.0, 1.0);
                // Les deux coups du rattrapage se jouent en l'air.
                p.z = if matches!(state, 0x78 | 0x96) { -80.0 } else { 0.0 };
                let mut seen = false;
                for _ in 0..200 {
                    control(&mut m, j);
                    crate::engine::fighter::physics::physics(&mut m, j);
                    disc_brain::update(&mut m);
                    m.age_effects();
                    if !seen && m.disc.state == launched {
                        seen = true;
                        let ahead = (m.disc.x - m.players[j].x) * side(j);
                        assert!(0.0 < ahead, "état {state:#x}, joueur {j}");
                    }
                }
                assert!(seen, "état {state:#x}, joueur {j}");
                assert_ne!(m.players[j].state, state);
                assert!(m.disc.x.is_finite() && m.disc.y.is_finite());
            }
        }
    }

    /// Paré, le super repart, puis revient sur celui qui l'a paré.
    #[test]
    fn le_super_pare_revient() {
        let mut m = arena();
        m.players[1].anim_phase = 50.0;
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.spin_angle) = (0x86, 150.0, 280.0, -10.0);
        disc_brain::update(&mut m);
        assert_eq!(m.players[1].anim_phase, 0.0);
        assert!(14.0 < m.disc.vx && m.disc.spin_speed == 60.0);
        for _ in 0..40 {
            disc_brain::update(&mut m);
        }
        assert!(m.disc.vx < 0.0);
    }
}
