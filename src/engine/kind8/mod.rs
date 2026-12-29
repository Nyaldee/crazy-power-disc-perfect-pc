//! La sorte 8 : ses commandes, ses coups spéciaux
//! ([`specials`], [`commands`], [`physics`]), ceux de son ordinateur
//! ([`cpu`]), les états du disque qu'ils lancent ([`disc`]) et ce que le
//! moteur commun ([`crate::engine::fighter`]) a besoin de savoir d'elle. Ses
//! fonctions dans le jeu : les commandes `FUN_0077c5d0` (joueur 0) et
//! `FUN_00794510` (joueur 1), le cerveau `FUN_0077c8c0`, `FUN_00794800` et
//! `FUN_007abc30` (ordinateur), la lecture des entrées `FUN_00790320` et
//! `FUN_007a7a40`, la décision de l'ordinateur `FUN_007bbef0` (sa parade
//! `FUN_007c0f70`), la physique `FUN_0078d360` et `FUN_007a4a80`, le coup
//! reçu `FUN_0078ca60`.
//!
//! Elle joue du vent : elle repousse l'adversaire à distance, vole en
//! l'air tant que B est tenu, et dirige son disque après l'avoir lancé.
//!
//! Son dessin est dans [`crate::body::kind8`], sur ses feuilles `A_*`.

pub mod commands;
pub mod cpu;
pub mod disc;
pub mod physics;
pub mod specials;

use super::fighter::{
    Aims, Around, Catch, CatchSpray, Charge, ChargedThrow, CurveThrow, Dive, Glide, GlideWays,
    HighThrow, Hold, Holds, Jump, JumpFlash, Lob, Moves, P1DiveTrail, P1DiveWalls, P1Strays, Parry, ParrySpray, Physics,
    Profile, Ready, Receive, Resolve, Skid, SnapThrow, Steering, SuperFlair, Throws, Turn,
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

/// Les blocs de commande du joueur 0, tels que `FUN_0077c5d0` les remplit.
/// Les deux derniers (↑↓C et l'avant seul) ne sont cherchés nulle part.
pub const COMMANDS: [CommandBlock; 8] = [
    block(10, &[B]),
    block(10, &[A]),
    block(20, &[UP | LEFT, RIGHT, A]),
    block(20, &[DOWN | LEFT, RIGHT, A]),
    block(10, &[C]),
    block(20, &[LEFT, RIGHT, C]),
    block(20, &[UP, DOWN, C]),
    block(10, &[RIGHT]),
];

/// Les mêmes pour le joueur 1 (`FUN_00794510`), gauche et droite échangées.
pub const COMMANDS_P1: [CommandBlock; 8] = [
    block(10, &[B]),
    block(10, &[A]),
    block(20, &[UP | RIGHT, LEFT, A]),
    block(20, &[DOWN | RIGHT, LEFT, A]),
    block(10, &[C]),
    block(20, &[RIGHT, LEFT, C]),
    block(20, &[UP, DOWN, C]),
    block(10, &[LEFT]),
];

/// Les deux joueurs de la sorte 8, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 8 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 8,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-10, -10, 10, 10),
    reach_box: Around::new(-0x19, -0x19, 0x19, 0x19),
    ready: Ready {
        catch_box: Around::new(-0x1e, -0x32, 0x1e, 0x14),
        halts: true,
        idle_cycle: None,
        run_cycle: None,
        idle_push: 1.0,
        run_push: 1.3,
        recovery: 1,
    },
    catch: Catch {
        push_scale: 0.33,
        anim_rates: [0.5, 0.4, 0.5],
        spray: [CatchSpray::Right, CatchSpray::LeftOutward],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x15,
        early_frames: 5,
        early_mode: 0x1f,
        late_mode: 0x20,
        counts_late: false,
        catch_momentum: [0.1, 0.1, 0.3],
        p1_flash: JumpFlash::Mirrored,
        glide: Some(Glide {
            after: 0x14,
            steering: Steering::Cycle(None),
            ways: GlideWays::Mirrored,
        }),
        resume: (9, 0),
    },
    dive: Some(Dive {
        mode: 0x46,
        frames: 0xe,
        vulnerable: [0xb..0xe, 0xb..0xe],
        catch_boxes: [
            Around::new(-0x32, -0x28, 0x32, 0x28),
            Around::new(-0x32, -0x28, 0x32, 0x28),
            Around::new(-0x28, -0x32, 0x28, 0x32),
            Around::new(-0x28, -0x32, 0x28, 0x32),
            Around::new(-0x32, -0x32, 0x32, 0x32),
            Around::new(-0x32, -0x32, 0x32, 0x32),
            Around::new(-0x32, -0x32, 0x32, 0x32),
            Around::new(-0x32, -0x32, 0x32, 0x32),
        ],
        catch_until: 0xb,
        anim_rate: 0.3,
        brake: 0.7,
        receptions: [0x38, 0x37, 0x39, 0x3a, 0x38, 0x39, 0x38, 0x3a],
        push: 2.1,
        whirl: None,
        p1_brakes_forward: true,
    }),
    p1_dive_trail: P1DiveTrail::SAME,
    resolve: Resolve {
        run_speed: 4.0,
        jump_lift: [13.5, 13.0],
        jump_speed: 3.5,
        dive_speed: 40.0,
        relaunch_keep: 0.5,
        relaunch_lift: 4.0,
        super_limit: 1.32,
        dash_speed: 15.0,
        steer_modes: 0x3d..0x47,
        steer_cone: 40.0,
        steer_speed: 8.0,
        steer_lift: 12.0,
        glide_halts: [false; 2],
        hold_special: 100,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: false,
    },
    charge: Charge {
        starts: 2,
        base: 1.3,
        max: 1.9,
        weak: 1.34,
        spent: -0.4,
    },
    voices: Voices {
        sounds: SOUNDS,
        shout: [0x219, 0x21a],
        super_shout: false,
        parry: [&[0x21b]; 2],
        knocked: 0x226,
        victory: [0x224, 0x225],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[], cpu: false },
        lob: Lob {
            height: -20.0,
            hand: [[10.0, 0.0]; 2],
            snap_hand: 40.0,
            slope: 3.5,
            frames: 45.0,
            vz: 10.0,
            gravity: 0.488_888_9,
            counts_first: true,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([25.0, -20.0]),
            resets_settle: [false; 2],
            shots: Aims {
                forward_up: shot(-20.0, 16.0, 3.0),
                forward_down: shot(20.0, 16.0, 3.0),
                up: shot(-50.0, 16.0, 3.0),
                down: shot(50.0, 16.0, 3.0),
                straight: shot(0.0, 17.0, 4.0),
            },
            lift: 8.0,
            // La traînée du joueur 1 garde les angles du joueur 0.
            flair: [
                Aims {
                    forward_up: flair([-20.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([20.0; 2], -400.0, [30.0, -20.0, 0.0]),
                    up: flair([-50.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([50.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([-20.0; 2], -400.0, [210.0, 20.0, 40.0]),
                    forward_down: flair([20.0; 2], -400.0, [150.0, 20.0, 0.0]),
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
            hand: [[30.0, 0.0], [30.0, 0.0]],
            height: -20.0,
            flight: [8.0, 28.0],
            reach: 350.0,
            angle: 30.0,
            momentum_angle: [20.0, 20.0],
            lift: [16.0, 8.0],
            weight: 1.0,
            spin: 12.0,
            wake: [[-45.0, 20.0], [225.0, -20.0]],
            mirrored_spray: [false; 2],
            linger_at: 0x1a,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[20.0, -30.0], [20.0, 30.0]],
            slant: [50.0, 40.0],
            turn: Turn::FromOne([2.5, 0.0]),
            spin_speed: 17.5,
            weight: 2.0,
            spin: 10.0,
            resets_settle: [false; 2],
            inward: false,
            p1_reversed: [false; 2],
            p1_mirrors_momentum: [false; 2],
            p1_up_past_half_turn: true,
            wake: [[0.0, -20.0], [180.0, 20.0]],
            mirrored_spray: [false; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [30.0, 40.0],
            rise: 0.0,
            angle: 25.0,
            speed: 13.5,
            drop: -12.0,
            weight: 1.0,
            spin: 8.0,
            resets_settle: [false; 2],
            spray_at: 1.1,
            mirrored_spray: [false; 2],
            p1_mirrors_wake: true,
            open_from: Some(0xd),
        },
        super_reach: [[25.0, 40.0], [25.0, 40.0]],
        super_rise: 20.0,
        super_air_rise: 0.0,
        super_linger_at: 0x13,
        p1_super_flair: SuperFlair::Mirrored,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 2.1,
        goal_slack: 5.0,
        p1_goal_rescales: [false; 2],
        cpu_dashes_blind: false,
        slide_unscales: [false; 2],
        slide_reads_last: false,
        parry: Parry {
            opens: 0,
            closes: 10,
            last: 0x12,
            catch_box: Around::new(-0x27, -0x32, 0x27, 0xf),
            scatter: 15,
            lift: 0.6,
            decay: 0.2,
            hit_silences: false,
            spray: [ParrySpray::Right, ParrySpray::Left],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(160.0, -20.0), (200.0, -10.0)]],
            halo: [80.0, 80.0],
            p1_turned: true,
            p1_flash_stays: true,
            p1_halo_varies: false,
            p1_glows_stay: false,
            p1_smoke_dy: 20.0,
        },
        knocked_loop: Some([0x18, 0x13]),
        grounded_trail: [true, true],
        reception_skid: None,
        hit_gains: 1,
    },
    pose: None,
    physics: Physics {
        margin: 25.0,
        air_control: None,
        landing_shakes: false,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.86,
        p1_dive_walls: P1DiveWalls::NET_SHAKES,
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
        after: Some(specials::sparkle),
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
    const A: Buttons = Buttons { a: true, ..NONE };
    const B: Buttons = Buttons { b: true, ..NONE };

    #[test]
    fn arriere_avant_c_lance_les_supers_jauge_pleine() {
        for (mode, state) in [(0x15, 0x8c), (10, 0x96)] {
            for (j, back, ahead) in [(0, LEFT, RIGHT), (1, RIGHT, LEFT)] {
                let mut m = arena();
                m.players[j].anim_phase = 100.0;
                press(&mut m, mode, j, &[back, ahead, C]);
                assert_eq!((m.players[j].state, m.players[j].anim_phase), (state, 0.0));
            }
        }
    }

    #[test]
    fn c_paie_le_tir_lent_et_le_rebond() {
        for (mode, state, fallback) in [(0x15, 100, 0x28), (10, 0x78, 0x2d)] {
            let mut m = arena();
            m.players[0].anim_phase = 30.0;
            m.disc.spin_angle = 3.0;
            press(&mut m, mode, 0, &[C]);
            assert_eq!((m.players[0].state, m.players[0].anim_phase), (state, 0.0));
            assert_eq!(m.disc.spin_angle == 0.0, state == 100);
            let mut m = arena();
            m.players[0].anim_phase = 29.0;
            press(&mut m, mode, 0, &[C]);
            assert_eq!((m.players[0].state, m.players[0].facing_scale), (fallback, 1.9));
        }
    }

    /// C tenu à l'état prêt : le vent se lève, pousse l'adversaire vers le
    /// fond et vide la jauge ; C relâché, il retombe.
    #[test]
    fn le_vent_repousse_l_adversaire_tant_que_c_est_tenu() {
        for (j, way) in [(0, 1.0), (1, -1.0)] {
            let mut m = arena();
            m.disc.state = 6;
            m.players[j].anim_phase = 50.0;
            // Le corps de l'adversaire, que sa propre physique poserait.
            let o = &mut m.players[1 - j];
            o.body_box = [o.x as i32 - 10, 270, o.x as i32 + 10, 290];
            let from = o.x;
            m.input[j] = C;
            for _ in 0..15 {
                frame(&mut m, j);
                m.players[j].held[2] = true;
            }
            assert_eq!(m.players[j].state, 0x6f);
            assert!(m.players[j].anim_phase < 30.0);
            assert!(20.0 < (m.players[1 - j].x - from) * way);
            m.input[j] = NONE;
            m.players[j].held[2] = false;
            frame(&mut m, j);
            assert_eq!(m.players[j].state, 0x70);
            for _ in 0..10 {
                frame(&mut m, j);
            }
            assert_eq!(m.players[j].state, 0);
        }
    }

    #[test]
    fn sans_jauge_le_vent_ne_se_leve_pas() {
        let mut m = arena();
        m.players[0].anim_phase = 19.0;
        press(&mut m, 9, 0, &[C]);
        assert_eq!((m.players[0].state, m.players[0].anim_phase), (0x62, 19.0));
    }

    /// B en l'air ouvre le vol dirigé, la direction tenue l'emmène, B relâché
    /// le referme.
    #[test]
    fn b_en_l_air_vole_tant_qu_il_est_tenu() {
        let mut m = arena();
        m.disc.state = 6;
        m.players[0].z = -80.0;
        press(&mut m, 0x1f, 0, &[NONE, B]);
        assert_eq!(m.players[0].state, 0xbe);
        let x = m.players[0].x;
        m.input[0] = Buttons { right: true, ..B };
        for _ in 0..5 {
            frame(&mut m, 0);
        }
        let p = &m.players[0];
        assert_eq!(p.state, 0xc0);
        assert!(x < p.x && p.vx <= 4.0);
        m.input[0] = RIGHT;
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 9);
    }

    #[test]
    fn le_vol_rattrape_le_disque() {
        let mut m = arena();
        m.input[0] = B;
        let p = &mut m.players[0];
        (p.state, p.z) = (0xbe, -60.0);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vx) = (1, 155.0, 275.0, -55.0, -6.0);
        (d.hitbox, d.momentum) = ([137, 257, 173, 293], [-12.0, 0.0, 10.0]);
        control(&mut m, 0);
        assert_eq!((m.players[0].state, m.disc.state), (0x36, 0x32));
        // La moitié de la vitesse du disque.
        assert!((m.players[0].anim_phase - 3.0).abs() < 0.1);
        assert_eq!(m.players[0].speed, 6.0);
    }

    /// Le tir lent file à 12, moins ce qu'il a retenu, et s'emballe passé le
    /// filet.
    #[test]
    fn le_tir_lent_eclate_passe_le_filet() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z) = (0x8b, m.net_right + 20.0, 250.0, -10.0);
        (d.vx, d.spin_angle) = (12.0, 0.0);
        disc_brain::update(&mut m);
        assert_eq!(m.disc.state, 0x8c);
        // Retenu, il attend plus loin.
        (m.disc.state, m.disc.spin_angle) = (0x8b, 0.5);
        disc_brain::update(&mut m);
        assert_eq!(m.disc.state, 0x8b);
        assert!(m.disc.no_shadow);
    }

    #[test]
    fn le_rebond_repart_en_courbe_vers_l_adversaire() {
        for (vx, up) in [(7.0, true), (7.0, false), (-7.0, true), (-7.0, false)] {
            let mut m = arena();
            m.input[usize::from(vx < 0.0)] = Buttons { up, down: !up, ..NONE };
            let d = &mut m.disc;
            (d.state, d.x, d.y, d.z, d.vx) = (0x8d, 320.0, 250.0, 0.0, vx);
            disc_brain::update(&mut m);
            let d = &m.disc;
            assert_eq!(d.state, 0x9f);
            assert!(0.0 < d.vx * vx && (d.vy < 0.0) == up);
        }
    }

    /// La tornade et le joueur au sol se repoussent ; en l'air, il lui
    /// échappe.
    #[test]
    fn la_tornade_repousse_les_joueurs_au_sol() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vx) = (0x93, 400.0, 280.0, -10.0, 5.0);
        m.players[0].z = -80.0;
        let (x0, x1) = (m.players[0].x, m.players[1].x);
        disc_brain::update(&mut m);
        assert_eq!(m.players[0].x, x0);
        // À 90 : 10 − 90 × 0,04.
        assert!((m.players[1].x - x1 - 6.4).abs() < 0.1);
        assert!((m.disc.x - 398.6).abs() < 0.1);
    }

    /// Une nouvelle pression sur A retourne la spirale ; tenue, elle ne le
    /// fait qu'une fois. Au bout de huit secondes, le disque retombe et elle
    /// reprend.
    #[test]
    fn a_retourne_le_disque_teleguide() {
        let mut m = arena();
        let p = &mut m.players[0];
        (p.state, p.z) = (0x97, -80.0);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z) = (0x9d, 320.0, 250.0, -50.0);
        (d.spin_rate, d.spin_speed) = (10.0, 17.0);
        m.input[0] = A;
        control(&mut m, 0);
        assert_eq!(m.disc.spin_rate, -10.0);
        m.players[0].held[0] = true;
        control(&mut m, 0);
        assert_eq!(m.disc.spin_rate, -10.0);
        m.disc.settle_timer = 0x1df;
        disc_brain::update(&mut m);
        assert_eq!((m.disc.state, m.disc.vz < 10.0), (0x15, true));
        control(&mut m, 0);
        assert_eq!((m.players[0].state, m.players[0].speed), (9, 10.0));
    }

    /// L'ordinateur retourne sa spirale de lui-même, et arrête son vent quand
    /// le disque est pris.
    #[test]
    fn l_ordinateur_mene_ses_coups() {
        let mut m = arena();
        m.p1_cpu = true;
        m.players[1].state = 0x97;
        let d = &mut m.disc;
        (d.state, d.spin_rate, d.vy) = (0x9d, -10.0, 5.0);
        let reversed = (0..200).any(|_| {
            control(&mut m, 1);
            0.0 < m.disc.spin_rate
        });
        assert!(reversed);
        m.disc.state = 6;
        m.players[1].state = 0x6f;
        control(&mut m, 1);
        assert_eq!(m.players[1].state, 0x70);
    }

    #[test]
    fn la_victoire_s_envole_et_se_repose() {
        let mut m = arena();
        m.players[0].state = 0xca;
        let mut top = 0.0_f32;
        for _ in 0..200 {
            control(&mut m, 0);
            crate::engine::fighter::physics::physics(&mut m, 0);
            top = top.min(m.players[0].z);
        }
        let p = &m.players[0];
        assert!(top < -30.0 && 1000 < p.substate && p.z == 1.0, "{top} {} {}", p.substate, p.z);
    }

    /// Chaque coup joué jusqu'au bout, par chaque joueur puis par
    /// l'ordinateur, avec le disque qu'il lance : tous leurs effets ont leur
    /// place, et le disque part vers l'adversaire.
    #[test]
    fn chaque_coup_se_joue_jusqu_au_bout() {
        for (state, launched) in [(100, 0x8b), (0x78, 0x8d), (0x8c, 0x93), (0x96, 0x9d)] {
            for (j, cpu) in [(0, false), (1, false), (1, true)] {
                let mut m = arena();
                m.p1_cpu = cpu;
                let p = &mut m.players[j];
                (p.state, p.substate, p.anim_phase, p.facing_scale) = (state, 0, 100.0, 1.0);
                // Les deux coups du rattrapage se jouent en l'air.
                p.z = if matches!(state, 0x78 | 0x96) { -80.0 } else { 0.0 };
                let mut seen = false;
                for _ in 0..600 {
                    frame(&mut m, j);
                    if !seen && m.disc.state == launched {
                        seen = true;
                        let ahead = (m.disc.x - m.players[j].x) * side(j);
                        assert!(0.0 < ahead, "état {state:#x}, joueur {j}");
                    }
                }
                assert!(seen, "état {state:#x}, joueur {j}");
                assert!(![state, 0x97].contains(&m.players[j].state));
                assert!(m.disc.x.is_finite() && m.disc.y.is_finite());
            }
        }
    }
}
