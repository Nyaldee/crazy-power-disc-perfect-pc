//! La sorte 7 : ses commandes, ses coups spéciaux
//! ([`specials`], [`commands`], [`physics`]), ceux de son ordinateur
//! ([`cpu`]), les états du disque qu'ils lancent ([`disc`]) et ce que le
//! moteur commun ([`crate::engine::fighter`]) a besoin de savoir d'elle. Ses
//! fonctions dans le jeu : les commandes `FUN_0071b020` (joueur 0) et
//! `FUN_00732660` (joueur 1), le cerveau `FUN_0071b310`, `FUN_00732950` et
//! `FUN_00749420` (ordinateur), la lecture des entrées `FUN_0072ea90` et
//! `FUN_00745850`, la décision de l'ordinateur `FUN_00759470` (sa parade
//! `FUN_0075e660`), la physique `FUN_0072be00` et `FUN_00742bc0`, le coup
//! reçu `FUN_0072b500`.
//!
//! Elle fonce sur le disque pour le frapper, le fait zigzaguer d'un mur à
//! l'autre, et son super en l'air interdit un morceau du camp adverse. Elle
//! plane au bout de ses sauts. Le jeu laisse à son joueur 1 plusieurs éclats
//! du joueur 0, sans les retourner.
//!
//! Son dessin est dans [`crate::body::kind7`], sur ses feuilles `W_*`.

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

/// Les blocs de commande du joueur 0, tels que `FUN_0071b020` les remplit.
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

/// Les mêmes pour le joueur 1 (`FUN_00732660`), gauche et droite échangées.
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

/// Les deux joueurs de la sorte 7, chacun avec les commandes de son côté.
pub fn players() -> [Player; 2] {
    [Player::new(&PROFILE, 0), Player::new(&PROFILE, 1)]
}

/// Ce qui distingue la sorte 7 dans le moteur commun.
pub static PROFILE: Profile = Profile {
    kind: 7,
    commands: [&COMMANDS, &COMMANDS_P1],
    body_box: Around::new(-0x10, -0x10, 0x10, 0x10),
    reach_box: Around::new(-0x19, -0x19, 0x19, 0x19),
    ready: Ready {
        catch_box: Around::new(-0x24, -0x37, 0x24, 0x1e),
        halts: true,
        idle_cycle: None,
        run_cycle: None,
        idle_push: 1.4,
        run_push: 1.4,
        recovery: 1,
    },
    catch: Catch {
        push_scale: 0.3,
        anim_rates: [0.5, 0.4, 0.5],
        spray: [CatchSpray::Right, CatchSpray::LeftOutward],
        p1_ready_sparks_stay: false,
    },
    jump: Jump {
        catch_frames: 0x15,
        early_frames: 5,
        early_mode: 0x1f,
        // Le jeu passe `0x20` ici : ses tranches n'y lisent rien non plus.
        late_mode: 0x1f,
        counts_late: false,
        catch_momentum: [0.2, 0.2, 0.15],
        p1_flash: JumpFlash::Mirrored,
        glide: Some(Glide {
            after: 0x14,
            steering: Steering::Cycle(Some(6)),
            ways: GlideWays::Mirrored,
        }),
        resume: (9, 0),
    },
    dive: Some(Dive {
        mode: 0x3c,
        frames: 0xb,
        vulnerable: [0..0, 0..0],
        catch_boxes: [
            Around::new(-0x5a, -0x1e, -0x14, 0x1e),
            Around::new(0x14, -0x1e, 0x5a, 0x1e),
            Around::new(-0x1e, -0x5a, 0x1e, -0x14),
            Around::new(-0x1e, 0x14, 0x1e, 0x5a),
            Around::new(-0x5a, -0x5a, -0xf, -0xf),
            Around::new(0xf, -0x5a, 0x5a, -0xf),
            Around::new(-0x5a, 0xf, -0xf, 0x5a),
            Around::new(0xf, 0xf, 0x5a, 0x5a),
        ],
        catch_until: 0xb,
        anim_rate: 0.3,
        brake: 0.4,
        receptions: [0x38, 0x37, 0x39, 0x3a, 0x38, 0x39, 0x38, 0x3a],
        push: 1.4,
        whirl: None,
        p1_brakes_forward: true,
    }),
    p1_dive_trail: P1DiveTrail::SAME,
    resolve: Resolve {
        run_speed: 5.5,
        jump_lift: [11.5, 11.5],
        jump_speed: 3.5,
        dive_speed: 22.0,
        relaunch_keep: 0.5,
        relaunch_lift: 4.0,
        super_limit: 1.72,
        dash_speed: 13.0,
        steer_modes: 0x33..0x3d,
        steer_cone: 25.0,
        steer_speed: 7.0,
        steer_lift: 10.0,
        glide_halts: [false; 2],
        hold_special: 100,
        special_scale: None,
        p1_curve_pays_first: false,
        stop_keeps_substate: false,
    },
    charge: Charge {
        starts: 2,
        base: 1.7,
        max: 2.0,
        weak: 1.74,
        spent: -0.4,
    },
    voices: Voices {
        sounds: SOUNDS,
        shout: [0x1f9, 0x1fa],
        super_shout: false,
        parry: [&[0x1fb]; 2],
        knocked: 0x206,
        victory: [0x204, 0x205],
    },
    throws: Throws {
        shout_first: false,
        p1_strays: P1Strays { states: &[], cpu: false },
        lob: Lob {
            height: -20.0,
            hand: [[10.0, 0.0]; 2],
            snap_hand: 40.0,
            slope: 2.5,
            frames: 45.0,
            vz: 10.0,
            gravity: 0.488_888_9,
            counts_first: true,
        },
        charged: ChargedThrow {
            apart: false,
            cry: cry(0xb, 1, 3),
            hands: Aims::all([50.0, 0.0]),
            resets_settle: [false; 2],
            shots: Aims {
                forward_up: shot(-20.0, 20.0, 5.5),
                forward_down: shot(20.0, 20.0, 5.5),
                up: shot(-40.0, 20.0, 5.5),
                down: shot(40.0, 20.0, 5.5),
                straight: shot(0.0, 22.0, 5.0),
            },
            lift: 10.0,
            flair: [
                Aims {
                    forward_up: flair([-20.0; 2], -400.0, [-30.0, -20.0, 40.0]),
                    forward_down: flair([20.0; 2], -400.0, [30.0, -20.0, 0.0]),
                    up: flair([-40.0; 2], -400.0, [-70.0, 60.0, 10.0]),
                    down: flair([40.0; 2], -400.0, [70.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [0.0, -20.0, 10.0]),
                },
                Aims {
                    forward_up: flair([200.0; 2], -400.0, [210.0, 20.0, 40.0]),
                    forward_down: flair([160.0; 2], -400.0, [150.0, 20.0, 0.0]),
                    up: flair([220.0; 2], -400.0, [250.0, -60.0, 10.0]),
                    down: flair([140.0; 2], -400.0, [110.0, 0.0, 10.0]),
                    straight: flair([0.0, 180.0], -400.0, [180.0, 20.0, 10.0]),
                },
            ],
            mirrored_spray: [false; 2],
            linger_at: 0x13,
            linger_step: 0.1,
        },
        high: HighThrow {
            cry: cry(0x11, 4, 7),
            hand: [[40.0, 0.0], [40.0, 0.0]],
            height: -20.0,
            flight: [10.0, 23.0],
            reach: 300.0,
            angle: 25.0,
            momentum_angle: [20.0, 20.0],
            lift: [13.0, 6.0],
            weight: 3.0,
            spin: 13.0,
            wake: [[-45.0, 20.0], [225.0, -20.0]],
            mirrored_spray: [false; 2],
            linger_at: 0x1a,
        },
        curve: CurveThrow {
            cry: cry(0x10, 1, 6),
            hands: [[40.0, -30.0], [40.0, 30.0]],
            slant: [15.0, 20.0],
            turn: Turn::Offset([4.0, 2.0, 1.1]),
            spin_speed: 19.0,
            weight: 6.0,
            spin: 10.0,
            resets_settle: [false; 2],
            inward: true,
            p1_reversed: [true, true],
            p1_mirrors_momentum: [true, true],
            p1_up_past_half_turn: false,
            wake: [[0.0, -20.0], [0.0, 20.0]],
            mirrored_spray: [false; 2],
        },
        snap: SnapThrow {
            cry: cry(0xb, 1, 3),
            hand: [50.0; 2],
            rise: 0.0,
            angle: 12.0,
            speed: 16.0,
            drop: -10.0,
            weight: 1.0,
            spin: 8.0,
            resets_settle: [false; 2],
            spray_at: 1.1,
            mirrored_spray: [false; 2],
            p1_mirrors_wake: true,
            open_from: None,
        },
        super_reach: [[50.0, 50.0], [50.0, 50.0]],
        super_rise: 0.0,
        super_air_rise: 0.0,
        super_linger_at: 0x13,
        p1_super_flair: SuperFlair::Kept,
        p0_super_strays: false,
        release: None,
    },
    receive: Receive {
        reflex_push: 1.4,
        goal_slack: 5.5,
        p1_goal_rescales: [false; 2],
        cpu_dashes_blind: false,
        slide_unscales: [false; 2],
        slide_reads_last: false,
        parry: Parry {
            opens: 0,
            closes: 10,
            last: 0x12,
            catch_box: Around::new(-0x2b, -0x37, 0x2b, 0x19),
            scatter: 30,
            lift: 0.4,
            decay: 0.4,
            hit_silences: false,
            spray: [ParrySpray::Right; 2],
            bolts: [[(20.0, -20.0), (-20.0, -10.0)], [(20.0, -20.0), (-20.0, -10.0)]],
            halo: [80.0, 80.0],
            p1_turned: false,
            p1_flash_stays: false,
            p1_halo_varies: false,
            p1_glows_stay: false,
            p1_smoke_dy: 20.0,
        },
        knocked_loop: Some([0x18, 0x13]),
        grounded_trail: [true, true],
        reception_skid: None,
        hit_gains: 1,
    },
    pose: Some(Pose {
        win_flash_at: 10,
        win_flash: [[-80.0, 20.0], [-80.0, 20.0]],
    }),
    physics: Physics {
        margin: 25.0,
        air_control: None,
        landing_shakes: false,
        landing_rings: ONE_RING,
        throw_recoil: None,
        dive_drag: 0.87,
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
    use crate::engine::obstacles::{self, Kind, Obstacle};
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

    #[test]
    fn c_et_une_direction_lancent_la_ruee() {
        for j in 0..2 {
            let mut m = arena();
            m.players[j].anim_phase = 40.0;
            press(&mut m, 9, j, &[Buttons { up: true, left: true, ..C }]);
            let p = &m.players[j];
            assert_eq!((p.state, p.anim_phase, p.knock_x), (0x72, 10.0, 225.0));
            assert!(p.vx < 0.0 && p.vy < 0.0);
        }
    }

    #[test]
    fn sans_jauge_c_a_l_etat_pret_reste_sans_effet() {
        let mut m = arena();
        m.players[0].anim_phase = 10.0;
        press(&mut m, 9, 0, &[Buttons { right: true, ..C }]);
        assert_eq!((m.players[0].state, m.players[0].anim_phase), (0x62, 10.0));
    }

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

    /// La ruée vers la droite frappe un disque qui arrive : il repart en
    /// cloche.
    #[test]
    fn la_ruee_frappe_le_disque() {
        let mut m = arena();
        m.players[0].state = 0x6f;
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z) = (1, 170.0, 280.0, -10.0);
        (d.vx, d.momentum) = (-6.0, [-12.0, 0.0, 10.0]);
        d.hitbox = [152, 262, 188, 298];
        control(&mut m, 0);
        let d = &m.disc;
        assert_eq!((d.state, d.z, d.spin_speed), (0x15, -21.0, 6.0));
        // Sa propre course, à 6 vers la gauche, et la poussée de 4.
        assert!((d.vx + 2.0).abs() < 1e-4, "vx {}", d.vx);
        assert_eq!(m.freeze, 10);
    }

    /// Le super saute quatre images, puis s'arrête, où il se touche.
    #[test]
    fn le_super_saute_puis_s_arrete() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.settle_timer) = (0x9c, 320.0, 250.0, -10.0, 0);
        d.momentum = [10.0, 0.0, 15.0];
        disc_brain::update(&mut m);
        assert_eq!(m.disc.hitbox, [0; 4]);
        assert!((m.disc.vx.hypot(m.disc.vy) - 45.0).abs() < 1e-3);
        for _ in 0..4 {
            disc_brain::update(&mut m);
        }
        let d = &m.disc;
        assert_eq!((d.vx, d.vy, d.field_10, d.field_58), (0.0, 0.0, 1.0, 3.0));
        assert_eq!(d.hitbox[2] - d.hitbox[0], 10);
    }

    /// La comète ouvre une zone au milieu du camp adverse ; elle en chasse
    /// les joueurs, et finit par se refermer.
    #[test]
    fn la_comete_ouvre_une_zone_qui_se_referme() {
        let mut m = arena();
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vz) = (0x9e, 480.0, 280.0, 0.0, -10.0);
        disc_brain::update(&mut m);
        assert_eq!(m.disc.state, 0x15);
        let o = m.obstacles[0];
        assert_eq!(o.kind, Kind::Zone);
        (m.players[1].x, m.players[1].y) = (o.x + 5.0, o.y);
        obstacles::update(&mut m, 0);
        assert_eq!(m.players[1].x, o.hitbox[2] as f32);
        assert!(m.players[1].zone_in_camp && !m.players[0].zone_in_camp);
        let mut frames = 1;
        while !m.obstacles.is_empty() {
            obstacles::update(&mut m, 0);
            m.age_effects();
            frames += 1;
            assert!(frames < 2000);
        }
        assert!(!m.players[1].zone_in_camp);
    }

    #[test]
    fn un_disque_pose_dans_la_zone_en_est_ejecte() {
        let mut m = arena();
        let o = Obstacle::zone(&m, false);
        m.obstacles.push(o);
        (m.disc.state, m.disc.x, m.disc.y) = (0x16, o.x, o.y);
        obstacles::update(&mut m, 0);
        let (x, y) = (m.disc.x as i32, m.disc.y as i32);
        assert_eq!((m.disc.state, m.disc.z), (0x14, -150.0));
        let [left, top, right, bottom] = o.hitbox;
        assert!(x <= left || right <= x || y <= top || bottom <= y);
    }

    /// L'ordinateur regarde passer son propre super.
    #[test]
    fn l_ordinateur_ne_decide_rien_pendant_son_super() {
        let mut m = arena();
        m.p1_cpu = true;
        (m.disc.state, m.disc.momentum) = (0x9c, [-10.0, 0.0, 15.0]);
        for _ in 0..300 {
            crate::engine::ai::decide(&mut m, 0, 1);
            assert_eq!(m.players[1].state, 0);
        }
    }

    /// Chaque coup joué jusqu'au bout, par chaque joueur puis par
    /// l'ordinateur, avec le disque qu'il lance : tous leurs effets ont leur
    /// place, et le disque part vers l'adversaire.
    #[test]
    fn chaque_coup_se_joue_jusqu_au_bout() {
        for (state, launched) in [(100, 0x89), (0x78, 0x8a), (0x8c, 0x9c), (0x96, 0x9e)] {
            for (j, cpu) in [(0, false), (1, false), (1, true)] {
                let mut m = arena();
                m.p1_cpu = cpu;
                let p = &mut m.players[j];
                (p.state, p.substate, p.anim_phase, p.facing_scale) = (state, 0, 100.0, 1.0);
                // Les deux coups du rattrapage se jouent en l'air.
                p.z = if matches!(state, 0x78 | 0x96) { -80.0 } else { 0.0 };
                let mut seen = false;
                for _ in 0..300 {
                    frame(&mut m, j);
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

    /// Les huit ruées, jusqu'à la reprise, sans sortir du camp.
    #[test]
    fn chaque_ruee_finit_dans_son_camp() {
        for state in 0x6e..=0x75 {
            for j in 0..2 {
                let mut m = arena();
                m.disc.state = 6;
                let p = &mut m.players[j];
                (p.state, p.substate) = (state, 0);
                (p.vx, p.vy) = crate::engine::math::polar((state - 0x6e) as f32 * 45.0, 40.0);
                for _ in 0..60 {
                    frame(&mut m, j);
                }
                let p = &m.players[j];
                assert!(!(0x6e..=0x75).contains(&p.state));
                assert!((m.court_left..=m.court_right).contains(&p.x));
                assert!((m.court_top..=m.court_bottom).contains(&p.y));
            }
        }
    }
}
