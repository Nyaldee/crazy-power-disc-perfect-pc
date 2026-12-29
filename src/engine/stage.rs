//! Le stage : sa mise en place (`FUN_008696e0`), la secousse d'écran
//! (`FUN_00413020`) et le score, une fonction par arène choisie par
//! `FUN_0086a9a0` (stage 0 : `FUN_00841e50`). Les stages 3 à 5 posent en
//! plus des obstacles ([`obstacles`]).

use crate::engine::obstacles::{self, Obstacle};
use crate::engine::{Match, collide_box, effects};

/// La géométrie d'un stage : haut et bas du court, et le décalage, sous le
/// bas, du milieu vertical où le disque revient au repos.
struct Geometry {
    top: f32,
    bottom: f32,
    rest_offset: f32,
}

const GEOMETRY: [Geometry; 6] = [
    Geometry {
        top: 140.0,
        bottom: 420.0,
        rest_offset: 74.0,
    },
    Geometry {
        top: 160.0,
        bottom: 400.0,
        rest_offset: 82.0,
    },
    Geometry {
        top: 100.0,
        bottom: 420.0,
        rest_offset: 76.0,
    },
    Geometry {
        top: 110.0,
        bottom: 410.0,
        rest_offset: 74.0,
    },
    Geometry {
        top: 130.0,
        bottom: 410.0,
        rest_offset: 90.0,
    },
    Geometry {
        top: 140.0,
        bottom: 405.0,
        rest_offset: 90.0,
    },
];

/// `FUN_008696e0(stage)` : le court, le filet, le disque posé au milieu en
/// bas, les deux joueurs qui entrent en tombant du ciel (`z = −400`, la fin
/// d'un saut), puis les obstacles du stage. Le match neuf (`FUN_0040c220`)
/// vide la liste des obstacles avant.
pub fn setup(m: &mut Match, stage: usize) {
    let g = &GEOMETRY[stage];
    m.stage = stage;
    m.center_x = 320.0;
    m.net_left = m.center_x - 20.0;
    m.net_right = m.center_x + 20.0;
    m.court_top = g.top;
    m.court_left = 17.0;
    m.court_bottom = g.bottom;
    m.court_right = 623.0;
    place_net(m);
    m.stage_frames = 0;
    m.judge_x = m.center_x;
    m.judge_y = m.court_bottom + g.rest_offset;
    m.disc.x = m.center_x;
    m.disc.y = m.court_bottom;
    let middle = (m.court_bottom - m.court_top) / 2.0 + m.court_top;
    let starts = [m.court_left + 80.0, m.court_right - 80.0];
    for (p, x) in m.players.iter_mut().zip(starts) {
        p.x = x;
        p.y = middle;
        p.z = -400.0;
        p.state = 0xb;
        p.substate = 0xd;
    }
    m.obstacles.clear();
    place_obstacles(m);
}

/// Les obstacles : au stage 3, un garde-but devant chaque but, l'un
/// descendant, l'autre montant ; au stage 4, deux déflecteurs sur la ligne
/// du milieu, à 70 des murs ; au stage 5, cinq plots en quinconce, chacun
/// tiré au hasard entre accélérer et freiner.
fn place_obstacles(m: &mut Match) {
    use obstacles::Kind;
    match m.stage {
        3 => {
            m.obstacles.push(Obstacle::goal_guard(10.0, 260.0, 1.0));
            m.obstacles.push(Obstacle::goal_guard(630.0, 260.0, -1.0));
        }
        4 => {
            for y in [m.court_top + 70.0, m.court_bottom - 70.0] {
                let deflector = Obstacle::fixed(Kind::Deflector, 0, 320.0, y, 15, 5);
                m.obstacles.push(deflector);
            }
        }
        5 => {
            let pads = [
                (259.0, 200.0),
                (380.0, 200.0),
                (320.0, 280.0),
                (259.0, 359.0),
                (380.0, 359.0),
            ];
            for (x, y) in pads {
                let variant = m.rand_mod(2);
                m.obstacles
                    .push(Obstacle::fixed(Kind::Pad, variant, x, y, 5, 5));
            }
        }
        _ => {}
    }
}

/// La boîte du filet : 20 de large au milieu, sur toute la hauteur du court.
fn place_net(m: &mut Match) {
    let center = m.center_x as i32;
    m.net_box = [
        center - 10,
        m.court_top as i32,
        center + 10,
        m.court_bottom as i32,
    ];
}

/// `FUN_00413020` : la caméra de l'image. Elle suit le disque vers le haut
/// de l'écran, tremble au hasard tant que dure la secousse, et revient
/// d'un degré par image de l'inclinaison d'un but. Rend le décalage.
pub fn camera(m: &mut Match) -> [f32; 3] {
    m.camera = [0.0; 3];
    let lift = m.disc.y + m.disc.z;
    if !m.camera_stays && lift <= 0.0 {
        m.camera[2] = -(m.disc.y + m.disc.z) * 1.5;
    }
    if m.shake_on {
        if m.shake_a < 1 {
            m.shake_on = false;
        } else {
            for axis in [0, 2] {
                let up = m.rand_mod(2) == 0;
                let amount = m.rand_mod(m.shake_b) as f32;
                if up {
                    m.camera[axis] += amount;
                } else {
                    m.camera[axis] -= amount;
                }
            }
            m.shake_a -= 1;
        }
    }
    if m.tilt != 0.0 {
        if m.tilt <= 0.0 {
            m.tilt += 1.0;
        } else {
            m.tilt -= 1.0;
        }
    }
    m.camera[0] += m.tilt;
    m.camera
}

/// Les points d'un but entré dans la ligne adverse.
enum GoalPoints {
    /// Toujours les mêmes.
    Flat(i32),
    /// Selon la hauteur d'entrée : `middle` à plus de `band` des deux murs,
    /// `edge` sinon.
    Banded { band: Band, middle: i32, edge: i32 },
    /// Par bandes horizontales : `even` jusqu'à la première limite, puis
    /// `odd` et `even` en alternance d'une limite à l'autre.
    Stripes {
        limits: [f32; 6],
        even: i32,
        odd: i32,
    },
}

/// La largeur des bandes du bord.
enum Band {
    /// Une part de la hauteur du court.
    Share(f32),
    /// Une largeur fixe.
    Fixed(f32),
}

/// Les règles de score d'un stage : les stages 0 (`FUN_00841e50`), 1
/// (`FUN_00847e70`), 2 (`FUN_0084ecd0`), 3 (`FUN_00854aa0`), 4
/// (`FUN_0085a040`) et 5 (`FUN_008601e0`) ont le même code, à ces écarts
/// près.
struct Rules {
    goal: GoalPoints,
    /// Les points d'un but aérien.
    air_goal: i32,
    /// Les dix éclats d'un but du joueur 1 partent par l'émetteur du joueur
    /// 0, et non par celui de la scène.
    left_goal_by_p0: bool,
    /// Le but du joueur 0 détache les traînées de lancer de la scène.
    right_goal_frees_trails: bool,
    /// La secousse du but du joueur 0 : amplitude, puis durée.
    right_goal_shake: (i32, i32),
    /// L'écart des angles des dix éclats d'un but aérien du joueur 1.
    left_air_spread: i32,
}

/// Les règles des stages 3 et 4, identiques.
const RULES_3_4: Rules = Rules {
    goal: GoalPoints::Banded {
        band: Band::Fixed(90.0),
        middle: 3,
        edge: 5,
    },
    air_goal: 4,
    left_goal_by_p0: false,
    right_goal_frees_trails: false,
    right_goal_shake: (0xf, 0xf),
    left_air_spread: 60,
};

const RULES: [Rules; 6] = [
    Rules {
        goal: GoalPoints::Banded {
            band: Band::Share(0.3),
            middle: 5,
            edge: 3,
        },
        air_goal: 4,
        left_goal_by_p0: false,
        right_goal_frees_trails: false,
        right_goal_shake: (0xf, 0xf),
        left_air_spread: 60,
    },
    Rules {
        goal: GoalPoints::Flat(5),
        air_goal: 5,
        left_goal_by_p0: true,
        right_goal_frees_trails: true,
        right_goal_shake: (0x28, 10),
        left_air_spread: 160,
    },
    Rules {
        goal: GoalPoints::Banded {
            band: Band::Share(0.15),
            middle: 3,
            edge: 5,
        },
        air_goal: 4,
        left_goal_by_p0: true,
        right_goal_frees_trails: false,
        right_goal_shake: (0x28, 10),
        left_air_spread: 160,
    },
    RULES_3_4,
    RULES_3_4,
    Rules {
        goal: GoalPoints::Stripes {
            limits: [190.0, 226.0, 262.0, 298.0, 334.0, 370.0],
            even: 5,
            odd: 3,
        },
        ..RULES_3_4
    },
];

/// `FUN_0086a9a0` : le score du stage courant.
pub fn score(m: &mut Match) {
    if let Some(rules) = RULES.get(m.stage) {
        score_open(m, rules);
    }
}

/// Le compteur d'éclat du filet (0), des murs du haut (1) et du bas (2), et
/// des buts droit (3) et gauche (4).
fn bump_timer(m: &mut Match, which: usize) -> &mut i32 {
    match which {
        0 => &mut m.bump_net,
        1 => &mut m.bump_top,
        2 => &mut m.bump_bottom,
        3 => &mut m.goal_right,
        _ => &mut m.goal_left,
    }
}

/// Le tremblement d'un mur, du filet ou d'un but touché : tant que son
/// compteur reste positif, un décalage au hasard sous `span / 10`.
fn tremble(m: &mut Match, which: usize, span: i32) {
    if *bump_timer(m, which) < 0 {
        m.wall_shake[which] = 0.0;
        return;
    }
    let up = m.rand_mod(2) == 0;
    let amount = m.rand_mod(span) as f32 * 0.1;
    m.wall_shake[which] = if up { amount } else { -amount };
    *bump_timer(m, which) -= 1;
}

/// Le score d'un stage sans obstacles. Le filet arrête et renvoie les
/// disques bas ; un disque entré dans un but vaut les points de `goal`, et
/// un but aérien (le disque retombé hors de la moitié du lanceur)
/// `air_goal`.
fn score_open(m: &mut Match, rules: &Rules) {
    m.stage_frames += 1;
    for (which, span) in [(0, 100), (1, 100), (2, 100), (3, 200), (4, 200)] {
        tremble(m, which, span);
    }
    m.net_left = m.center_x - 20.0;
    m.net_right = m.center_x + 20.0;
    place_net(m);
    if collide_box(m.net_box, 0.0, m.disc.hitbox, m.disc.z, 9.0) {
        net_hit(m);
    }
    m.judge_x = m.center_x;
    if m.disc.x == 0.0 {
        goal_scored(m, rules, 1);
    }
    if m.disc.x == 640.0 {
        goal_scored(m, rules, 0);
    }
    if m.disc.z == 10.0 {
        m.disc.z = 0.0;
        if m.center_x < m.disc.x {
            air_goal(m, rules, 0);
        } else if m.disc.x < m.center_x {
            air_goal(m, rules, 1);
        }
    }
}

/// Les supers qui traversent le filet en le contournant : le disque est
/// ramené de l'autre côté.
fn around_net(m: &mut Match) {
    m.disc.x = if m.center_x < m.disc.x {
        (m.net_box[2] + 0x12) as f32 + 5.0
    } else {
        (m.net_box[0] - 0x12) as f32 - 5.0
    };
}

/// Le disque touche le filet.
fn net_hit(m: &mut Match) {
    let state = m.disc.state;
    if matches!(state, 0x6f | 0x70 | 0x71 | 0x72 | 0x74) {
        around_net(m);
        return;
    }
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    for _ in 0..30 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 5) as f32);
        let speed = m.rand_mod(10) as f32;
        m.fx_emit_a(x, y, z, [1.0, 0.6, 0.0], speed, vz, angle);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(180) as f32 - 90.0;
        m.fx_spawn(0xc, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
    }
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        m.fx_spawn(0xe, 0, angle, x, y, z, 0.0, 1.0, 0.3, 0.2);
    }
    let still_touching = |m: &Match| collide_box(m.net_box, 0.0, m.disc.hitbox, m.disc.z, 9.0);
    match state {
        0x83 | 0x84 => {
            if still_touching(m) {
                net_bounce(m);
                let d = &mut m.disc;
                d.z = -10.0;
                d.vx = if d.vx < 0.0 { -7.0 } else { 7.0 };
                d.vz = 12.0;
                d.field_58 -= 0.2;
            }
        }
        0x6f | 0x71 | 0x72 | 0x74 => around_net(m),
        0x73 => {
            if still_touching(m) {
                net_bounce(m);
                knock_back(m);
            }
        }
        _ => {
            net_bounce(m);
            m.disc.state = 0x14;
            knock_back(m);
        }
    }
}

fn net_bounce(m: &mut Match) {
    m.sounds.push(0x12d);
    m.shake_b = 3;
    m.shake_on = true;
    m.shake_a = 5;
    m.bump_net = 10;
}

/// Le disque repart en arrière du filet, avec un cinquième de son élan.
fn knock_back(m: &mut Match) {
    let d = &mut m.disc;
    d.z = -10.0;
    d.vx = d.momentum[0] * 0.2;
    d.vy = d.momentum[1] * 0.2;
    d.vz = d.momentum[2] * 0.4;
}

/// Les points d'un but selon sa hauteur d'entrée. Le jeu compte au milieu
/// un disque pile sur la limite basse de la bande, pas sur la haute ; une
/// limite entre deux bandes horizontales appartient à celle du dessus.
fn goal_points(m: &Match, rules: &Rules) -> i32 {
    let y = m.disc.y;
    match rules.goal {
        GoalPoints::Flat(points) => points,
        GoalPoints::Banded {
            ref band,
            middle,
            edge,
        } => {
            let band = match *band {
                Band::Share(share) => (m.court_bottom - m.court_top) * share,
                Band::Fixed(width) => width,
            };
            if m.court_top + band < y && y <= m.court_bottom - band {
                middle
            } else {
                edge
            }
        }
        GoalPoints::Stripes { limits, even, odd } => {
            let stripe = limits.iter().take_while(|&&limit| limit < y).count();
            if stripe % 2 == 0 { even } else { odd }
        }
    }
}

/// L'image des points marqués (la hauteur de l'élément `0x65` de la file
/// d'affichage) : 0 pour 3 points, 1 pour 4, 2 pour 5.
fn points_variant(points: i32) -> f32 {
    (points - 3) as f32
}

/// Le disque est entré dans le but de l'adversaire de `scorer`, qui marque.
fn goal_scored(m: &mut Match, rules: &Rules, scorer: usize) {
    let points = goal_points(m, rules);
    let (x_label, phase, state, rest_x, tilt) = if scorer == 1 {
        (60.0, 5, 5, 1.0, 80.0)
    } else {
        (580.0, 6, 4, 639.0, -80.0)
    };
    m.tilt = tilt;
    m.sounds.push(300);
    let (y, z) = (m.disc.y, m.disc.z);
    // Les points glissent vers le milieu de l'écran.
    let drift = if scorer == 1 { [0.0; 3] } else { [1.0; 3] };
    m.overlay(0x65, x_label, y + z, points_variant(points), 360.0, drift);
    m.score[scorer] += points;
    m.round_phase = phase;
    m.round_timer = 0;
    let d = &mut m.disc;
    d.state = state;
    d.settle_timer = 0;
    d.momentum[0] = 0.0;
    d.x = rest_x;
    let push = (m.rand_mod(3) + 1) as f32;
    m.disc.vx = if scorer == 1 { -push } else { push };
    if scorer == 1 {
        m.shake_b = 0xf;
        m.shake_on = true;
        m.shake_a = 0xf;
        m.players[0].facing_scale = 1.0;
        for _ in 0..10 {
            let angle = (m.rand_mod(160) - 80) as f32;
            let (x, y) = (m.disc.x, m.disc.y);
            if rules.left_goal_by_p0 {
                m.fx_emit(9, 0, angle, x, y, 0.0, 0.0, 1.0, 0.4, 0.6);
            } else {
                m.fx_spawn(9, 0, angle, x, y, 0.0, 0.0, 1.0, 0.4, 0.6);
            }
        }
        for i in 0..3 {
            let (x, y) = (m.disc.x, m.disc.y);
            m.fx_spawn(0x15, 0, (i * 10 + 60) as f32, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
        }
        goal_spray(m, -60.0);
    } else {
        goal_spray(m, 120.0);
        if rules.right_goal_frees_trails {
            // Les traînées de la scène cessent de suivre le disque.
            for slot in 4..6 {
                m.fx.set_timer(effects::THROW_TRAILS, slot, 2);
            }
        }
        for i in 0..3 {
            let (x, y) = (m.disc.x, m.disc.y);
            m.fx_spawn(0x15, 0, (i * 10 + 60) as f32, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
        }
        for _ in 0..10 {
            let angle = (m.rand_mod(180) + 90) as f32;
            let (x, y) = (m.disc.x, m.disc.y);
            m.fx_spawn(9, 0, angle, x, y, -10.0, 0.0, 1.0, 0.4, 0.6);
        }
        (m.shake_b, m.shake_a) = rules.right_goal_shake;
        m.shake_on = true;
    }
}

/// La gerbe de 100 étincelles d'un but, vers l'intérieur du court.
fn goal_spray(m: &mut Match, base: f32) {
    let (x, y) = (m.disc.x, m.disc.y);
    for _ in 0..100 {
        let angle = m.rand_mod(120) as f32 + base;
        let vz = -((m.rand_mod(6) + 8) as f32);
        let speed = m.rand_mod(30) as f32;
        m.fx_emit_a(x, y, 0.0, [1.0, 0.6, 0.0], speed, vz, angle);
    }
}

/// Le but aérien : le disque retombé (`z = 10`, l'image où la pose le
/// marque) dans la moitié de l'adversaire de `scorer`.
fn air_goal(m: &mut Match, rules: &Rules, scorer: usize) {
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let points = rules.air_goal;
    let drift = if scorer == 0 { [1.0; 3] } else { [0.0; 3] };
    m.overlay(
        0x65,
        x,
        (y + z) - 40.0,
        points_variant(points),
        360.0,
        drift,
    );
    m.sounds.push(300);
    m.round_phase = if scorer == 0 { 6 } else { 5 };
    m.round_timer = 0;
    m.score[scorer] += points;
    m.disc.state = if scorer == 0 { 0x18 } else { 0x19 };
    m.disc.momentum[0] = 0.0;
    let push = (m.rand_mod(3) + 1) as f32;
    m.disc.vx = if scorer == 0 { push } else { -push };
    if scorer == 0 {
        goal_spray(m, 120.0);
        for i in 0..3 {
            m.fx_spawn(0x15, 0, (i * 10 + 60) as f32, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
        }
        for _ in 0..10 {
            let angle = (m.rand_mod(180) + 90) as f32;
            m.fx_spawn(9, 0, angle, x, y, -10.0, 0.0, 1.0, 0.4, 0.6);
        }
        m.shake_b = 0xf;
        m.shake_on = true;
        m.shake_a = 0xf;
    } else {
        m.shake_b = 0xf;
        m.shake_on = true;
        m.shake_a = 0xf;
        m.players[0].facing_scale = 1.0;
        for _ in 0..10 {
            let angle = m.rand_mod(rules.left_air_spread) as f32 - 80.0;
            m.fx_emit(9, 0, angle, x, y, 0.0, 0.0, 1.0, 0.4, 0.6);
        }
        for i in 0..3 {
            m.fx_spawn(0x15, 0, (i * 10 + 60) as f32, x, y, 0.0, 0.0, 1.0, 1.0, 1.0);
        }
        goal_spray(m, -60.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        setup(&mut m, 0);
        m
    }

    #[test]
    fn la_mise_en_place_du_stage_0() {
        let m = arena();
        assert_eq!(
            (m.court_top, m.court_bottom, m.judge_y),
            (140.0, 420.0, 494.0)
        );
        assert_eq!(m.net_box, [310, 140, 330, 420]);
        assert_eq!(
            (m.players[0].x, m.players[1].x, m.players[0].z),
            (97.0, 543.0, -400.0)
        );
    }

    #[test]
    fn un_but_au_milieu_vaut_5_et_au_bord_3() {
        let mut m = arena();
        m.disc.x = 640.0;
        m.disc.y = 280.0;
        score(&mut m);
        assert_eq!((m.score, m.round_phase, m.disc.state), ([5, 0], 6, 4));
        let mut m = arena();
        m.disc.x = 0.0;
        m.disc.y = 150.0;
        score(&mut m);
        assert_eq!((m.score, m.round_phase, m.disc.state), ([0, 3], 5, 5));
    }

    #[test]
    fn le_but_aerien_vaut_4() {
        let mut m = arena();
        m.disc.x = 400.0;
        m.disc.z = 10.0;
        score(&mut m);
        assert_eq!((m.score[0], m.disc.state, m.disc.z), (4, 0x18, 0.0));
    }

    #[test]
    fn au_stage_1_tout_but_vaut_5() {
        let mut m = arena();
        setup(&mut m, 1);
        m.disc.x = 0.0;
        m.disc.y = 170.0;
        score(&mut m);
        assert_eq!((m.score, m.disc.state), ([0, 5], 5));
        let mut m = arena();
        setup(&mut m, 1);
        m.disc.x = 200.0;
        m.disc.z = 10.0;
        score(&mut m);
        assert_eq!((m.score, m.disc.state), ([0, 5], 0x19));
    }

    #[test]
    fn au_stage_2_un_but_vaut_3_au_milieu_et_5_au_bord() {
        let goal = |y: f32| {
            let mut m = arena();
            setup(&mut m, 2);
            m.disc.x = 640.0;
            m.disc.y = y;
            score(&mut m);
            m.score[0]
        };
        // Le court va de 100 à 420 : la bande de 15 % fait 48.
        assert_eq!(
            (goal(260.0), goal(140.0), goal(372.0), goal(373.0)),
            (3, 5, 3, 5)
        );
    }

    fn goal_at(stage: usize, y: f32) -> i32 {
        let mut m = arena();
        setup(&mut m, stage);
        m.disc.x = 640.0;
        m.disc.y = y;
        score(&mut m);
        m.score[0]
    }

    #[test]
    fn aux_stages_3_et_4_la_bande_du_bord_fait_90() {
        // Stage 3 : court de 110 à 410 ; stage 4 : de 130 à 410.
        assert_eq!(
            (
                goal_at(3, 200.0),
                goal_at(3, 201.0),
                goal_at(3, 320.0),
                goal_at(3, 321.0)
            ),
            (5, 3, 3, 5)
        );
        assert_eq!((goal_at(4, 220.0), goal_at(4, 221.0)), (5, 3));
    }

    #[test]
    fn au_stage_5_les_points_vont_par_bandes() {
        let points: Vec<i32> = [
            150.0, 190.0, 191.0, 226.0, 250.0, 280.0, 300.0, 350.0, 371.0,
        ]
        .into_iter()
        .map(|y| goal_at(5, y))
        .collect();
        assert_eq!(points, [5, 5, 3, 3, 5, 3, 5, 3, 5]);
    }

    #[test]
    fn les_obstacles_de_chaque_stage() {
        let kinds = |n: usize| {
            let mut m = arena();
            setup(&mut m, n);
            m.obstacles.iter().map(|o| o.kind).collect::<Vec<_>>()
        };
        use obstacles::Kind::*;
        assert!(kinds(0).is_empty() && kinds(2).is_empty());
        assert_eq!(kinds(3), [GoalGuard; 2]);
        assert_eq!(kinds(4), [Deflector; 2]);
        assert_eq!(kinds(5), [Pad; 5]);
        let mut m = arena();
        setup(&mut m, 4);
        assert_eq!(m.obstacles[1].hitbox, [305, 335, 335, 345]);
    }

    #[test]
    fn la_limite_basse_de_la_bande_compte_au_milieu() {
        let mut m = arena();
        m.disc.x = 640.0;
        m.disc.y = 336.0;
        score(&mut m);
        assert_eq!(m.score[0], 5);
    }

    #[test]
    fn au_stage_1_le_but_du_joueur_0_detache_les_trainees() {
        let mut m = arena();
        setup(&mut m, 1);
        let trail = effects::Effect::default();
        m.fx.place(effects::THROW_TRAILS, 4, trail);
        m.disc.x = 640.0;
        m.disc.y = 280.0;
        score(&mut m);
        let slot = m.fx.slots(effects::THROW_TRAILS)[4].unwrap();
        assert_eq!((slot.timer, m.shake_b, m.shake_a), (2, 0x28, 10));
    }

    #[test]
    fn le_filet_renvoie_un_disque_bas() {
        let mut m = arena();
        m.disc.state = 1;
        m.disc.x = 315.0;
        m.disc.y = 280.0;
        m.disc.z = -5.0;
        m.disc.hitbox = [297, 262, 333, 298];
        m.disc.momentum = [10.0, 0.0, 5.0];
        score(&mut m);
        assert_eq!((m.disc.state, m.disc.vx, m.bump_net), (0x14, 2.0, 10));
    }
}
