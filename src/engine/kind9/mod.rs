//! La sorte 9, le boss : ses commandes, ses coups spéciaux
//! ([`specials`], [`commands`], [`physics`]), ceux de son ordinateur
//! ([`cpu`]), les états du disque qu'ils lancent ([`disc`]) et ce que le
//! moteur commun ([`crate::engine::fighter`]) a besoin de savoir d'elle. Ses
//! fonctions dans le jeu : les commandes `FUN_007dc070` (joueur 0) et
//! `FUN_007f6480` (joueur 1), le cerveau `FUN_007dc490`, `FUN_007f68a0` et
//! `FUN_0080ff50` (ordinateur), la lecture des entrées `FUN_007f2170` et
//! `FUN_0080bc40`, la décision de l'ordinateur `FUN_00822320` (sa parade
//! `FUN_00827a70`), la physique `FUN_007eef40` et `FUN_00808a20`, le coup
//! reçu `FUN_007ee640`.
//!
//! L'ordinateur la joue au sixième match de l'ARCADE. Sa bombe, sa boule de
//! feu et ses rayons sont des obstacles du court
//! ([`crate::engine::obstacles`]).
//!
//! Son dessin est dans [`crate::body::kind9`], sur ses feuilles `B2_*`.

pub mod commands;
pub mod cpu;
pub mod disc;
pub mod physics;
pub mod specials;

use super::fighter::{
    Aims, Around, Catch, CatchSpray, Charge, ChargedThrow, CurveThrow, Dive, Glide, GlideWays,
    HighThrow, Hold, Holds, Jump, JumpFlash, Lob, Moves, P1DiveTrail, P1DiveWalls, P1Strays, Parry, ParrySpray, Physics,
    Pose, Profile, Ready, Receive, Resolve, Skid, SnapThrow, Sounds, Steering, SuperFlair, Throws,
    Turn, Voices, Wall, ONE_RING, SOUNDS, cry, flair, shot,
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

/// Les blocs de commande du joueur 0, tels que `FUN_007dc070` les remplit. Le
/// dernier (l'avant seul) n'est cherché nulle part.
pub const COMMANDS: [CommandBlock; 10] = [
    block(10, &[B]),
    block(10, &[A]),
    block(20, &[UP | LEFT, RIGHT, A]),
    block(20, &[DOWN | LEFT, RIGHT, A]),
    block(10, &[C]),
    block(15, &[UP, LEFT, C]),
    block(15, &[DOWN, LEFT, C]),
    block(20, &[LEFT, RIGHT, C]),
    block(60, &[RIGHT, UP, LEFT, DOWN, RIGHT, C]),
    block(10, &[RIGHT]),
];

/// Les mêmes pour le joueur 1 (`FUN_007f6480`), gauche et droite échangées.
pub const COMMANDS_P1: [CommandBlock; 10] = [
    block(10, &[B]),
    block(10, &[A]),
    block(20, &[UP | RIGHT, LEFT, A]),
    block(20, &[DOWN | RIGHT, LEFT, A]),
    block(10, &[C]),
    block(15, &[UP, RIGHT, C]),
    block(15, &[DOWN, RIGHT, C]),
    block(20, &[RIGHT, LEFT, C]),
    block(60, &[LEFT, UP, RIGHT, DOWN, LEFT, C]),
    block(10, &[LEFT]),
];

/// Les deux joueurs de la sorte 9, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 9 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 9,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x14, -0x14, 0x14, 0x14),
    reach_box: Around::new(-0x23, -0x23, 0x23, 0x23),
    ready: Ready {
        catch_box: Around::new(-0x32, -0x55, 0x32, 0x1e),
        halts: true,
        idle_cycle: None,
        run_cycle: None,
        idle_push: 0.7,
        run_push: 1.4,
        recovery: 1,
    },
    catch: Catch {
        push_scale: 0.27,
        anim_rates: [0.65, 0.6, 0.65],
        spray: [CatchSpray::Right, CatchSpray::LeftOutward],
        p1_ready_sparks_stay: true,
    },
    jump: Jump {
        catch_frames: 0x15,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x20,
        counts_late: false,
        catch_momentum: [0.1, 0.1, 0.06],
        p1_flash: JumpFlash::Mirrored,
        glide: Some(Glide {
            after: 0x14,
            steering: Steering::Mode(0x1f),
            ways: GlideWays::Mirrored,
        }),
        resume: (9, 0),
    },
    dive: Some(Dive {
        mode: 0x3c,
        frames: 0x10,
        vulnerable: [0xb..0x10, 0xb..0x10],
        catch_boxes: [
            Around::new(-0x3c, -0x3c, -0x14, 0x3c),
            Around::new(0x14, -0x3c, 0x3c, 0x3c),
            Around::new(-0x3c, -0x3c, 0x3c, -0x14),
            Around::new(-0x3c, 0x14, 0x3c, 0x3c),
            Around::new(-0x32, -0x50, 0, 0x28),
            Around::new(0, -0x50, 0x32, 0x28),
            Around::new(-0x32, -0x28, 0, 0x50),
            Around::new(0, -0x28, 0x32, 0x50),
        ],
        catch_until: 0xf,
        anim_rate: 0.2,
        brake: 0.65,
        receptions: [0x38, 0x37, 0x39, 0x3a, 0x38, 0x39, 0x38, 0x3a],
        push: 1.7,
        whirl: None,
        p1_brakes_forward: true,
    }),
    p1_dive_trail: P1DiveTrail::SAME,
    resolve: Resolve {
        run_speed: 4.5,
        jump_lift: [12.0, 12.0],
        jump_speed: 3.5,
        dive_speed: 17.0,
        relaunch_keep: 0.5,
        relaunch_lift: 4.0,
        super_limit: 1.62,
        dash_speed: 9.0,
        steer_modes: 0x33..0x3d,
        steer_cone: 25.0,
        steer_speed: 6.5,
        steer_lift: 10.0,
        glide_halts: [false; 2],
        hold_special: 100,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: false,
    },
    charge: Charge {
        starts: 3,
        base: 1.6,
        max: 2.2,
        weak: 1.64,
        spent: -0.4,
    },
    voices: Voices {
        sounds: Sounds { landing: 0x23f, ..SOUNDS },
        shout: [0x241, 0x242],
        super_shout: false,
        parry: [&[0x240, 0x243]; 2],
        knocked: 0x253,
        victory: [0x251, 0x252],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[], cpu: false },
        lob: Lob {
            height: -40.0,
            hand: [[10.0, 0.0]; 2],
            snap_hand: 40.0,
            slope: 3.0,
            frames: 45.0,
            vz: 13.0,
            gravity: 0.622_222_24,
            counts_first: true,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([90.0, 0.0]),
            resets_settle: [false; 2],
            shots: Aims {
                forward_up: shot(-30.0, 20.0, 4.0),
                forward_down: shot(30.0, 20.0, 4.0),
                up: shot(-50.0, 20.0, 4.0),
                down: shot(50.0, 20.0, 4.0),
                straight: shot(0.0, 22.0, 5.5),
            },
            lift: 8.0,
            // La traînée du joueur 1 garde les angles du joueur 0.
            flair: [
                Aims {
                    forward_up: flair([-30.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([30.0; 2], -400.0, [30.0, -20.0, 0.0]),
                    up: flair([-50.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([50.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([-30.0; 2], -400.0, [210.0, 20.0, 40.0]),
                    forward_down: flair([30.0; 2], -400.0, [150.0, 20.0, 0.0]),
                    up: flair([-50.0; 2], -400.0, [250.0, -60.0, 10.0]),
                    down: flair([50.0; 2], -400.0, [110.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [false; 2],
            linger_at: 0x13,
            linger_step: 0.1,
        },
        high: HighThrow {
            cry: cry(0x11, 4, 7),
            hand: [[50.0, 0.0], [50.0, 0.0]],
            height: -60.0,
            flight: [10.0, 24.0],
            reach: 300.0,
            angle: 15.0,
            momentum_angle: [20.0, 20.0],
            lift: [14.0, 7.0],
            weight: 2.5,
            spin: 15.0,
            wake: [[-45.0, 20.0], [225.0, -20.0]],
            mirrored_spray: [false; 2],
            linger_at: 0x1a,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[30.0, -60.0], [30.0, 60.0]],
            slant: [60.0, 50.0],
            turn: Turn::Offset([4.0, 2.0, 1.5]),
            spin_speed: 19.5,
            weight: 3.0,
            spin: 10.0,
            resets_settle: [false; 2],
            inward: true,
            p1_reversed: [false; 2],
            p1_mirrors_momentum: [false; 2],
            p1_up_past_half_turn: true,
            wake: [[0.0, -20.0], [180.0, 20.0]],
            mirrored_spray: [false; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [90.0, 90.0],
            rise: 20.0,
            angle: 10.0,
            speed: 15.0,
            drop: -12.5,
            weight: 1.0,
            spin: 6.0,
            resets_settle: [false; 2],
            spray_at: 1.1,
            mirrored_spray: [false; 2],
            p1_mirrors_wake: true,
            open_from: Some(0xd),
        },
        super_reach: [[90.0, 90.0], [90.0, 90.0]],
        super_rise: 0.0,
        super_air_rise: 20.0,
        super_linger_at: 0xf,
        p1_super_flair: SuperFlair::Shifted,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 1.7,
        goal_slack: 4.0,
        p1_goal_rescales: [false; 2],
        cpu_dashes_blind: false,
        slide_unscales: [false; 2],
        slide_reads_last: false,
        parry: Parry {
            opens: 5,
            closes: 0xb,
            last: 0x1a,
            catch_box: Around::new(-0x3c, -0x46, 0x3c, 10),
            scatter: 15,
            lift: 0.55,
            decay: 0.4,
            hit_silences: true,
            spray: [ParrySpray::Right, ParrySpray::Left],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(160.0, -20.0), (200.0, -10.0)]],
            halo: [80.0, 80.0],
            p1_turned: true,
            p1_flash_stays: true,
            p1_halo_varies: false,
            p1_glows_stay: true,
            p1_smoke_dy: -20.0,
        },
        knocked_loop: None,
        grounded_trail: [true, true],
        reception_skid: None,
        hit_gains: 1,
    },
    pose: Some(Pose {
        win_flash_at: 10,
        win_flash: [[-80.0, 20.0], [-80.0, 20.0]],
    }),
    physics: Physics {
        margin: 35.0,
        air_control: None,
        landing_shakes: false,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.96,
        p1_dive_walls: P1DiveWalls::SWAPPED,
        relaunch_lands_aloud: true,
        air_catch_lands_aloud: false,
        p1_air_catch_overruns: false,
        slide_skid: Skid {
            front: [14.0, 6.0],
            back: [-10.0, -10.0],
        },
        parried_skid: Skid {
            front: [20.0, -10.0],
            back: [-10.0, 10.0],
        },
        p1_mirrors_skids: false,
        holds: Holds {
            common: [Hold::PAST; 2],
            base_throw: [Hold::PAST; 2],
            throws: [Hold::PAST; 2],
            relaunch: [Hold::REACHED; 2],
            parry: [Hold::PAST; 2],
            holding: [Hold::PAST; 2],
            parried: [Hold::REACHED; 2],
            air_catch: [Hold::REACHED; 2],
            bounce: [Hold::REACHED; 2],
            walls: [[Wall::Reached; 2]; 2],
        },
    },
    constant_trail: None,
    p1_marks_p0_trail: true,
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
    use crate::engine::fighter::side;
    use crate::engine::obstacles::Kind;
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

    /// Les entrées d'une image, l'une après l'autre, dans le mode `mode`.
    fn press(m: &mut Match, mode: i32, j: usize, steps: &[Buttons]) {
        for &b in steps {
            m.input[j] = b;
            resolve_move(m, mode, j);
        }
    }

    /// Une image du joueur `j`, du disque et des effets.
    fn frame(m: &mut Match, j: usize) {
        control(m, j);
        crate::engine::fighter::physics::physics(m, j);
        disc_brain::update(m);
        m.age_effects();
    }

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
    const RIGHT: Buttons = Buttons { right: true, ..NONE };
    const LEFT: Buttons = Buttons { left: true, ..NONE };
    const C: Buttons = Buttons { c: true, ..NONE };
    const UP: Buttons = Buttons { up: true, ..NONE };
    const DOWN: Buttons = Buttons { down: true, ..NONE };

    /// La même entrée pour le joueur `j` : gauche et droite s'échangent.
    fn mirrored(b: Buttons, j: usize) -> Buttons {
        if j == 0 { b } else { Buttons { left: b.right, right: b.left, ..b } }
    }

    /// Une commande saisie pour le joueur `j`, avec cette jauge.
    fn command(j: usize, mode: i32, gauge: f32, steps: &[Buttons]) -> Match {
        let mut m = arena();
        m.players[j].anim_phase = gauge;
        press(&mut m, mode, j, &steps.iter().map(|&b| mirrored(b, j)).collect::<Vec<_>>());
        m
    }

    #[test]
    fn c_paie_chaque_coup_ou_se_rabat() {
        for (mode, cost, state, fallback) in [(0, 50.0, 0x8c, 0x62), (10, 25.0, 0x78, 0x2d), (0x15, 30.0, 0x6e, 0x28), (0x1f, 30.0, 0x82, 99)] {
            for j in 0..2 {
                let p = &command(j, mode, cost, &[NONE, C]).players[j];
                assert_eq!((p.state, p.anim_phase), (state, 0.0), "mode {mode:#x}");
                let p = &command(j, mode, cost - 1.0, &[NONE, C]).players[j];
                assert_eq!((p.state, p.anim_phase), (fallback, cost - 1.0), "mode {mode:#x}");
            }
        }
    }

    #[test]
    fn la_boucle_tourne_selon_la_commande_en_miroir() {
        for (way, rate) in [(UP, 7.5), (DOWN, -7.5)] {
            for j in 0..2 {
                let m = command(j, 0x15, 50.0, &[way, LEFT, C]);
                assert_eq!((m.players[j].state, m.players[j].anim_phase), (100, 5.0));
                assert_eq!(m.disc.spin_rate, rate * side(j));
                assert_eq!(m.players[j].vx, -2.0 * side(j));
            }
        }
    }

    #[test]
    fn arriere_avant_c_et_le_tour_complet_vident_la_jauge() {
        let around: &[Buttons] = &[RIGHT, UP, LEFT, DOWN, RIGHT, C];
        for (mode, steps, state) in [(0x15, &[LEFT, RIGHT, C][..], 0x96), (0x1f, &[LEFT, RIGHT, C], 0xa0), (0x15, around, 0xac)] {
            for j in 0..2 {
                let p = &command(j, mode, 100.0, steps).players[j];
                assert_eq!((p.state, p.anim_phase), (state, 0.0));
            }
        }
    }

    /// Chaque coup joué jusqu'au bout, par chaque joueur puis par
    /// l'ordinateur, avec le disque qu'il lance : tous leurs effets ont leur
    /// place, et le disque part devant le joueur.
    #[test]
    fn chaque_coup_se_joue_jusqu_au_bout() {
        for (state, launched) in [(100, 0x8f), (0x6e, 0x8e), (0x78, 0xd), (0x96, 0x92), (0xac, 0x92)] {
            for (j, cpu) in [(0, false), (1, false), (1, true)] {
                let mut m = arena();
                m.p1_cpu = cpu;
                let p = &mut m.players[j];
                (p.state, p.substate, p.facing_scale) = (state, 0, 1.0);
                match state {
                    100 => commands::ready_curve(&mut m, j, true),
                    // La téléportation part du rattrapage, en l'air.
                    0x78 => m.players[j].z = -80.0,
                    0xac => commands::leap_to_line(&mut m, j),
                    _ => {}
                }
                let mut seen = false;
                for _ in 0..600 {
                    frame(&mut m, j);
                    if matches!(m.disc.x, 0.0 | 640.0) {
                        // Le but marqué, la manche reposerait le disque.
                        m.disc.state = 6;
                    }
                    if !seen && m.disc.state == launched {
                        seen = true;
                        let ahead = (m.disc.x - m.players[j].x) * side(j);
                        assert!(0.0 < ahead, "état {state:#x}, joueur {j}");
                    }
                }
                assert!(seen, "état {state:#x}, joueur {j}");
                assert!(m.players[j].state < 100, "état {state:#x}, joueur {j} : {}", m.players[j].state);
                assert!(m.disc.x.is_finite() && m.disc.y.is_finite());
            }
        }
    }

    /// Le bond des rayons finit à 80 de sa ligne, à mi-hauteur ; quatre
    /// charges puis quatre rayons s'y placent, et les rayons s'éteignent.
    #[test]
    fn les_rayons_se_chargent_s_ouvrent_et_s_eteignent() {
        for j in 0..2 {
            let mut m = arena();
            m.players[j].state = 0xac;
            commands::leap_to_line(&mut m, j);
            let count = |m: &Match, kind: Kind| m.obstacles.iter().filter(|o| o.kind == kind).count();
            for _ in 0..100 {
                frame(&mut m, j);
                if m.players[j].state == 0xaa && m.players[j].substate == 1 {
                    assert_eq!(count(&m, Kind::Charge), 4);
                    let line = if j == 0 { m.court_left + 80.0 } else { m.court_right - 80.0 };
                    assert!((m.players[j].x - line).abs() < 10.0);
                }
            }
            assert_eq!((m.players[j].state, count(&m, Kind::Beam)), (0xaa, 4));
            while 0xaa <= m.players[j].state {
                crate::engine::frame::step(&mut m, false);
            }
            for _ in 0..5 {
                crate::engine::frame::step(&mut m, false);
            }
            assert_eq!(count(&m, Kind::Beam), 0);
        }
    }

    /// La bombe vise plus loin ou plus près selon la direction tenue ; la
    /// boule de feu part devant.
    #[test]
    fn la_bombe_et_la_boule_de_feu_partent_vers_l_adversaire() {
        for j in 0..2 {
            let launch = |state: i32, held: Buttons| {
                let mut m = arena();
                m.players[j].state = state;
                m.players[j].z = if state == 0xa0 { -80.0 } else { 0.0 };
                m.input[j] = mirrored(held, j);
                for _ in 0..20 {
                    control(&mut m, j);
                }
                let kind = if state == 0xa0 { Kind::FireBall } else { Kind::Bomb };
                m.obstacles.iter().find(|o| o.kind == kind).expect("lancée").vx * side(j)
            };
            let (near, half, far) = (launch(0x8c, LEFT), launch(0x8c, NONE), launch(0x8c, RIGHT));
            assert!(0.0 < near && near < half && half < far);
            assert!(0.0 < launch(0xa0, NONE));
        }
    }

    /// Le pied frappe le disque en vol, qui plonge au sol et en rejaillit
    /// quatre fois plus vite.
    #[test]
    fn le_coup_de_pied_rabat_le_disque() {
        for j in 0..2 {
            let mut m = arena();
            let s = side(j);
            m.players[j].state = 0x82;
            m.players[j].substate = 0xa;
            m.players[j].z = -80.0;
            let d = &mut m.disc;
            (d.state, d.x, d.y, d.z) = (1, m.players[j].x + 40.0 * s, 280.0, -120.0);
            let (x, y) = (d.x as i32, d.y as i32);
            d.hitbox = [x - 18, y - 18, x + 18, y + 18];
            control(&mut m, j);
            assert_eq!((m.players[j].state, m.disc.state), (0x83, 0x91));
            let slow = m.disc.vx * s;
            assert!(0.0 < slow);
            for _ in 0..30 {
                disc_brain::update(&mut m);
                if m.disc.state == 0x9b {
                    break;
                }
            }
            assert_eq!(m.disc.state, 0x9b);
            assert!((m.disc.vx * s - 4.0 * slow).abs() < 0.01);
        }
    }

    /// La boucle s'enroule à sa cinquantième image, reste dans le court et se
    /// pose.
    #[test]
    fn la_boucle_s_enroule_puis_se_pose() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.settle_timer) = (0x8f, 400.0, 250.0, -100.0, 0x31);
        (d.vx, d.vz, d.gravity, d.spin_rate, d.field_10) = (3.0, 0.0, 0.0, 7.5, 1.0);
        disc_brain::update(&mut m);
        assert_eq!(m.disc.state, 0x90);
        m.disc.vz = -4.0;
        while m.disc.state == 0x90 {
            disc_brain::update(&mut m);
            assert!(m.court_left <= m.disc.x && m.disc.x <= m.court_right);
            assert!(m.disc.z <= 0.0);
        }
        assert_eq!((m.disc.state, m.disc.z), (0x16, 0.0));
    }

    /// L'ordinateur vise le mur ou les rayons, jauge pleine, et la boule de feu
    /// ou le coup de pied que son saut a préparés.
    #[test]
    fn l_ordinateur_joue_ses_coups() {
        let mut m = arena();
        m.p1_cpu = true;
        let seen = |m: &mut Match, play: &dyn Fn(&mut Match) -> bool| {
            let mut states = Vec::new();
            for _ in 0..3000 {
                m.players[1].anim_phase = 100.0;
                if play(m) && !states.contains(&m.players[1].state) {
                    states.push(m.players[1].state);
                }
            }
            states.sort();
            states
        };
        m.cpu_level = 1;
        let hold = PROFILE.cpu.hold;
        assert_eq!(seen(&mut m, &|m| hold(m, 1)), [100, 0x6e, 0x96, 0xac]);
        let catch = PROFILE.cpu.catch.unwrap();
        assert_eq!(seen(&mut m, &|m| catch(m, 1)), [0x78]);
        for (variant, state) in [(100, 0x82), (0x6e, 0xa0)] {
            let p = &mut m.players[1];
            (p.state, p.substate, p.anim_phase, m.ai_move) = (0xb, 5, 100.0, variant);
            (PROFILE.cpu.jump)(&mut m, 1, 0);
            assert_eq!((m.players[1].state, m.ai_move), (state, 0));
        }
    }
}
