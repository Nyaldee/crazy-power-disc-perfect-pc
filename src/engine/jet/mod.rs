//! jet, la sorte 1 : ses commandes, ses coups spéciaux ([`specials`],
//! [`commands`], [`physics`]), ceux de son ordinateur ([`cpu`]) et ce que le
//! moteur commun ([`crate::engine::fighter`]) a besoin de savoir de lui. Ses
//! fonctions dans le jeu : le cerveau `FUN_005349b0` (joueur 0),
//! `FUN_0054cc60` (joueur 1) et `FUN_005643e0` (ordinateur), la lecture des
//! entrées `FUN_00548ee0` et `FUN_00560930`, la décision de l'ordinateur
//! `FUN_00574b20`, la physique `FUN_005457d0` et `FUN_0055d1c0`.

pub mod commands;
pub mod cpu;
pub mod physics;
pub mod specials;

use super::fighter::{
    Aims, Around, Catch, CatchSpray, Charge, ChargedThrow, CurveThrow, Dive, HighThrow, Hold, Holds,
    Jump, JumpFlash, Lob, Moves, P1DiveTrail, P1DiveWalls, P1Strays, Parry, ParrySpray, Physics, Pose, Profile, Ready,
    Receive, Resolve, Skid, SnapThrow, SuperFlair, Throws, Turn, Voices, Wall, ONE_RING, SOUNDS,
    cry, flair, shot,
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

/// Les huit blocs de commande de jet pour le joueur 0, tels que
/// `FUN_005346c0` les remplit.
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
        window: 15,
        seq: &[UP | LEFT, RIGHT, A],
    },
    CommandBlock {
        window: 15,
        seq: &[DOWN | LEFT, RIGHT, A],
    },
    CommandBlock {
        window: 10,
        seq: &[C],
    },
    CommandBlock {
        window: 20,
        seq: &[DOWN, UP, C],
    },
    CommandBlock {
        window: 20,
        seq: &[LEFT, RIGHT, C],
    },
    CommandBlock {
        window: 10,
        seq: &[RIGHT],
    },
];

/// Les mêmes pour le joueur 1 (`FUN_0054c970`), gauche et droite échangées.
/// Le jeu n'y laisse à A qu'une fenêtre de 2 images, contre 10 au joueur 0.
pub const COMMANDS_P1: [CommandBlock; 8] = [
    CommandBlock {
        window: 10,
        seq: &[B],
    },
    CommandBlock {
        window: 2,
        seq: &[A],
    },
    CommandBlock {
        window: 15,
        seq: &[UP | RIGHT, LEFT, A],
    },
    CommandBlock {
        window: 15,
        seq: &[DOWN | RIGHT, LEFT, A],
    },
    CommandBlock {
        window: 10,
        seq: &[C],
    },
    CommandBlock {
        window: 20,
        seq: &[DOWN, UP, C],
    },
    CommandBlock {
        window: 20,
        seq: &[RIGHT, LEFT, C],
    },
    CommandBlock {
        window: 10,
        seq: &[LEFT],
    },
];

/// Les deux joueurs jet, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue jet dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 1,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x14, -0x19, 0x14, 0xf),
    reach_box: Around::new(-0x1e, -0x1e, 0x1e, 0x1e),
    ready: Ready {
        catch_box: Around::new(-0x28, -0x32, 0x28, 0x25),
        halts: false,
        idle_cycle: Some(0x1f),
        run_cycle: Some(0x27),
        idle_push: 0.8,
        run_push: 1.2,
        recovery: 3,
    },
    catch: Catch {
        push_scale: 0.28,
        anim_rates: [0.5, 0.4, 0.5],
        spray: [CatchSpray::Right; 2],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x10,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x1f,
        counts_late: false,
        catch_momentum: [0.15, 0.15, 0.05],
        p1_flash: JumpFlash::Mirrored,
        glide: None,
        resume: (0xb, 0xd),
    },
    dive: Some(Dive {
        mode: 0x3c,
        frames: 0xe,
        vulnerable: [1..10, 1..10],
        catch_boxes: [
            Around::new(-0x50, -0x28, 0, 0x28),
            Around::new(0, -0x28, 0x50, 0x28),
            Around::new(-0x28, -0x50, 0x28, 0),
            Around::new(-0x28, 0, 0x28, 0x50),
            Around::new(-0x46, -0x46, 0, 0),
            Around::new(0, -0x46, 0x46, 0),
            Around::new(-0x46, 0, 0, 0x46),
            Around::new(0, 0, 0x46, 0x46),
        ],
        catch_until: 0xb,
        anim_rate: 0.2,
        brake: 0.7,
        receptions: [0x38, 0x37, 0x39, 0x3a, 0x39, 0x39, 0x3a, 0x3a],
        push: 1.5,
        whirl: None,
        p1_brakes_forward: false,
    }),
    p1_dive_trail: P1DiveTrail::MIRRORED,
    resolve: Resolve {
        run_speed: 5.0,
        jump_lift: [12.0, 11.5],
        jump_speed: 3.0,
        dive_speed: 22.0,
        relaunch_keep: 0.4,
        relaunch_lift: 2.0,
        super_limit: 1.57,
        dash_speed: 10.0,
        steer_modes: 0x33..0x3d,
        steer_cone: 30.0,
        steer_speed: 6.0,
        steer_lift: 11.0,
        // Jet ne plane pas : il n'ouvre jamais ce mode.
        glide_halts: [false; 2],
        hold_special: 0x82,
        special_scale: Some([1.0, 0.0]),
        p1_curve_pays_first: true,
        stop_keeps_substate: false,
    },
    charge: Charge {
        starts: 2,
        base: 1.55,
        max: 2.2,
        weak: 1.59,
        spent: 0.0,
    },
    voices: Voices {
        sounds: SOUNDS,
        shout: [0x39, 0x3a],
        super_shout: true,
        parry: [&[0x3b]; 2],
        knocked: 0x48,
        victory: [0x46, 0x47],
    },
    throws: Throws {
        shout_first: true,
        p1_strays: P1Strays { states: &[0x2e], cpu: false },
        lob: Lob {
            height: -20.0,
            hand: [[10.0, -10.0]; 2],
            snap_hand: 40.0,
            slope: 2.5,
            frames: 55.0,
            vz: 9.0,
            gravity: 0.36363637,
            counts_first: false,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([45.0, 0.0]),
            resets_settle: [true, false],
            shots: Aims {
                forward_up: shot(-30.0, 18.0, 4.2),
                forward_down: shot(30.0, 18.0, 4.2),
                up: shot(-55.0, 18.0, 4.2),
                down: shot(55.0, 18.0, 4.2),
                straight: shot(0.0, 20.0, 4.0),
            },
            lift: 10.0,
            // Le tir avant-bas pose sa traînée sur le disque, et non 400 en
            // arrière ; le joueur 1 tourne son sillage avant-haut comme
            // l'avant-bas.
            flair: [
                Aims {
                    forward_up: flair([-30.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([30.0; 2], 0.0, [30.0, -20.0, 0.0]),
                    up: flair([-55.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([55.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([210.0; 2], -400.0, [150.0, 20.0, 40.0]),
                    forward_down: flair([150.0; 2], 0.0, [150.0, 20.0, 0.0]),
                    up: flair([235.0; 2], -400.0, [-110.0, -60.0, 10.0]),
                    down: flair([125.0; 2], -400.0, [110.0, 0.0, 10.0]),
                    straight: flair([180.0; 2], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [false, true],
            linger_at: 0xf,
            linger_step: 0.1,
        },
        high: HighThrow {
            cry: cry(0x11, 3, 7),
            hand: [[50.0, -10.0]; 2],
            height: -20.0,
            flight: [14.0, 23.0],
            reach: 300.0,
            angle: 15.0,
            momentum_angle: [20.0; 2],
            lift: [10.0, 4.0],
            weight: 2.5,
            spin: 13.0,
            wake: [[-45.0, -60.0], [-135.0, 60.0]],
            mirrored_spray: [false, true],
            linger_at: 0x15,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[60.0, -30.0], [30.0, 30.0]],
            slant: [0.0, -20.0],
            turn: Turn::Offset([2.5, 1.0, 0.6]),
            spin_speed: 17.0,
            weight: 2.0,
            spin: 10.0,
            resets_settle: [true, false],
            inward: false,
            p1_reversed: [false, true],
            p1_mirrors_momentum: [true, true],
            p1_up_past_half_turn: false,
            wake: [[0.0, -20.0], [0.0, -20.0]],
            mirrored_spray: [false; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [80.0; 2],
            rise: 0.0,
            angle: 18.0,
            speed: 14.5,
            drop: -9.0,
            weight: 2.5,
            spin: 7.0,
            resets_settle: [true, false],
            spray_at: 1.1,
            mirrored_spray: [false; 2],
            p1_mirrors_wake: true,
            open_from: None,
        },
        super_reach: [[45.0, 80.0]; 2],
        super_rise: 0.0,
        super_air_rise: 0.0,
        super_linger_at: 0xf,
        p1_super_flair: SuperFlair::Turned,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 1.5,
        goal_slack: 6.0,
        p1_goal_rescales: [true; 2],
        cpu_dashes_blind: true,
        slide_unscales: [false, true],
        slide_reads_last: false,
        parry: Parry {
            opens: 0,
            closes: 9,
            last: 0x12,
            catch_box: Around::new(-0x2d, -0x32, 0x2d, 0x28),
            scatter: 20,
            lift: 0.5,
            decay: 0.6,
            hit_silences: false,
            spray: [ParrySpray::Right; 2],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(160.0, -20.0), (-160.0, -10.0)]],
            halo: [80.0, 80.0],
            p1_turned: true,
            p1_flash_stays: false,
            p1_halo_varies: false,
            p1_glows_stay: false,
            p1_smoke_dy: 20.0,
        },
        knocked_loop: None,
        grounded_trail: [true; 2],
        reception_skid: None,
        hit_gains: 1,
    },
    pose: Some(Pose {
        win_flash_at: 9,
        win_flash: [[-70.0, 5.0], [-110.0, -5.0]],
    }),
    physics: Physics {
        margin: 30.0,
        air_control: None,
        landing_shakes: false,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.9,
        p1_dive_walls: P1DiveWalls::GOAL_SHAKES,
        relaunch_lands_aloud: false,
        air_catch_lands_aloud: true,
        p1_air_catch_overruns: false,
        p1_mirrors_skids: true,
        slide_skid: Skid {
            front: [40.0, -13.0],
            back: [-40.0, 16.0],
        },
        parried_skid: Skid {
            front: [40.0, -13.0],
            back: [-40.0, 16.0],
        },
        // Le joueur 1 de jet se tient par sa position là où le joueur 0 se
        // tient par sa boîte, et rebondit entre des côtés stricts.
        holds: Holds {
            common: [Hold::PAST; 2],
            base_throw: [Hold::PAST, Hold::Position],
            throws: [Hold::PAST, Hold::Position],
            relaunch: [Hold::REACHED, Hold::REACHED],
            parry: [Hold::PAST, Hold::Position],
            holding: [Hold::PAST, Hold::Position],
            parried: [Hold::REACHED, Hold::REACHED],
            air_catch: [Hold::REACHED, Hold::REACHED],
            bounce: [
                Hold::REACHED,
                Hold::Reach {
                    reached_x: false,
                    reached_y: true,
                },
            ],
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
