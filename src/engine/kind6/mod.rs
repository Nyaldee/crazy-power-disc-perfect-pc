//! La sorte 6 : ses commandes, ses coups spéciaux
//! ([`specials`], [`commands`], [`physics`]), ceux de son ordinateur
//! ([`cpu`]), son plongeon ([`dive`]), les éclats de ses lancers
//! ([`throws`]), les états du disque qu'ils lancent ([`disc`]), ses
//! projectiles ([`missiles`], [`shells`]) et ce que le moteur commun
//! ([`crate::engine::fighter`]) a besoin de savoir d'elle. Ses fonctions
//! dans le jeu : les commandes `FUN_006ac960` (joueur 0) et `FUN_006c9920`
//! (joueur 1), le cerveau `FUN_006acdf0`, `FUN_006c9db0` et `FUN_006e5ca0`
//! (ordinateur), la lecture des entrées `FUN_006c5b60` et `FUN_006e1ee0`, la
//! décision de l'ordinateur `FUN_006fa930` (sa parade `FUN_006ffa80`), la
//! physique `FUN_006c25a0` et `FUN_006de940`, le coup reçu `FUN_006c1ca0`.
//!
//! Elle se bat à l'artillerie : rayon, missiles, obus sur une mire. Ses
//! lancers la font reculer, son plongeon pare d'abord le disque, et elle
//! peut entrer en surrégime ([`specials::after`]).
//!
//! Son dessin est dans [`crate::body::kind6`], sur ses feuilles `B_*`.

pub mod commands;
pub mod cpu;
pub mod disc;
pub mod dive;
pub mod missiles;
pub mod physics;
pub mod shells;
pub mod specials;
pub mod throws;

use super::fighter::{
    Aims, Around, Catch, CatchSpray, Charge, ChargedThrow, CurveThrow, Glide, GlideWays, HighThrow,
    Hold, Holds, Jump, JumpFlash, Lob, Moves, P1DiveTrail, P1DiveWalls, P1Strays, Parry, ParrySpray, Physics, Profile, Ready,
    Receive, Resolve, Rings, Skid, SnapThrow, Sounds, Steering, SuperFlair, Throws, Turn, Voices,
    Wall, cry, flair, shot,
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

/// Les blocs de commande du joueur 0, tels que `FUN_006ac960` les remplit.
/// Les deux diagonales arrière puis avant avec C, et l'avant seul, ne sont
/// cherchés nulle part.
pub const COMMANDS: [CommandBlock; 11] = [
    block(10, &[B]),
    block(10, &[A]),
    block(20, &[UP | LEFT, RIGHT, A]),
    block(20, &[DOWN | LEFT, RIGHT, A]),
    block(10, &[C]),
    block(16, &[UP | LEFT, RIGHT, C]),
    block(16, &[DOWN | LEFT, RIGHT, C]),
    block(10, &[LEFT, RIGHT, C]),
    block(10, &[DOWN, UP, C]),
    block(0x50, &[RIGHT, UP, LEFT, DOWN, RIGHT, C]),
    block(10, &[RIGHT]),
];

/// Les mêmes pour le joueur 1 (`FUN_006c9920`), gauche et droite échangées.
pub const COMMANDS_P1: [CommandBlock; 11] = [
    block(10, &[B]),
    block(10, &[A]),
    block(20, &[UP | RIGHT, LEFT, A]),
    block(20, &[DOWN | RIGHT, LEFT, A]),
    block(10, &[C]),
    block(16, &[UP | RIGHT, LEFT, C]),
    block(16, &[DOWN | RIGHT, LEFT, C]),
    block(10, &[RIGHT, LEFT, C]),
    block(10, &[DOWN, UP, C]),
    block(0x50, &[LEFT, UP, RIGHT, DOWN, LEFT, C]),
    block(10, &[LEFT]),
];

/// Les deux joueurs de la sorte 6, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 6 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 6,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x19, -0x21, 0x19, 0x11),
    reach_box: Around::new(-0x28, -0x28, 0x28, 0x28),
    ready: Ready {
        catch_box: Around::new(-0x30, -0x41, 0x30, 0x23),
        halts: false,
        idle_cycle: None,
        run_cycle: None,
        idle_push: 0.6,
        run_push: 1.0,
        recovery: 3,
    },
    catch: Catch {
        push_scale: 0.31,
        anim_rates: [0.6, 0.5, 0.6],
        spray: [CatchSpray::LeftReversed, CatchSpray::RightReversed],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x10,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x1f,
        counts_late: true,
        catch_momentum: [0.1, 0.1, 0.04],
        p1_flash: JumpFlash::Raised,
        glide: Some(Glide {
            after: 0xf,
            steering: Steering::Mode(0x1f),
            ways: GlideWays::Single,
        }),
        resume: (0xb, 0xd),
    },
    // Le sien est dans [`dive`].
    dive: None,
    p1_dive_trail: P1DiveTrail::DIAGONALS,
    resolve: Resolve {
        run_speed: 3.0,
        jump_lift: [11.0, 11.0],
        jump_speed: 3.0,
        dive_speed: 15.0,
        relaunch_keep: 0.3,
        relaunch_lift: 4.0,
        super_limit: 1.4,
        dash_speed: 9.0,
        steer_modes: 0x33..0x3d,
        steer_cone: 30.0,
        steer_speed: 6.0,
        steer_lift: 11.0,
        glide_halts: [false; 2],
        hold_special: 100,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: true,
    },
    charge: Charge {
        starts: 2,
        base: 1.4,
        max: 2.0,
        weak: 1.44,
        spent: -0.7,
    },
    voices: Voices {
        sounds: Sounds {
            throw: [0xca, 0xcb, 0xcc],
            lob: [0xca, 0x13],
            catch: 0xcd,
            dash: 0xc9,
            landing: 200,
            crash: 200,
        },
        shout: [0xd3, 0xd4],
        super_shout: false,
        parry: [&[0xd5]; 2],
        knocked: 0xe1,
        victory: [0xd3, 0xd4],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[0x26, 0x27], cpu: true },
        lob: Lob {
            height: -20.0,
            hand: [[10.0, 0.0], [-10.0, 0.0]],
            snap_hand: 40.0,
            slope: 3.0,
            frames: 50.0,
            vz: 11.0,
            gravity: 0.48,
            counts_first: true,
        },
        charged: ChargedThrow {
            apart: true,
            cry: cry(0xb, 1, 5),
            hands: Aims {
                forward_up: [80.0, -20.0],
                forward_down: [80.0, -20.0],
                up: [45.0, -50.0],
                down: [45.0, 50.0],
                straight: [80.0, -20.0],
            },
            resets_settle: [true, false],
            shots: Aims {
                forward_up: shot(-15.0, 18.0, 6.5),
                forward_down: shot(15.0, 18.0, 6.5),
                up: shot(-45.0, 18.0, 6.5),
                down: shot(45.0, 18.0, 6.5),
                straight: shot(0.0, 20.0, 6.0),
            },
            lift: 10.0,
            // Le tir avant-bas pose sa traînée sur le disque, et non 400 en
            // arrière.
            flair: [
                Aims {
                    forward_up: flair([-15.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([15.0; 2], 0.0, [30.0, -20.0, 0.0]),
                    up: flair([-45.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([45.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([195.0; 2], -400.0, [210.0, 20.0, 40.0]),
                    forward_down: flair([15.0, 165.0], 0.0, [150.0, 20.0, 0.0]),
                    up: flair([225.0; 2], -400.0, [250.0, -60.0, 10.0]),
                    down: flair([135.0; 2], -400.0, [110.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [true; 2],
            linger_at: 0x11,
            linger_step: 0.15,
        },
        high: HighThrow {
            cry: cry(0xf, 4, 9),
            hand: [[55.0, -10.0], [55.0, -10.0]],
            height: -20.0,
            flight: [10.0, 22.0],
            reach: 260.0,
            angle: 20.0,
            momentum_angle: [20.0, 20.0],
            lift: [16.0, 8.0],
            weight: 5.0,
            spin: 15.0,
            wake: [[-45.0, -60.0], [225.0, 60.0]],
            mirrored_spray: [true; 2],
            linger_at: 0x15,
        },
        curve: CurveThrow {
            cry: cry(0xf, 4, 8),
            hands: [[60.0, -30.0], [60.0, 30.0]],
            slant: [15.0, 20.0],
            turn: Turn::Offset([4.0, 2.0, 0.8]),
            spin_speed: 18.0,
            weight: 6.0,
            spin: 10.0,
            resets_settle: [true, false],
            inward: false,
            p1_reversed: [true, true],
            p1_mirrors_momentum: [true, true],
            p1_up_past_half_turn: false,
            wake: [[0.0, -20.0], [180.0, 20.0]],
            mirrored_spray: [true; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 5),
            hand: [80.0; 2],
            rise: 0.0,
            angle: 10.0,
            speed: 15.0,
            drop: -11.5,
            weight: 3.0,
            spin: 7.0,
            resets_settle: [true, false],
            spray_at: 1.0,
            mirrored_spray: [true; 2],
            p1_mirrors_wake: false,
            open_from: None,
        },
        super_reach: [[80.0, 80.0], [80.0, 80.0]],
        super_rise: 20.0,
        super_air_rise: 0.0,
        super_linger_at: 0xf,
        p1_super_flair: SuperFlair::Turned,
        p0_super_strays: true,
        release: Some(throws::release),
    },
    receive: Receive {
        reflex_push: 1.4,
        goal_slack: 6.5,
        p1_goal_rescales: [true, false],
        cpu_dashes_blind: false,
        slide_unscales: [false, false],
        slide_reads_last: true,
        parry: Parry {
            opens: 0,
            closes: 9,
            last: 0x12,
            catch_box: Around::new(-0x37, -0x41, 0x37, 0x1e),
            scatter: 25,
            lift: 0.45,
            decay: 0.5,
            hit_silences: false,
            spray: [ParrySpray::LeftReversed; 2],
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
        hit_gains: 1,
    },
    // Ses éclats sont dans [`specials`].
    pose: None,
    physics: Physics {
        margin: 40.0,
        air_control: None,
        landing_shakes: true,
        landing_rings: Rings {
            count: 2,
            color: [1.0, 0.6, 0.0],
        },
        throw_recoil: Some(0.1),
        dive_drag: 0.93,
        p1_dive_walls: P1DiveWalls::GOAL_SHAKES,
        relaunch_lands_aloud: true,
        air_catch_lands_aloud: true,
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
        // Son lancer de base ne tient pas le joueur 1.
        holds: Holds {
            common: [Hold::PAST; 2],
            base_throw: [Hold::Position, Hold::Free],
            throws: [Hold::Position; 2],
            relaunch: [Hold::REACHED; 2],
            parry: [Hold::Position; 2],
            holding: [Hold::PAST; 2],
            parried: [Hold::REACHED; 2],
            air_catch: [Hold::REACHED; 2],
            bounce: [Hold::REACHED; 2],
            walls: [[Wall::Reached; 2]; 2],
        },
    },
    constant_trail: Some(6),
    p1_marks_p0_trail: false,
    moves: Moves {
        brain: specials::brain,
        physics: physics::physics,
        after: Some(specials::after),
        commands: commands::commands,
    },
    cpu: cpu::CPU,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fighter::brain::control;
    use crate::engine::fighter::resolve::resolve_move;
    use crate::engine::fighter::side;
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
    const DOWN: Buttons = Buttons { down: true, ..NONE };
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
    fn bas_haut_c_met_en_surregime_a_l_etat_pret() {
        for j in 0..2 {
            let mut m = arena();
            m.players[j].anim_phase = 100.0;
            for b in [DOWN, UP, C] {
                m.input[j] = b;
                resolve_move(&mut m, 9, j);
            }
            assert_eq!((m.players[j].state, m.players[j].anim_phase), (0x8c, 0.0));
        }
    }

    #[test]
    fn le_tour_c_lance_le_super_en_tenue() {
        for (j, ahead, back) in [(0, RIGHT, LEFT), (1, LEFT, RIGHT)] {
            let mut m = arena();
            m.players[j].anim_phase = 100.0;
            press(&mut m, j, &[ahead, UP, back, DOWN, ahead, C]);
            let p = &m.players[j];
            assert_eq!((p.state, p.anim_phase, p.speed), (0xa2, 0.0, 9.0));
            // Elle saute vers le fond de son camp.
            assert!(p.vx * side(j) < 0.0);
        }
    }

    #[test]
    fn sans_jauge_c_a_l_etat_pret_reste_sans_effet() {
        let mut m = arena();
        m.players[0].anim_phase = 10.0;
        m.input[0] = C;
        resolve_move(&mut m, 9, 0);
        let p = &m.players[0];
        assert_eq!((p.state, p.anim_phase), (0x62, 10.0));
    }

    /// Chaque coup joué jusqu'au bout, par chaque joueur puis par
    /// l'ordinateur, avec le disque qu'il lance : tous leurs effets ont leur
    /// place, et le disque part devant elle.
    #[test]
    fn chaque_coup_se_joue_jusqu_au_bout() {
        let strikes = [
            (0x64, None),
            (0x6e, Some(0x88)),
            (0x78, Some(0x87)),
            (0x8c, None),
            (0x96, Some(0x87)),
            (0xa2, Some(1)),
        ];
        for (state, launched) in strikes {
            for (j, cpu) in [(0, false), (1, false), (1, true)] {
                let mut m = arena();
                m.p1_cpu = cpu;
                // Loin de la ligne du rayon.
                m.players[1 - j].y = 150.0;
                m.disc.state = 6;
                let p = &mut m.players[j];
                (p.state, p.substate, p.anim_phase, p.facing_scale) = (state, 0, 100.0, 1.0);
                match state {
                    0x78 | 0x96 => p.z = -80.0,
                    0xa2 => p.speed = 9.0,
                    _ => {}
                }
                let mut seen = false;
                for _ in 0..400 {
                    control(&mut m, j);
                    crate::engine::fighter::physics::physics(&mut m, j);
                    missiles::update(&mut m);
                    disc_brain::update(&mut m);
                    m.age_effects();
                    // Un but rend le disque à l'arbitre.
                    if m.goal_left != 0 || m.goal_right != 0 {
                        (m.disc.state, m.disc.vx, m.disc.vy) = (6, 0.0, 0.0);
                    }
                    if !seen && Some(m.disc.state) == launched {
                        seen = true;
                        // Le pilonnage part du camp adverse, sans viser.
                        let ahead = (m.disc.x - m.players[j].x) * side(j);
                        assert!(0.0 < ahead, "état {state:#x}, joueur {j}");
                    }
                }
                assert_eq!(seen, launched.is_some(), "état {state:#x}, joueur {j}");
                assert_ne!(m.players[j].state, state);
                assert!(m.disc.x.is_finite() && m.disc.y.is_finite());
            }
        }
    }

    /// Le rayon traverse le court et renverse l'adversaire sur sa ligne, une
    /// seule fois.
    #[test]
    fn le_rayon_touche_sur_sa_ligne() {
        for j in 0..2 {
            let mut m = arena();
            (m.players[j].state, m.players[j].substate) = (0x64, 0x10);
            let o = 1 - j;
            m.players[o].reach_box = [m.players[o].x as i32 - 40, 240, m.players[o].x as i32 + 40, 320];
            m.disc.state = 6;
            for _ in 0..12 {
                control(&mut m, j);
            }
            let p = &m.players[o];
            assert_eq!((p.state, p.knock_x), (0x3c, 15.0 * side(j)));
            assert_eq!(m.disc.state, 0x15);
        }
    }

    #[test]
    fn un_missile_renverse_et_disparait() {
        for (leftward, struck) in [(false, 1), (true, 0)] {
            let mut m = arena();
            let (x, y) = (m.players[struck].x, m.players[struck].y);
            m.players[struck].body_box = [x as i32 - 20, y as i32 - 20, x as i32 + 20, y as i32 + 20];
            m.missiles[0] = Some(missiles::Missile {
                x,
                y,
                z: -10.0,
                vx: 0.0,
                vy: 0.0,
                vz: 0.0,
                leftward,
                timer: 0,
                color: [1.0; 3],
            });
            missiles::update(&mut m);
            assert_eq!(m.players[struck].state, 0x3c);
            assert!(m.missiles[0].is_none());
        }
    }

    /// Un obus éclate au point que visait la mire, et l'explosion renverse
    /// l'adversaire.
    #[test]
    fn un_obus_tombe_sur_la_mire() {
        let mut m = arena();
        let (x, y) = (m.players[1].x, m.players[1].y);
        m.players[1].body_box = [x as i32 - 20, y as i32 - 20, x as i32 + 20, y as i32 + 20];
        shells::sight(&mut m, 0);
        (m.players[0].state, m.players[0].z) = (0x96, -80.0);
        shells::fire(&mut m, 0);
        for _ in 0..12 {
            m.age_effects();
        }
        assert_eq!(m.players[1].state, 0x3c);
    }

    /// Le surrégime vide sa jauge, ralentit l'adversaire, puis s'éteint.
    #[test]
    fn le_surregime_s_eteint() {
        let mut m = arena();
        (m.players[0].state, m.players[0].substate) = (0x8c, 0x10);
        control(&mut m, 0);
        assert!(m.players[0].overdrive);
        let mut slowed = 0;
        for _ in 0..1000 {
            m.hitstop[1] = 0;
            control(&mut m, 0);
            slowed += m.hitstop[1];
            m.age_effects();
        }
        assert!(!m.players[0].overdrive);
        assert!(100 < slowed);
        assert_eq!(m.fx.each_mut(0x34, 0).count(), 0);
    }
}
