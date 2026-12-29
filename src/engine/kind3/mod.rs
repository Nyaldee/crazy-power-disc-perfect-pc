//! La sorte 3 (feuilles `D_*`) : ses commandes, ses coups spéciaux
//! ([`specials`], [`commands`], [`physics`]), son plongeon ([`dive`]), ceux
//! de son ordinateur ([`cpu`]), les états du disque qu'ils lancent
//! ([`disc`]) et ce que le moteur commun ([`crate::engine::fighter`]) a
//! besoin de savoir d'elle. Ses fonctions dans le jeu : les commandes
//! `FUN_005947b0` (joueur 0) et `FUN_005ac770` (joueur 1), le cerveau
//! `FUN_00594aa0`, `FUN_005aca60` et `FUN_005c3ec0` (ordinateur), la lecture
//! des entrées `FUN_005a8c70` et `FUN_005c03c0`, la décision de l'ordinateur
//! `FUN_005d4570`, la physique `FUN_005a57c0` et `FUN_005bcf20`.
//!
//! Elle est lente et lourde : elle court et plonge moins vite que jet, mais
//! ses lancers partent plus fort, et sa jauge se paie cher. Elle plane en
//! fin de saut sans s'y diriger, et sa réception secoue l'écran.
//!
//! Son dessin est dans [`crate::body::kind3`].

pub mod commands;
pub mod cpu;
pub mod disc;
pub mod dive;
pub mod physics;
pub mod specials;

use super::fighter::{
    Aims, Around, Catch, CatchSpray, Charge, ChargedThrow, CurveThrow, Glide, GlideWays, HighThrow,
    Hold, Holds, Jump, JumpFlash, Lob, Moves, P1DiveTrail, P1DiveWalls, P1Strays, Parry, ParrySpray, Physics, Pose, Profile,
    Ready, Receive, Resolve, Skid, SnapThrow, Steering, SuperFlair, Throws, Turn, Voices, Wall,
    ONE_RING, SOUNDS, cry, flair, shot,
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

/// Un bloc de commande ; la sorte 3 leur laisse à tous 10 images.
const fn block(seq: &'static [i32]) -> CommandBlock {
    CommandBlock { window: 10, seq }
}

/// Les blocs de commande du joueur 0, tels que `FUN_005947b0` les remplit.
/// Le dernier (l'avant seul) n'est cherché nulle part.
pub const COMMANDS: [CommandBlock; 8] = [
    block(&[B]),
    block(&[A]),
    block(&[UP | LEFT, RIGHT, A]),
    block(&[DOWN | LEFT, RIGHT, A]),
    block(&[C]),
    block(&[DOWN, UP, C]),
    block(&[LEFT, RIGHT, C]),
    block(&[RIGHT]),
];

/// Les mêmes pour le joueur 1 (`FUN_005ac770`), gauche et droite échangées.
pub const COMMANDS_P1: [CommandBlock; 8] = [
    block(&[B]),
    block(&[A]),
    block(&[UP | RIGHT, LEFT, A]),
    block(&[DOWN | RIGHT, LEFT, A]),
    block(&[C]),
    block(&[DOWN, UP, C]),
    block(&[RIGHT, LEFT, C]),
    block(&[LEFT]),
];

/// Les deux joueurs de la sorte 3, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 3 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 3,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x19, -0x21, 0x19, 0x11),
    reach_box: Around::new(-0x23, -0x23, 0x23, 0x23),
    ready: Ready {
        catch_box: Around::new(-0x2d, -0x37, 0x2d, 0x28),
        halts: false,
        idle_cycle: Some(0x31),
        run_cycle: Some(0x31),
        idle_push: 0.5,
        run_push: 0.8,
        recovery: 2,
    },
    catch: Catch {
        push_scale: 0.2,
        anim_rates: [0.6, 0.5, 0.6],
        spray: [CatchSpray::Right; 2],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x10,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x1f,
        counts_late: true,
        catch_momentum: [0.2, 0.2, 0.05],
        p1_flash: JumpFlash::Mirrored,
        glide: Some(Glide {
            after: 0xf,
            steering: Steering::Mode(99999),
            ways: GlideWays::Mirrored,
        }),
        resume: (0xb, 0xd),
    },
    dive: None,
    p1_dive_trail: P1DiveTrail { triples_dust: true, ..P1DiveTrail::DIAGONALS },
    resolve: Resolve {
        run_speed: 2.6,
        jump_lift: [10.0, 10.0],
        jump_speed: 1.5,
        dive_speed: 9.5,
        relaunch_keep: 0.3,
        relaunch_lift: 4.0,
        super_limit: 2.0,
        dash_speed: 8.0,
        steer_modes: 0x33..0x3d,
        steer_cone: 20.0,
        steer_speed: 4.0,
        steer_lift: 9.0,
        glide_halts: [false; 2],
        hold_special: 100,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: true,
    },
    charge: Charge {
        starts: 2,
        base: 2.0,
        max: 3.0,
        weak: 2.04,
        spent: -0.8,
    },
    voices: Voices {
        sounds: SOUNDS,
        shout: [0x75, 0x76],
        super_shout: false,
        parry: [&[0x77], &[]],
        knocked: 0x83,
        victory: [0x81, 0x82],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[0x2e], cpu: true },
        lob: Lob {
            height: -20.0,
            hand: [[10.0, 0.0]; 2],
            snap_hand: 40.0,
            slope: 1.5,
            frames: 50.0,
            vz: 4.0,
            gravity: 0.2,
            counts_first: true,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([90.0, 0.0]),
            resets_settle: [true, false],
            shots: Aims {
                forward_up: shot(-15.0, 22.0, 4.5),
                forward_down: shot(15.0, 22.0, 4.5),
                up: shot(-30.0, 22.0, 4.5),
                down: shot(30.0, 22.0, 4.5),
                straight: shot(0.0, 24.0, 4.5),
            },
            lift: 8.0,
            // Le tir avant-bas pose sa traînée sur le disque, et non 400 en
            // arrière.
            flair: [
                Aims {
                    forward_up: flair([-15.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([15.0; 2], 0.0, [30.0, -20.0, 0.0]),
                    up: flair([-30.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([30.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([-15.0, 195.0], -400.0, [210.0, 20.0, 40.0]),
                    forward_down: flair([15.0, 165.0], 0.0, [150.0, 20.0, 0.0]),
                    up: flair([-30.0, 210.0], -400.0, [250.0, -60.0, 10.0]),
                    down: flair([30.0, 150.0], -400.0, [110.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [false, false],
            linger_at: 0x12,
            linger_step: 0.1,
        },
        high: HighThrow {
            cry: cry(0x11, 4, 7),
            hand: [[70.0, 0.0]; 2],
            height: -20.0,
            flight: [10.0, 20.0],
            reach: 280.0,
            angle: 20.0,
            momentum_angle: [20.0; 2],
            lift: [9.0, 3.0],
            weight: 3.0,
            spin: 14.0,
            wake: [[-45.0, -60.0], [225.0, 60.0]],
            mirrored_spray: [false, false],
            linger_at: 0x15,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[40.0, -50.0], [40.0, 50.0]],
            slant: [-45.0, -15.0],
            turn: Turn::Offset([2.0, 1.0, 0.4]),
            spin_speed: 22.0,
            weight: 3.5,
            spin: 6.0,
            resets_settle: [true, false],
            inward: false,
            p1_reversed: [false, true],
            p1_mirrors_momentum: [false, true],
            p1_up_past_half_turn: false,
            wake: [[0.0, -20.0], [180.0, 20.0]],
            mirrored_spray: [false; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [80.0; 2],
            rise: 0.0,
            angle: 15.0,
            speed: 21.0,
            drop: -10.0,
            weight: 3.5,
            spin: 4.0,
            resets_settle: [true, false],
            spray_at: 1.1,
            mirrored_spray: [false; 2],
            p1_mirrors_wake: true,
            open_from: None,
        },
        super_reach: [[90.0, 80.0]; 2],
        super_rise: 0.0,
        super_air_rise: 0.0,
        super_linger_at: 0x12,
        p1_super_flair: SuperFlair::Turned,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 1.0,
        goal_slack: 8.0,
        p1_goal_rescales: [true; 2],
        cpu_dashes_blind: true,
        slide_unscales: [false, false],
        slide_reads_last: false,
        parry: Parry {
            opens: 0,
            closes: 9,
            last: 0x12,
            catch_box: Around::new(-0x37, -0x3c, 0x37, 0x28),
            scatter: 10,
            lift: 0.4,
            decay: 0.8,
            hit_silences: false,
            spray: [ParrySpray::Right; 2],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(160.0, -20.0), (200.0, -10.0)]],
            halo: [80.0, 100.0],
            p1_turned: true,
            p1_flash_stays: false,
            p1_halo_varies: false,
            p1_glows_stay: false,
            p1_smoke_dy: 20.0,
        },
        knocked_loop: None,
        grounded_trail: [false, true],
        reception_skid: None,
        hit_gains: 1,
    },
    pose: Some(Pose {
        win_flash_at: 9,
        win_flash: [[-70.0, 5.0], [250.0, -5.0]],
    }),
    physics: Physics {
        margin: 35.0,
        air_control: None,
        landing_shakes: true,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.94,
        p1_dive_walls: P1DiveWalls::GOAL_SHAKES,
        relaunch_lands_aloud: true,
        air_catch_lands_aloud: false,
        p1_air_catch_overruns: false,
        p1_mirrors_skids: true,
        slide_skid: Skid {
            front: [40.0, 13.0],
            back: [-40.0, -10.0],
        },
        parried_skid: Skid {
            front: [40.0, -13.0],
            back: [-40.0, 16.0],
        },
        // Les deux joueurs se tiennent pareil, par leur position pendant les
        // lancers et la parade.
        holds: Holds {
            common: [Hold::PAST; 2],
            base_throw: [Hold::Position, Hold::Position],
            throws: [Hold::Position, Hold::Position],
            relaunch: [Hold::REACHED, Hold::REACHED],
            parry: [Hold::Position, Hold::Position],
            holding: [Hold::PAST, Hold::PAST],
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fighter::brain::control;
    use crate::engine::fighter::physics::physics;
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

    fn c() -> Buttons {
        Buttons {
            c: true,
            ..Buttons::default()
        }
    }

    #[test]
    fn la_frappe_coute_40_de_jauge() {
        let mut m = arena();
        m.players[0].anim_phase = 30.0;
        m.input[0] = c();
        resolve_move(&mut m, 0, 0);
        assert_eq!(m.players[0].state, 0x62, "jauge trop basse : figée");
        let mut m = arena();
        m.players[0].anim_phase = 50.0;
        m.input[0] = c();
        resolve_move(&mut m, 0, 0);
        assert_eq!((m.players[0].state, m.players[0].anim_phase), (0x6e, 10.0));
    }

    #[test]
    fn c_en_tenue_lance_le_tir_rasant() {
        let mut m = arena();
        m.players[0].anim_phase = 50.0;
        m.input[0] = c();
        resolve_move(&mut m, 0x15, 0);
        assert_eq!((m.players[0].state, m.players[0].anim_phase), (100, 20.0));
    }

    /// Un disque lancé droit sur le joueur 0, dans sa boîte de plongeon.
    fn diving_into_disc(substate: i32) -> Match {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.substate) = (0x16, substate);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vx) = (1, 190.0, 280.0, -10.0, -10.0);
        d.hitbox = [172, 262, 208, 298];
        d.momentum = [-10.0, 0.0, 10.0];
        m
    }

    #[test]
    fn le_plongeon_pare_d_abord_puis_rattrape() {
        let mut m = diving_into_disc(0);
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 0x35, "paré");
        assert!(matches!(m.disc.state, 0x14 | 0x15));
        let mut m = diving_into_disc(4);
        control(&mut m, 0);
        assert_eq!((m.players[0].state, m.disc.state), (0x34, 6), "rattrapé");
    }

    #[test]
    fn le_plongeon_finit_en_reprise_dans_une_secousse() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.substate) = (0x16, 0xf);
        control(&mut m, 0);
        let p = &m.players[0];
        assert_eq!((p.state, p.substate, m.shake_a), (10, 4, 4));
    }

    #[test]
    fn elle_plane_sans_se_diriger() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.substate) = (9, 20);
        control(&mut m, 0);
        assert_eq!((m.players[0].state, m.players[0].substate), (9, 21));
    }

    #[test]
    fn le_tir_droit_eclate_contre_le_filet() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vx) = (0x76, 300.0, 280.0, -10.0, 35.0);
        disc_brain::update(&mut m);
        let d = &m.disc;
        assert_eq!((d.state, d.vx, d.vz), (0x99, 35.0 * 0.05, 4.0));
        assert_eq!((m.bump_net, m.timer), (0x1e, 6));
    }

    #[test]
    fn le_super_creuse_un_cratere_une_seconde() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vz) = (0x79, 450.0, 280.0, -5.0, -10.0);
        disc_brain::update(&mut m);
        assert_eq!((m.disc.state, m.disc.z), (0x7a, 0.0));
        for _ in 0..59 {
            disc_brain::update(&mut m);
        }
        assert_eq!(m.disc.state, 0x7a);
        disc_brain::update(&mut m);
        assert_eq!((m.disc.state, m.disc.settle_timer), (0x16, 2));
    }

    #[test]
    fn le_rebond_du_lob_renverse_l_adversaire() {
        let mut m = arena();
        let (x, y) = (490, 280);
        m.players[1].body_box = [x - 25, y - 33, x + 25, y + 17];
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vz, d.gravity) = (0x7c, 400.0, 280.0, -1.0, 10.0, 0.2);
        d.field_58 = 0.0;
        disc_brain::update(&mut m);
        let p = &m.players[1];
        assert_eq!((p.state, p.knock_x, p.knock_z), (0x3c, 10.0, 25.0));
        assert_eq!((m.freeze, m.disc.settle_timer), (10, 5));
        assert!(m.disc.uncatchable);
    }

    #[test]
    fn sa_reception_secoue_l_ecran() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.substate, p.z, p.speed) = (0xb, 10, -0.1, 0.0);
        physics(&mut m, 0);
        assert_eq!((m.players[0].state, m.shake_a, m.shake_b), (10, 4, 4));
    }
}
