//! L'ordinateur, joueur 1 en ARCADE : il remplace `resolve_move` dans le
//! cerveau du combattant, avec les mêmes tranches de mode, mais décide au
//! lieu de lire des entrées. Il vise par l'angle vers une cible
//! ([`Match::ai_target`], souvent le point où sera le disque), ramené à
//! l'une des huit directions, et choisit sa variante de coup
//! ([`Match::ai_move`]) au hasard, pondéré par son niveau (petit = fort).
//!
//! Le jeu en a une copie par sorte (jet : `FUN_00574b20`, la sorte 2 :
//! `FUN_00512330`, la sorte 3 : `FUN_005d4570`, la sorte 4 : `FUN_00636ca0`,
//! la sorte 5 : `FUN_0068ca70`, la sorte 6 : `FUN_006fa930`,
//! la sorte 7 : `FUN_00759470`, la sorte 8 : `FUN_007bbef0`, la sorte 9 :
//! `FUN_00822320`),
//! toutes bâties sur le même modèle : elles sont transcrites ici une seule
//! fois, et ce qui distingue une sorte est dans son profil ([`Cpu`]), avec ses
//! coups propres dans son module.
//!
//! Sa patience (`local_8` du jeu) est le niveau plus 10 plus un écart tiré
//! toutes les dix images : il ne réagit au disque que posé depuis au moins
//! autant d'images. Toutes les 240 images, il retire son mode : attendre au
//! fond du court ou monter au filet.
//!
//! Face à chaque sorte d'adversaire, la décision joue d'abord une parade
//! propre (jet : `FUN_0057a0b0`, la sorte 2 : `FUN_00517ce0`, la sorte 3 :
//! `FUN_005d9a70`, la sorte 4 : `FUN_0063bf30`, la sorte 5 : `FUN_00691820`,
//! la sorte 6 : `FUN_006ffa80`, la sorte 7 : `FUN_0075e660`, la sorte 8 :
//! `FUN_007c0f70`, la sorte 9 : `FUN_00827a70`, chacune un `switch` sur la
//! sorte du joueur 0, moins un).

use crate::engine::flaws::Flaw;
use crate::engine::fighter::resolve::{dash, steer_dive};
use crate::engine::fighter::{Around, Cpu, FollowDive, SOUNDS, profile_of};
use crate::engine::math;
use crate::engine::{Match, collide_box};

/// Le mode que le cerveau ordinateur passe à sa décision pendant les dix
/// premières images d'un plongeon : la tranche qui le prolonge en saut.
pub const DIVE_MODE: i32 = 0x3c;

/// Les bornes des huit secteurs d'angle (est, sud-est, …, nord-est).
const SECTOR_EDGES: [f32; 8] = [22.5, 67.5, 112.5, 157.5, 202.5, 247.5, 292.5, 337.5];
/// L'angle de chaque direction.
pub(crate) const SECTOR_ANGLES: [f32; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];
/// Les états de chaque direction : saut, plongeon, marche.
pub(crate) const JUMP: [i32; 8] = [0xd, 0x13, 0xf, 0x12, 0xc, 0x10, 0xe, 0x11];
const DIVE: [i32; 8] = [0x16, 0x1c, 0x18, 0x1b, 0x15, 0x19, 0x17, 0x1a];
const WALK: [i32; 8] = [2, 8, 4, 7, 1, 5, 3, 6];

/// La direction d'un angle, `None` hors de `[0, 360)`. Le secteur est couvre
/// `[337,5 ; 22,5)`.
pub(crate) fn sector(angle: f32) -> Option<usize> {
    if !(0.0..360.0).contains(&angle) {
        return None;
    }
    Some(
        SECTOR_EDGES
            .iter()
            .position(|&edge| angle < edge)
            .unwrap_or(0),
    )
}

/// Comment l'angle est ramené à une direction.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Aim {
    /// Les huit directions.
    Eight,
    /// Sans l'est : le secteur est est rendu au sud-est et au nord-est.
    NoEast,
    /// Les plongeons en biais vers l'avant sont redressés près de sa ligne
    /// de but (à 100 ou moins).
    Guarded,
}

/// Pose l'état de la direction de [`Match::ai_angle`] dans `table`, et
/// l'angle de cette direction. Rend faux si l'angle n'en a pas.
pub(crate) fn aim(m: &mut Match, j: usize, table: &[i32; 8], how: Aim) -> bool {
    let angle = m.ai_angle;
    let Some(mut s) = sector(angle) else {
        return false;
    };
    if how == Aim::NoEast && s == 0 {
        s = if angle < 22.5 { 1 } else { 7 };
    }
    if how == Aim::Guarded && (s == 1 || s == 7) && m.court_right - 100.0 <= m.players[j].x {
        s = if s == 1 { 2 } else { 6 };
    }
    m.players[j].state = table[s];
    m.ai_angle = SECTOR_ANGLES[s];
    true
}

/// L'état prêt, immobile.
fn stand(m: &mut Match, j: usize) {
    let p = &mut m.players[j];
    p.state = 0;
    p.vx = 0.0;
    p.vy = 0.0;
    p.speed = 0.0;
}

/// La cible est-elle hors de la boîte `[x − left, x + right] × [y − up, y +
/// down]` autour du joueur ?
pub(crate) fn target_outside(
    m: &Match,
    j: usize,
    left: f32,
    right: f32,
    up: f32,
    down: f32,
) -> bool {
    let p = &m.players[j];
    let [tx, ty, _] = m.ai_target;
    p.x - left > tx || p.x + right < tx || p.y - up > ty || p.y + down < ty
}

/// La cible est-elle hors de la boîte `around` du joueur ?
fn target_outside_box(m: &Match, j: usize, around: Around) -> bool {
    let (left, top) = (-around.left as f32, -around.top as f32);
    target_outside(m, j, left, around.right as f32, top, around.bottom as f32)
}

/// L'angle du joueur vers la cible.
pub(crate) fn face_target(m: &mut Match, j: usize) {
    let p = &m.players[j];
    m.ai_angle = math::angle_to(p.x, p.y, m.ai_target[0], m.ai_target[1]);
}

pub(crate) fn distance_to_target(m: &Match, j: usize) -> f32 {
    let p = &m.players[j];
    math::distance(p.x, p.y, m.ai_target[0], m.ai_target[1])
}

/// Le profil de l'ordinateur du joueur `j`.
fn cpu_of(m: &Match, j: usize) -> &'static Cpu {
    &profile_of(m, j).cpu
}

/// La décision de l'image.
pub fn decide(m: &mut Match, mode: i32, j: usize) {
    m.ai_clock += 1;
    if m.ai_clock % 10 == 0 {
        m.ai_jitter = m.rand_mod(6);
    }
    let patience = m.cpu_level + 10 + m.ai_jitter;
    if m.ai_clock % 240 == 0 {
        let [odds, stays] = cpu_of(m, j).back_odds;
        let presses = 100.0 <= m.players[0].x || m.rand_mod(100) < m.cpu_level * 5 + odds;
        m.ai_mode = if presses && m.rand_mod(100) < m.cpu_level * 2 + stays {
            0
        } else {
            1
        };
    }
    if cpu_of(m, j).waits.is_some_and(|waits| waits(m)) {
        return;
    }
    if mode < 10 {
        ready(m, j, patience);
    } else if mode < 0x15 {
        catching(m, j);
    } else if mode < 0x1f {
        holding(m, j);
    } else if mode < 0x29 {
        (cpu_of(m, j).jump)(m, j, patience);
    } else if mode < 0x33 {
        if m.cpu_level * 4 + 10 <= m.rand_mod(100) {
            // L'ordinateur garde le son commun, pour la sorte 6 aussi.
            dash(m, j, 1, SOUNDS.dash);
        }
    } else if mode < 0x3d {
        if m.ai_move == 10 && 2 < m.players[j].substate {
            m.ai_move = 0;
            steer_dive(m, j);
            m.players[j].clear_buttons();
        }
    } else if let Some(moves) = cpu_of(m, j).moves {
        moves(m, mode, j);
    }
}

/// Mode `< 10`, l'état prêt : la parade contre l'adversaire d'abord, puis,
/// dans l'ordre, les coups de la sorte, le saut, le plongeon, la parade, la
/// marche.
fn ready(m: &mut Match, j: usize, patience: i32) {
    if counter(m, j, patience) {
        return;
    }
    let cpu = cpu_of(m, j);
    if (cpu.ready)(m, j, patience) {
        return;
    }
    m.predict_disc(6);
    if jump_unlikely(m, j, patience) {
        let handled = cpu.high_disc.is_some_and(|high| high(m, j, patience));
        if !handled {
            close_jump(m, j);
        }
    } else if !matches!(m.disc.state, 0xd | 0x5a | 0x9d) {
        if target_outside_box(m, j, profile_of(m, j).ready.catch_box) {
            face_target(m, j);
            aim(m, j, &JUMP, Aim::Eight);
        } else {
            m.players[j].state = 0xb;
        }
    }
    if !take_off(m, j) {
        ground_play(m, j, patience);
    }
}

/// L'élan de l'état de saut choisi, celui du joueur : rend faux si l'état
/// n'est pas un saut.
fn take_off(m: &mut Match, j: usize) -> bool {
    let resolve = &profile_of(m, j).resolve;
    let angle = m.ai_angle;
    let p = &mut m.players[j];
    match p.state {
        0xb => {
            p.substate = 0;
            p.speed = resolve.jump_lift[0];
            p.vx = 0.0;
            p.vy = 0.0;
        }
        0xc..=0x13 => {
            p.substate = 0;
            p.speed = resolve.jump_lift[1];
            (p.vx, p.vy) = math::polar(angle, resolve.jump_speed);
        }
        _ => return false,
    }
    true
}

/// Le saut sur un disque haut qui monte, s'il arrive dans la boîte de
/// rattrapage élargie des marges de la sorte : rend vrai s'il ne se joue
/// pas.
fn jump_unlikely(m: &mut Match, j: usize, patience: i32) -> bool {
    let profile = profile_of(m, j);
    let (reach, [left, right, up, down]) = (profile.ready.catch_box, profile.cpu.jump_margin);
    let [low, high] = profile.cpu.jump_band;
    let tz = m.ai_target[2];
    low <= tz
        || tz <= high
        || 0.0 < m.disc.vz
        || m.ai_target[0] < m.center_x
        || m.disc.settle_timer < patience
        || 1 < m.rand_mod(m.cpu_level + 10)
        || {
            let p = &m.players[j];
            let [tx, ty, _] = m.ai_target;
            (p.x + reach.left as f32) - left > tx
                || p.x + reach.right as f32 + right < tx
                || (p.y + reach.top as f32) - up > ty
                || p.y + reach.bottom as f32 + down < ty
        }
}

/// Près de l'adversaire : sauter devant un joueur qui a rattrapé en l'air,
/// ou, en tenue, sauter sur place à l'occasion.
fn close_jump(m: &mut Match, j: usize) {
    let gap = m.players[1].x - m.players[0].x;
    if 160.0 <= gap || m.players[0].state != 0x36 || 1 < m.rand_mod(m.cpu_level * 2 + 1) {
        let p = &m.players[j];
        let (y, dy) = (p.y, m.disc.y);
        if gap < 160.0
            && p.state == 0x33
            && dy - 40.0 < y
            && y < dy + 40.0
            && m.rand_mod(150) <= m.cpu_level
        {
            let lift = profile_of(m, j).resolve.jump_lift[0];
            let p = &mut m.players[j];
            p.state = 0xb;
            p.substate = 0;
            p.speed = lift;
            p.vx = 0.0;
            p.vy = 0.0;
        }
        return;
    }
    if let Some(plan) = cpu_of(m, j).close_jump {
        plan(m, j);
    }
    let (y, y0) = (m.players[j].y, m.players[0].y);
    if y < y0 - 50.0 {
        m.players[j].state = 0xe;
        m.ai_angle = 270.0;
    } else if y <= y0 + 50.0 {
        m.players[j].state = 0xb;
    } else {
        m.players[j].state = 0xf;
        m.ai_angle = 90.0;
    }
}

/// Au sol : plonger vers le disque, le parer, ou marcher.
fn ground_play(m: &mut Match, j: usize, patience: i32) {
    let profile = profile_of(m, j);
    let cpu = &profile.cpu;
    m.predict_disc(7);
    m.ai_distance = distance_to_target(m, j);
    face_target(m, j);
    let d = &m.disc;
    if m.ai_distance.abs() < cpu.near_dive
        || d.z < -10.0
        || d.vx <= 0.0
        || m.ai_target[0] <= m.net_right
        || d.settle_timer < patience
    {
        long_dive(m, j);
    } else if m.ai_angle <= 110.0 || 250.0 <= m.ai_angle {
        m.players[j].substate = 0;
        if !aim(m, j, &DIVE, Aim::Guarded) {
            stand(m, j);
        }
    }
    follow_dive(m, j, patience);
    m.predict_disc(8);
    m.ai_distance = distance_to_target(m, j).abs();
    let dist = m.ai_distance;
    let tz = m.ai_target[2];
    let [near, far, height] = cpu.dive_leap;
    if (near..=far).contains(&dist)
        && m.disc.vz <= 0.0
        && tz <= -40.0
        && -(height - dist * 0.1) < tz
        && m.center_x <= m.ai_target[0]
        && patience <= m.disc.settle_timer
        && m.rand_mod(m.cpu_level + 8) == 0
        && !matches!(m.disc.state, 0xd | 0x5a | 0x9d)
    {
        m.ai_move = 10;
        aim(m, j, &DIVE, Aim::Eight);
    }
    if (0x15..=0x1c).contains(&m.players[j].state) {
        let p = &mut m.players[j];
        p.substate = 0;
        (p.vx, p.vy) = math::polar(m.ai_angle, profile.resolve.dive_speed);
        return;
    }
    let parry_box = profile.receive.parry.catch_box;
    m.predict_disc(5);
    let parry_now = m.rand_mod(m.cpu_level + 3) == 0 && {
        let d = &m.disc;
        !(d.settle_timer < patience
            || target_outside_box(m, j, parry_box)
            || d.z != -10.0
            || d.vx <= 0.0
            || d.settle_timer < patience)
    };
    if parry_now {
        parry(m, j);
        return;
    }
    if m.disc.gravity != 0.0 {
        m.disc_shadow();
    }
    let parry_landing = !(m.disc.gravity == 0.0
        || m.rand_mod(m.cpu_level + 4) != 0
        || m.disc.settle_timer < patience
        || 5.0 < m.fall_frames
        || target_outside_box(m, j, parry_box));
    if parry_landing {
        parry(m, j);
        return;
    }
    if m.disc.gravity != 0.0 {
        m.disc_shadow();
    }
    walk(m, j, patience);
    let p = &mut m.players[j];
    if 0 < p.state && p.state < 9 {
        (p.vx, p.vy) = math::polar(m.ai_angle, profile.resolve.run_speed);
    }
}

/// Le second plongeon, vers un disque qui vient, dans la direction déjà
/// visée.
fn follow_dive(m: &mut Match, j: usize, patience: i32) {
    let off_limits = |m: &Match| matches!(m.disc.state, 100 | 0x83 | 0x84 | 0x8d);
    match cpu_of(m, j).follow_dive {
        FollowDive::Ahead { reach, remeasures } => {
            m.predict_disc(6);
            if remeasures {
                m.ai_distance = distance_to_target(m, j);
            }
            let d = &m.disc;
            if reach <= m.ai_distance.abs()
                && d.z != -10.0
                && -15.0 < m.ai_target[2]
                && m.center_x <= m.ai_target[0]
                && patience <= d.settle_timer
                && !off_limits(m)
            {
                aim(m, j, &DIVE, Aim::Guarded);
            }
        }
        FollowDive::Shadow => {
            let d = &m.disc;
            if d.z == -10.0 || d.gravity == 0.0 || d.settle_timer < patience {
                return;
            }
            m.disc_shadow();
            m.ai_distance = distance_to_target(m, j);
            if m.center_x <= m.ai_target[0] && 50.0 <= m.ai_distance.abs() {
                face_target(m, j);
                if !off_limits(m) {
                    aim(m, j, &DIVE, Aim::Guarded);
                }
            }
        }
    }
}

/// Le plongeon lointain sur un disque au ras du sol qui s'éloigne vers le
/// camp adverse : une chance sur dix au mieux, en biais vers le haut ou le
/// bas selon la place du joueur.
fn long_dive(m: &mut Match, j: usize) {
    let d = &m.disc;
    if !(140.0 <= m.ai_distance.abs() && -10.0 <= d.z && 0.0 < d.vx && 600.0 <= m.ai_target[0]) {
        return;
    }
    if m.rand_mod(100) < m.cpu_level * 10 + 10 {
        return;
    }
    m.players[j].substate = 0;
    let (x, y) = (m.players[j].x, m.players[j].y);
    let near_goal = m.court_right - 100.0 <= x;
    let near_net = x <= m.center_x + 100.0;
    let (state, angle) = if m.court_top + 100.0 < y {
        if y < m.court_bottom - 100.0 {
            m.ai_move = m.rand_mod(6) + 1;
            let state = m.ai_move + 0x16;
            let angle = match state {
                0x17 => 270.0,
                0x18 => 90.0,
                0x19 => 225.0,
                0x1a => 315.0,
                0x1b => 135.0,
                _ => 45.0,
            };
            (state, angle)
        } else {
            match m.rand_mod(3) {
                0 if !near_goal => (0x1a, 315.0),
                1 if !near_net => (0x19, 225.0),
                _ => (0x17, 270.0),
            }
        }
    } else {
        match m.rand_mod(3) {
            0 if !near_goal => (0x1c, 45.0),
            1 if !near_net => (0x1b, 135.0),
            _ => (0x18, 90.0),
        }
    };
    m.players[j].state = state;
    m.ai_angle = angle;
}

/// La parade (`0x32`).
fn parry(m: &mut Match, j: usize) {
    m.players[j].substate = 0;
    m.players[j].state = 0x32;
}

/// La marche : vers le point de chute du disque s'il tombe dans le camp de
/// l'ordinateur, sinon vers sa place d'attente selon son mode.
fn walk(m: &mut Match, j: usize, patience: i32) {
    let lands_here = !(m.disc.gravity == 0.0
        || m.ai_target[0] < m.center_x
        || m.disc.settle_timer < patience
        || m.field_2c75);
    if lands_here {
        let reach = cpu_of(m, j).landing_reach;
        let p = &m.players[j];
        let [tx, ty, _] = m.ai_target;
        if p.x <= tx - reach || tx + reach <= p.x || p.y <= ty - reach || ty + reach <= p.y {
            face_target(m, j);
            if !aim(m, j, &WALK, Aim::Eight) {
                stand(m, j);
            }
        } else {
            m.players[j].state = 0;
        }
        return;
    }
    let comes_here = !(m.disc.vx <= 0.0 || m.disc.settle_timer < patience || m.field_2c75);
    if comes_here {
        m.predict_disc(10);
        face_target(m, j);
        aim(m, j, &WALK, Aim::NoEast);
        return;
    }
    if 0.0 < m.disc.vx && !m.field_2c75 {
        stand(m, j);
    } else if m.ai_mode == 0 {
        wait_back(m, j);
    } else {
        go_to_net(m, j);
    }
}

/// Le mode 0 : attendre au fond du court, à 80 de sa ligne de but et au
/// milieu en hauteur, à une marge près qui grandit avec le niveau.
fn wait_back(m: &mut Match, j: usize) {
    let level = m.cpu_level;
    let middle = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
    let margin = (level * 2 + 40) as f32;
    let p = &m.players[j];
    if p.x < (level * 4 + 420) as f32
        || ((level * 4 + 580) as f32) < p.x
        || p.y <= middle - margin
        || middle + margin <= p.y
    {
        let line = m.court_right - cpu_of(m, j).wait_line;
        m.ai_angle = math::angle_to(p.x, p.y, line, middle);
        if !aim(m, j, &WALK, Aim::Eight) {
            stand(m, j);
        }
    } else {
        m.players[j].state = 0;
    }
}

/// Le mode 1 : monter au filet, en face de l'adversaire, ou aux coins si
/// l'adversaire est loin.
fn go_to_net(m: &mut Match, j: usize) {
    m.ai_target[0] = m.players[1].x - m.players[0].x;
    let (x, y) = (m.players[j].x, m.players[j].y);
    let y0 = m.players[0].y;
    m.ai_angle = math::angle_to(x, y, m.net_right, y0);
    let reach = (m.cpu_level * 2 + 50) as f32 + m.net_right;
    let low = if m.has(Flaw::CpuCorner) { 90.0 } else { -90.0 };
    if 200.0 <= m.ai_target[0] {
        if !(x <= reach || m.court_top + 90.0 <= y || m.court_top + 90.0 <= y0) {
            m.ai_angle = math::angle_to(x, y, m.net_right, m.court_top + 90.0);
        } else if !(x <= reach || y <= m.court_bottom - 90.0 || y0 <= m.court_bottom + low) {
            m.ai_angle = math::angle_to(x, y, m.net_right, m.court_bottom - 90.0);
        } else if x < reach && y0 - 100.0 < y && y < y0 + 100.0 {
            if y < m.court_top + 90.0 {
                m.ai_angle = 90.0;
            } else if m.court_bottom - 90.0 < y {
                m.ai_angle = 270.0;
            } else {
                m.players[j].state = 0;
                m.ai_angle = -10.0;
            }
        }
    } else if x < m.net_right + 60.0 && y0 - 40.0 < y && y < y0 + 40.0 {
        m.players[j].state = 0;
        m.ai_angle = -10.0;
    }
    if !aim(m, j, &WALK, Aim::Eight) {
        stand(m, j);
    }
}

/// Ce que décide une parade.
enum Counter {
    /// Rien : la décision continue.
    Pass,
    /// L'état est posé, sans plus.
    Done,
    /// Un déplacement est choisi : il part à la vitesse de son état.
    Moved,
}

/// La parade propre à la sorte de l'adversaire (le joueur 0) : rend vrai si
/// l'ordinateur a décidé.
fn counter(m: &mut Match, j: usize, patience: i32) -> bool {
    let plan = match m.players[0].kind {
        1 => against_jet(m, j, patience),
        2 => against_kind2(m, j, patience),
        3 => against_kind3(m, j, patience),
        4 => against_kind4(m, j, patience),
        5 => against_kind5(m, j),
        6 => against_kind6(m, j),
        7 => against_kind7(m, j, patience),
        8 => against_kind8(m, j, patience),
        9 => against_kind9(m, j, patience),
        _ => Counter::Pass,
    };
    match plan {
        Counter::Pass => false,
        Counter::Done => true,
        Counter::Moved => set_off(m, j),
    }
}

/// Contre jet. Face à sa frappe (le disque `0x65`), il pare ; face au lancer
/// triple (les disques volants), il court ou plonge sur le disque ou l'un des
/// volants.
fn against_jet(m: &mut Match, j: usize, patience: i32) -> Counter {
    let profile = profile_of(m, j);
    if !m.flying[0].active {
        if m.disc.state != 0x65 {
            return Counter::Pass;
        }
        m.predict_disc(5);
        let chance = m.rand_mod(m.cpu_level + 3) == 0;
        if chance
            && !target_outside_box(m, j, profile.receive.parry.catch_box)
            && m.disc.z == -10.0
            && 0.0 < m.disc.vx
        {
            parry(m, j);
            return Counter::Done;
        }
        if m.cpu_level * 7 + 5 < m.rand_mod(100) {
            m.players[j].state = 0;
        } else {
            parry(m, j);
        }
        return Counter::Done;
    }
    if m.disc.settle_timer <= patience || m.disc.vx < 0.0 || m.disc.x < m.center_x {
        m.players[j].state = 0;
        return Counter::Done;
    }
    m.players[j].substate = 0;
    if m.rand_mod(m.cpu_level + 15) < 10 {
        m.predict_disc(10);
    } else {
        let f = if m.rand_mod(2) == 0 {
            m.flying[0]
        } else {
            m.flying[1]
        };
        m.ai_target[0] = f.x;
        m.ai_target[1] = f.y;
    }
    face_target(m, j);
    m.ai_distance = distance_to_target(m, j);
    if 100.0 < m.ai_distance {
        aim(m, j, &DIVE, Aim::Guarded);
    } else {
        aim(m, j, &WALK, Aim::NoEast);
    }
    Counter::Moved
}

/// Contre la sorte 2. Pendant son disque téléguidé, il s'écarte de la
/// trajectoire, à pied ou une fois sur `7 × niveau + 10` en plongeon ;
/// passé le filet, il plonge sur le lancer piloté (le disque `0x6a`), à 100
/// devant lui et à 30° près, ou sur le disque `0x97`, à 45° près ou là où il
/// sera.
fn against_kind2(m: &mut Match, j: usize, patience: i32) -> Counter {
    let mut moved = false;
    if m.players[0].state == 0x97 {
        moved = true;
        m.predict_disc(5);
        let p = &m.players[j];
        m.ai_angle = math::angle_to(m.ai_target[0], m.ai_target[1], p.x, p.y);
        dodge_heading(m, j);
        let dives = m.rand_mod(m.cpu_level * 7 + 10) == 0;
        // La boussole peut rester celle d'avant, que le tirage n'a pas
        // changée.
        if (1..=8).contains(&m.ai_move) {
            let k = (m.ai_move - 1) as usize;
            m.players[j].state = if dives { DIVE[k] } else { WALK[k] };
            m.ai_angle = SECTOR_ANGLES[k];
        }
    }
    if m.disc.state == 0x6a {
        if m.disc.x <= m.center_x {
            m.players[j].state = 0;
            return Counter::Done;
        }
        if patience <= m.disc.settle_timer && m.rand_mod(100) < m.cpu_level + 3 {
            moved = true;
            let d = &m.disc;
            m.ai_angle = math::angle_to(d.x, d.y, d.x + d.vx, d.y + d.vy);
            match m.rand_mod(3) {
                0 => m.ai_angle += 30.0,
                1 => m.ai_angle -= 30.0,
                _ => {}
            }
            let (dx, dy) = math::polar(m.ai_angle, 100.0);
            m.ai_target[0] = dx + m.disc.x;
            m.ai_target[1] = dy + m.disc.y;
            face_target(m, j);
            m.players[j].substate = 0;
            aim(m, j, &DIVE, Aim::Eight);
        }
    }
    if m.disc.state == 0x97 {
        if m.disc.x <= m.center_x {
            m.players[j].state = 0;
            return Counter::Done;
        }
        let settle = m.disc.settle_timer;
        let window = patience + 3 + (m.cpu_level as f32 * 0.5) as i32;
        let declines =
            settle < patience || window < settle || m.cpu_level * 5 + 20 <= m.rand_mod(100);
        if declines {
            if settle <= patience + 3 + m.cpu_level {
                m.players[j].state = 0;
                return Counter::Done;
            }
        } else {
            moved = true;
            let p = &m.players[j];
            m.ai_angle = math::angle_to(p.x, p.y, m.disc.x, m.disc.y);
            match m.rand_mod(3) {
                0 => m.ai_angle += 45.0,
                1 => m.ai_angle -= 45.0,
                _ => {
                    m.predict_disc(8);
                    face_target(m, j);
                }
            }
            m.players[j].substate = 0;
            aim(m, j, &DIVE, Aim::Eight);
        }
    }
    if moved { Counter::Moved } else { Counter::Pass }
}

/// Contre la sorte 3. Sur le disque de sa frappe (`0x78`), prévu proche et
/// passé le milieu, il plonge dessus avec une chance de `90 − 8 × niveau`
/// sur cent, s'il est vers le filet (à 45° près) ; sinon la décision
/// continue. Sous le disque de son super (`0x79`) : loin de la chute, il
/// gagne le milieu de son camp à pied ; à cinq images ou moins d'une chute
/// dans son camp, il pare le disque s'il le touche, ou plonge, vers lui ou
/// au hasard. Et quand elle rattrape en l'air, jauge pleine, il saute avec
/// une chance de `2 × niveau + 1` sur cent.
fn against_kind3(m: &mut Match, j: usize, patience: i32) -> Counter {
    let mut moved = false;
    if m.disc.state == 0x78 {
        m.predict_disc(5);
        let p = &m.players[j];
        m.ai_distance = math::distance(p.x, p.y, m.disc.x, m.disc.y);
        let level = m.cpu_level;
        if level * 8 + 10 <= m.rand_mod(100)
            && m.ai_distance <= (level * 10 + 100) as f32
            && patience <= m.disc.settle_timer
            && m.center_x <= m.ai_target[0]
        {
            moved = true;
            // La distance et l'angle se mesurent au disque lui-même.
            let p = &m.players[j];
            m.ai_angle = math::angle_to(p.x, p.y, m.disc.x, m.disc.y);
            m.players[j].substate = 0;
            // Seuls les trois plongeons vers l'arrière ; sinon la décision
            // continue, l'angle et le sous-état déjà posés.
            match sector(m.ai_angle) {
                Some(s @ 3..=5) => {
                    m.players[j].state = DIVE[s];
                    m.ai_angle = SECTOR_ANGLES[s];
                }
                _ => return Counter::Pass,
            }
        }
    }
    if m.disc.state == 0x79 {
        m.disc_shadow();
        moved = true;
        if 5.0 < m.fall_frames || m.disc.x < m.center_x {
            // Le milieu de son camp, en x depuis le filet ; il s'y arrête,
            // à 30 près en arrière (et 1 de mieux à hauteur du milieu).
            let middle_y = (m.court_bottom - m.court_top) * 0.5 + m.court_top;
            let half = (m.court_right - m.center_x) * 0.5;
            let stop = half + m.net_right;
            let (x, y) = (m.players[j].x, m.players[j].y);
            if stop - 30.0 < x {
                let level_with = !(y <= middle_y - 30.0 || middle_y + 30.0 <= y);
                if x < stop + f32::from(u8::from(level_with)) {
                    m.players[j].state = 0;
                    return Counter::Done;
                }
            }
            m.ai_angle = math::angle_to(x, y, half + m.center_x, middle_y);
            aim(m, j, &WALK, Aim::Eight);
        } else {
            m.players[j].substate = 0;
            if m.cpu_level * 4 + 50 < m.rand_mod(100) {
                face_target(m, j);
                let p = &m.players[j];
                if collide_box(p.body_box, p.z, m.disc.hitbox, m.disc.z, 999.0) {
                    m.players[j].state = 0x32;
                    return Counter::Done;
                }
            } else {
                if m.rand_mod(9) == 0 {
                    m.players[j].state = 0x32;
                    return Counter::Done;
                }
                m.ai_angle = m.rand_mod(360) as f32;
            }
            aim(m, j, &DIVE, Aim::Eight);
        }
    }
    let opponent = &m.players[0];
    if 100.0 <= opponent.anim_phase && opponent.state == 0x36 && m.rand_mod(100) <= m.cpu_level * 2
    {
        moved = true;
        m.players[j].state = 0xb;
        m.players[j].substate = 0;
    }
    if moved { Counter::Moved } else { Counter::Pass }
}

/// Contre la sorte 4. Tant que le disque de son super flotte (`0x7f`), il
/// se place à sa hauteur, à `3 × niveau + 40` près, et n'en change que toutes
/// les `2 × niveau + 10` images de son sous-état ; une fois en trombe
/// (`0x80`), il saute vers lui, trois fois sur `2 × niveau + 10`.
fn against_kind4(m: &mut Match, j: usize, patience: i32) -> Counter {
    let level = m.cpu_level;
    let mut moved = false;
    if m.disc.state == 0x7f && patience <= m.disc.settle_timer {
        let margin = (level * 3 + 40) as f32;
        let dy = m.disc.y;
        let p = &mut m.players[j];
        if p.substate % (level * 2 + 10) != 0 {
            if p.state == 0 {
                return Counter::Done;
            }
            moved = true;
        } else if dy + margin < p.y || p.y < dy - margin {
            moved = true;
            p.substate = 0;
            (p.state, m.ai_angle) = if p.y <= dy { (4, 90.0) } else { (3, 270.0) };
        } else if p.state != 0 {
            (p.state, p.substate) = (0, 0);
            (p.vx, p.vy) = (0.0, 0.0);
            return Counter::Done;
        }
    }
    if m.disc.state == 0x80 {
        m.predict_disc(4);
        if m.rand_mod(level * 2 + 10) < 3 {
            moved = true;
            m.players[j].substate = 0;
            if target_outside_box(m, j, profile_of(m, j).ready.catch_box) {
                face_target(m, j);
                aim(m, j, &JUMP, Aim::Eight);
            } else {
                m.players[j].state = 0xb;
            }
        }
    }
    if moved { Counter::Moved } else { Counter::Pass }
}

/// Contre la sorte 5. Le disque passé dans son camp, il plonge sur celui de
/// sa frappe en saut (`0x83`) quand il retombe, `niveau + 3` fois sur cent,
/// et sur celui de son marteau (`0x84`), `2 × niveau + 21` fois sur cent,
/// droit dessus ou 45° à côté.
fn against_kind5(m: &mut Match, j: usize) -> Counter {
    let level = m.cpu_level;
    let mut moved = false;
    let toward_disc = |m: &Match| {
        let p = &m.players[j];
        math::angle_to(p.x, p.y, m.disc.x, m.disc.y)
    };
    if m.disc.state == 0x83
        && m.disc.vz <= 0.0
        && m.rand_mod(100) <= level + 2
        && m.center_x <= m.disc.x
    {
        moved = true;
        m.players[j].substate = 0;
        m.ai_angle = toward_disc(m);
        aim(m, j, &DIVE, Aim::Eight);
    }
    if m.disc.state == 0x84 && m.rand_mod(100) <= level * 2 + 20 && m.center_x <= m.disc.x {
        moved = true;
        m.players[j].substate = 0;
        m.ai_angle = toward_disc(m) + (m.rand_mod(2) - 1) as f32 * 45.0;
        aim(m, j, &DIVE, Aim::Eight);
    }
    if moved { Counter::Moved } else { Counter::Pass }
}

/// Contre la sorte 6. Il poursuit son foret (`0x88`) : passé dans son camp,
/// il marche droit dessus, sauf `7 × niveau + 30` fois sur cent ; avant, il
/// s'aligne sur lui de haut en bas. Sous son pilonnage, il plonge sans arrêt.
fn against_kind6(m: &mut Match, j: usize) -> Counter {
    let mut moved = false;
    if m.disc.state == 0x88 {
        m.predict_disc(10);
        let p = &m.players[j];
        let angle = math::angle_to(p.x, p.y, m.disc.x, m.disc.y);
        if m.center_x < m.ai_target[0] {
            if m.cpu_level * 7 + 30 <= m.rand_mod(100) {
                moved = true;
                m.ai_angle = angle;
                aim(m, j, &WALK, Aim::Eight);
            }
        } else {
            let (state, heading) = match angle {
                0.0..112.5 => (4, 90.0),
                112.5..170.0 => (7, 135.0),
                190.0..247.5 => (5, 225.0),
                247.5..360.0 => (3, 270.0),
                _ => {
                    m.ai_angle = angle;
                    m.players[j].state = 0;
                    return Counter::Done;
                }
            };
            moved = true;
            m.players[j].state = state;
            m.ai_angle = heading;
        }
    }
    if m.players[0].state == 0x96 {
        moved = true;
        dive_at_random(m, j);
    }
    if moved { Counter::Moved } else { Counter::Pass }
}

/// Contre la sorte 7. Son super (le disque `0x9c`) passé le filet, il plonge
/// dessus ; avant, et `4 × niveau + 50` fois sur cent, il en détourne les
/// yeux. Quand une zone interdite occupe son camp, il plonge vers la chute du
/// disque, une fois sur `niveau + 1`, à 100 ou plus.
fn against_kind7(m: &mut Match, j: usize, patience: i32) -> Counter {
    let mut moved = false;
    if m.disc.state == 0x9c {
        if m.rand_mod(100) < m.cpu_level * 4 + 50 || m.disc.x < m.net_left {
            m.field_2c75 = true;
        } else {
            moved = true;
            let p = &m.players[j];
            m.ai_angle = math::angle_to(p.x, p.y, m.disc.x, m.disc.y);
            aim(m, j, &DIVE, Aim::Guarded);
        }
    }
    if m.players[j].zone_in_camp {
        m.disc_shadow();
        m.ai_distance = distance_to_target(m, j);
        if 100.0 <= m.ai_distance.abs()
            && m.center_x <= m.ai_target[0]
            && patience <= m.disc.settle_timer
            && m.rand_mod(m.cpu_level + 1) == 0
        {
            moved = true;
            face_target(m, j);
            // Toujours en biais, dans le quartier de la cible.
            (m.players[j].state, m.ai_angle) = match m.ai_angle {
                0.0..90.0 => (0x1c, 45.0),
                90.0..180.0 => (0x1b, 135.0),
                180.0..270.0 => (0x19, 225.0),
                _ => (0x1a, 315.0),
            };
        }
    }
    if moved { Counter::Moved } else { Counter::Pass }
}

/// Contre la sorte 8. Son tir lent (le disque `0x8b`) lui fait détourner les
/// yeux, sauf une fois sur `niveau + 10`, où il plonge au hasard ; il plonge
/// sur la tornade (`0x93`), une fois sur `2 × niveau + 15`, et saute vers le
/// disque téléguidé (`0x9d`) dans son camp, une fois sur `niveau + 10`.
fn against_kind8(m: &mut Match, j: usize, patience: i32) -> Counter {
    let level = m.cpu_level;
    let (table, odds, from) = match m.disc.state {
        0x8b => {
            if m.rand_mod(level + 10) != 0 {
                m.field_2c75 = true;
                return Counter::Pass;
            }
            dive_at_random(m, j);
            return Counter::Moved;
        }
        0x93 => (&DIVE, level * 2 + 15, f32::MIN),
        0x9d => (&JUMP, level + 10, m.center_x),
        _ => return Counter::Pass,
    };
    if m.rand_mod(odds) != 0 || m.disc.settle_timer <= patience || m.disc.x < from {
        return Counter::Pass;
    }
    let p = &m.players[j];
    m.ai_angle = math::angle_to(p.x, p.y, m.disc.x, m.disc.y);
    aim(m, j, table, Aim::Eight);
    Counter::Moved
}

/// Contre la sorte 9. Il saute vers son disque enroulé (`0x90`) passé dans son
/// camp et presque à portée, `niveau + 6` fois sur cent ; sinon, il plonge
/// vers lui, `2 × niveau + 11` fois sur 150, s'il vole assez bas. Devant son
/// mur (`0x92`) passé dans son camp, il plonge toujours : vers la chute du
/// disque, `59 − 3 × niveau` fois sur cent, sinon au hasard, vers le fond
/// près des bords du haut et du bas (à moins de 100), vers le haut ailleurs.
fn against_kind9(m: &mut Match, j: usize, patience: i32) -> Counter {
    let level = m.cpu_level;
    let mut moved = false;
    if m.disc.state == 0x90 {
        m.predict_disc(6);
        let [tx, _, tz] = m.ai_target;
        let near = profile_of(m, j).ready.catch_box;
        let near = Around {
            left: near.left - 50,
            right: near.right + 50,
            top: near.top - 50,
            bottom: near.bottom + 50,
        };
        if -100.0 < tz
            && m.center_x <= tx
            && patience <= m.disc.settle_timer
            && m.rand_mod(100) <= level + 5
            && !target_outside_box(m, j, near)
        {
            moved = true;
            face_target(m, j);
            aim(m, j, &JUMP, Aim::Eight);
        } else if m.rand_mod(150) <= level * 2 + 10
            && -30.0 <= tz
            && patience < m.disc.settle_timer
        {
            moved = true;
            let p = &m.players[j];
            m.ai_angle = math::angle_to(p.x, p.y, m.disc.x, m.disc.y);
            aim(m, j, &DIVE, Aim::Eight);
        }
    }
    if m.disc.state == 0x92 {
        m.predict_disc(6);
        if m.center_x <= m.ai_target[0] {
            moved = true;
            if level * 3 + 40 < m.rand_mod(100) {
                face_target(m, j);
                aim(m, j, &DIVE, Aim::Eight);
            } else {
                let y = m.players[j].y;
                let ways = if y <= m.court_top + 100.0 {
                    [(0x1c, 45.0), (0x18, 90.0), (0x1b, 135.0)]
                } else if y < m.court_bottom - 100.0 {
                    [(0x18, 90.0), (0x17, 270.0), (0x15, 180.0)]
                } else {
                    [(0x19, 225.0), (0x17, 270.0), (0x1a, 315.0)]
                };
                (m.players[j].state, m.ai_angle) = ways[m.rand_mod(3) as usize];
            }
        }
    }
    if moved { Counter::Moved } else { Counter::Pass }
}

/// Un plongeon au hasard, pour fuir les obus ou devant le tir lent, qui ne le jette pas dans un bord
/// à moins de 100 de lui.
fn dive_at_random(m: &mut Match, j: usize) {
    const RIGHT: (i32, f32) = (0x16, 0.0);
    const DOWN_RIGHT: (i32, f32) = (0x1c, 45.0);
    const DOWN: (i32, f32) = (0x18, 90.0);
    const DOWN_LEFT: (i32, f32) = (0x1b, 135.0);
    const LEFT: (i32, f32) = (0x15, 180.0);
    const UP_LEFT: (i32, f32) = (0x19, 225.0);
    const UP: (i32, f32) = (0x17, 270.0);
    const UP_RIGHT: (i32, f32) = (0x1a, 315.0);
    let (x, y) = (m.players[j].x, m.players[j].y);
    let near_top = y <= m.court_top + 100.0;
    let near_bottom = m.court_bottom - 100.0 <= y;
    let near_net = x <= m.center_x + 100.0;
    let near_back = m.court_right - 100.0 <= x;
    let ways: &[(i32, f32)] = match (near_top, near_bottom, near_net, near_back) {
        (false, false, false, false) => {
            m.ai_angle = m.rand_mod(360) as f32;
            aim(m, j, &DIVE, Aim::Eight);
            return;
        }
        (false, false, _, true) => &[DOWN, DOWN_LEFT, LEFT, UP_LEFT, UP],
        (false, false, _, _) => &[RIGHT, DOWN_RIGHT, DOWN, UP, UP_RIGHT],
        (_, true, _, true) => &[LEFT, UP_LEFT, UP],
        (_, true, true, _) => &[UP, UP_RIGHT, (0x16, 360.0)],
        (_, true, _, _) => &[LEFT, UP_LEFT, UP, UP_RIGHT, RIGHT],
        (_, _, _, true) => &[DOWN, DOWN_LEFT, LEFT],
        (_, _, true, _) => &[RIGHT, DOWN_RIGHT, DOWN],
        _ => &[RIGHT, DOWN_RIGHT, DOWN, DOWN_LEFT, LEFT],
    };
    let (state, angle) = ways[m.rand_mod(ways.len() as i32) as usize];
    m.players[j].state = state;
    m.ai_angle = angle;
}

/// La boussole ([`Match::ai_move`], 1 vers la droite puis dans le sens des
/// aiguilles d'une montre) pour fuir le disque téléguidé, selon l'angle du
/// disque vers l'ordinateur et sa place : à moins de 80 du fond, du haut, du
/// bas, ou à plus de 80 du filet.
fn dodge_heading(m: &mut Match, j: usize) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    let short_of_back = x < m.court_right - 80.0;
    let below_top = m.court_top + 80.0 < y;
    let above_bottom = y < m.court_bottom - 80.0;
    let off_net = m.center_x + 80.0 < x;
    let two = |m: &mut Match, a: i32, b: i32| [a, b][m.rand_mod(2) as usize];
    let four = |m: &mut Match, k: [i32; 4]| k[m.rand_mod(4) as usize];
    let Some(s) = sector(m.ai_angle) else {
        return;
    };
    m.ai_move = match s {
        // Vers l'est.
        0 if short_of_back => 1,
        0 if below_top && above_bottom => four(m, [7, 6, 4, 3]),
        0 if below_top => two(m, 7, 6),
        0 => two(m, 3, 4),
        // Vers le sud-est.
        1 if short_of_back => 2,
        1 if above_bottom => two(m, 4, 3),
        1 => two(m, 5, 7),
        // Vers le sud.
        2 if above_bottom => 3,
        2 if off_net && short_of_back => four(m, [5, 6, 8, 1]),
        2 if off_net => two(m, 5, 6),
        2 => two(m, 8, 1),
        // Vers le sud-ouest.
        3 if off_net => 4,
        3 if above_bottom => two(m, 3, 2),
        3 => two(m, 7, 1),
        // Vers l'ouest.
        4 if off_net => 5,
        4 if below_top && above_bottom => four(m, [7, 8, 2, 3]),
        4 if below_top => two(m, 7, 8),
        4 => two(m, 3, 2),
        // Vers le nord-ouest.
        5 if off_net => 6,
        5 if below_top => two(m, 7, 8),
        5 => two(m, 3, 1),
        // Vers le nord.
        6 if below_top => 7,
        6 if off_net && short_of_back => four(m, [5, 4, 2, 1]),
        6 if off_net => two(m, 5, 4),
        6 => two(m, 1, 2),
        // Vers le nord-est.
        _ if short_of_back => 8,
        _ if below_top => {
            // Le jeu compare ce tirage à 2 et 3 : la boussole ne change pas.
            m.rand_mod(2);
            m.ai_move
        }
        _ => two(m, 5, 3),
    };
}

/// La fin commune d'une parade : l'état choisi part à sa vitesse, dans la
/// direction de [`Match::ai_angle`]. Rend faux pour un autre état.
fn set_off(m: &mut Match, j: usize) -> bool {
    let resolve = &profile_of(m, j).resolve;
    let angle = m.ai_angle;
    let p = &mut m.players[j];
    match p.state {
        1..=8 => (p.vx, p.vy) = math::polar(angle, resolve.run_speed),
        0xb => {
            p.substate = 0;
            p.speed = resolve.jump_lift[0];
            p.vx = 0.0;
            p.vy = 0.0;
        }
        0xc..=0x13 => {
            p.substate = 0;
            p.speed = resolve.jump_lift[1];
            (p.vx, p.vy) = math::polar(angle, resolve.jump_speed);
        }
        0x15..=0x1c => {
            p.substate = 0;
            (p.vx, p.vy) = math::polar(angle, resolve.dive_speed);
        }
        _ => return false,
    }
    true
}

/// Mode `< 0x15`, le rattrapage : une fois sur `5 × niveau / 8`, la relance
/// (A, `0x2d`, ou B, `0x2e`) et sa visée, sauf si la sorte joue l'un de ses
/// coups ; 5 % du temps, il ne relance plus tant que la variante reste 1000.
fn catching(m: &mut Match, j: usize) {
    if 8 <= m.rand_mod(m.cpu_level * 5) {
        return;
    }
    if 0x5e < m.rand_mod(100) && m.ai_move != 1000 {
        m.ai_move = 1000;
    }
    if m.ai_move == 1000 {
        return;
    }
    let profile = profile_of(m, j);
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    m.players[j].substate = 0;
    let p = &m.players[j];
    if p.super_code < 100 || profile.resolve.super_limit < p.facing_scale {
        if profile.cpu.catch.is_some_and(|play| play(m, j)) {
            return;
        }
    } else {
        // Le jeu choisit ici le super en l'air, mais l'écrase aussitôt par
        // une relance : seule reste la remise au repos du disque.
        m.players[j].state = 0x47;
        m.super_resets_disc_air(j);
        if m.disc.state == 0 {
            m.players[j].state = 0x2d;
        }
    }
    let lob = profile.throws.snap_lob_state();
    m.ai_move = m.rand_mod(100);
    let (x0, x1, y0, y1) = (
        m.players[0].x,
        m.players[1].x,
        m.players[0].y,
        m.players[1].y,
    );
    if x0 <= 200.0 || m.players[j].x < 480.0 || m.ai_move < m.cpu_level * 2 + 20 {
        if 100.0 <= x0 || m.ai_move % 3 != 0 {
            if m.players[j].facing_scale == 1.0 {
                m.players[j].anim_phase += 5.0;
            }
            if 160.0 <= x1 - x0
                || y0 <= y1 - 40.0
                || y1 + 40.0 <= y0
                || m.rand_mod(m.cpu_level + 2) != 0
            {
                m.players[j].state = 0x2d;
                m.ai_move = if m.ai_move < 0x3d {
                    if y1 > y0 { 2 } else { 1 }
                } else {
                    m.rand_mod(3)
                };
            } else {
                m.players[j].state = lob;
                m.ai_move = m.rand_mod(9);
            }
        } else {
            m.players[j].state = lob;
            m.ai_move = [2, 5, 8][(m.ai_move % 3) as usize];
        }
    } else {
        m.players[j].state = lob;
        m.ai_move = [0, 3, 6][(m.ai_move % 3) as usize];
    }
    // La relance garde la même part de la quantité de mouvement du disque
    // que celle du joueur.
    let resolve = &profile.resolve;
    let momentum = m.disc.momentum;
    let p = &mut m.players[j];
    if momentum[0] != 0.0 {
        p.vx -= momentum[0] * resolve.relaunch_keep;
    }
    if momentum[1] != 0.0 {
        p.vy += momentum[1] * resolve.relaunch_keep;
    }
    if momentum[2] != 0.0 {
        p.speed += resolve.relaunch_lift;
    }
}

/// Mode `< 0x1f`, la tenue : une fois sur `5 × niveau / 4`, le lancer et sa
/// visée, ou l'un des coups de la sorte, ou le super au sol.
fn holding(m: &mut Match, j: usize) {
    if 4 <= m.rand_mod(m.cpu_level * 5) {
        return;
    }
    let profile = profile_of(m, j);
    m.ai_move = m.rand_mod(100);
    m.ai_target[1] = m.players[0].y - m.players[1].y;
    m.ai_target[0] = m.players[1].x - m.players[0].x;
    m.disc_trail_length = 0;
    m.disc_trail_step = 1;
    m.players[j].substate = 0;
    // Le lancer de base (`0x27`), quand l'adversaire est monté et que
    // l'ordinateur est au fond.
    let lobs =
        !(m.players[0].x <= 200.0 || m.players[j].x < 450.0 || m.ai_move < m.cpu_level * 2 + 20);
    let runs_on = profile.cpu.hold_runs_on;
    if !lobs || profile.cpu.hold_specials_first {
        let p = &m.players[j];
        if p.super_code < 100 || profile.resolve.super_limit < p.facing_scale {
            if (profile.cpu.hold)(m, j) {
                return;
            }
        } else {
            m.players[j].state = 0x46;
            m.super_resets_disc_ground(j);
            if m.disc.state == 0 {
                m.players[j].state = 0x28;
            }
            if !runs_on {
                return;
            }
        }
    }
    if lobs {
        m.players[j].state = 0x27;
        m.ai_move = [0, 3, 6][(m.ai_move % 3) as usize];
        if !runs_on {
            return;
        }
    }
    if m.ai_move < 0x33 {
        curve_or_lob(m, j);
    } else {
        charged_aim(m, j);
    }
}

/// Les lancers courbes, ou le lob tendu (`0x29`) près d'un mur.
fn curve_or_lob(m: &mut Match, j: usize) {
    let y = m.players[j].y;
    let even = m.ai_move % 2 == 0;
    let lob = if y <= m.court_top + 100.0 && even {
        Some(1)
    } else if m.court_bottom - 100.0 <= y && even {
        Some(2)
    } else {
        None
    };
    if let Some(tilt) = lob {
        m.players[j].state = 0x29;
        m.ai_move = if m.ai_move % 10 < 7 { tilt } else { 0 };
        return;
    }
    let upward = m.ai_target[1] <= 0.0;
    let low_digit = m.ai_move % 10 < 6;
    m.players[j].state = if upward == low_digit { 0x2b } else { 0x2a };
}

/// Le lancer chargé (`0x28`) et sa direction, ou le lob tendu sur un
/// adversaire proche.
fn charged_aim(m: &mut Match, j: usize) {
    m.players[j].state = 0x28;
    if m.players[j].facing_scale == 1.0 {
        m.players[j].anim_phase += 5.0;
    }
    if 80.0 <= m.ai_target[1].abs() && m.ai_move % 4 == 0 {
        m.ai_move = 0;
        return;
    }
    let y = m.players[j].y;
    if 200.0 < m.ai_target[0].abs() || m.ai_move < m.cpu_level * 3 + 30 {
        let apart = profile_of(m, j).throws.charged.apart;
        let way = if y < m.court_top + 80.0 {
            [0, 3, 4][(m.ai_move % 3) as usize]
        } else if m.court_bottom - 80.0 < y {
            m.ai_move % 3
        } else if 200.0 <= m.ai_target[0] {
            m.ai_move % 5
        } else if m.ai_move % 2 == 0 {
            if apart { 2 } else { 1 }
        } else {
            4
        };
        // Chez la sorte 6, le haut et le bas ont leurs propres états.
        match way {
            2 if apart => m.players[j].state = 0x2e,
            4 if apart => m.players[j].state = 0x2f,
            _ => m.ai_move = way,
        }
        return;
    }
    m.players[j].state = 0x29;
    let dy = m.ai_target[1];
    m.ai_move = if 70.0 <= dy {
        if m.ai_move % 2 == 0 { 0 } else { 1 }
    } else if -70.0 < dy {
        m.ai_move % 3
    } else if m.ai_move % 2 == 0 {
        0
    } else {
        2
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::player::Player;
    use crate::engine::stage;

    fn arena(players: [crate::engine::player::Player; 2]) -> Match {
        let mut m = Match::new(players, crate::rng::Rng::new(7));
        stage::setup(&mut m, 0);
        m.p1_cpu = true;
        m.cpu_level = 3;
        m
    }

    fn jet() -> Match {
        arena(crate::engine::jet::players())
    }

    #[test]
    fn devant_le_disque_teleguide_il_file_vers_le_fond() {
        let mut m = arena([
            Player::new(&crate::engine::kind2::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        m.players[0].state = 0x97;
        (m.players[1].x, m.players[1].y) = (450.0, 280.0);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vx, d.vy) = (0x72, 350.0, 280.0, 0.0, 0.0, 0.0);
        assert!(counter(&mut m, 1, 0));
        assert_eq!(
            (m.ai_move, m.ai_angle),
            (1, 0.0),
            "vers l'est, loin du fond"
        );
        let p = &m.players[1];
        assert!(matches!(p.state, 2 | 0x16), "à pied ou en plongeon");
        assert!(0.0 < p.vx && p.vy == 0.0);
    }

    #[test]
    fn sous_le_super_de_la_sorte_3_il_gagne_le_milieu_de_son_camp() {
        let mut m = arena([
            Player::new(&crate::engine::kind3::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.vz, d.gravity) = (0x79, 100.0, 280.0, -900.0, -40.0, 0.7);
        (m.players[1].x, m.players[1].y) = (600.0, 280.0);
        assert!(counter(&mut m, 1, 0));
        let p = &m.players[1];
        assert_eq!((p.state, m.ai_angle), (1, 180.0), "vers l'ouest, à pied");
        assert!(p.vx < 0.0);
        // Au milieu de son camp, il attend.
        let stop = (m.court_right - m.center_x) * 0.5 + m.net_right;
        m.players[1].x = stop - 10.0;
        assert!(counter(&mut m, 1, 0));
        assert_eq!(m.players[1].state, 0);
    }

    #[test]
    fn sous_le_super_de_la_sorte_4_il_suit_le_disque_en_hauteur() {
        let mut m = arena([
            Player::new(&crate::engine::kind4::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        let d = &mut m.disc;
        (d.state, d.y, d.settle_timer) = (0x7f, 350.0, 50);
        (m.players[1].x, m.players[1].y) = (500.0, 200.0);
        (m.players[1].state, m.players[1].substate) = (0, 0);
        assert!(counter(&mut m, 1, 0));
        let p = &m.players[1];
        assert_eq!((p.state, m.ai_angle), (4, 90.0), "vers le bas");
        assert!(0.0 < p.vy);
        // À la hauteur du disque, il s'arrête.
        m.players[1].y = 340.0;
        assert!(counter(&mut m, 1, 0));
        assert_eq!((m.players[1].state, m.players[1].vy), (0, 0.0));
    }

    #[test]
    fn sur_le_marteau_de_la_sorte_5_il_plonge() {
        let mut m = arena([
            Player::new(&crate::engine::kind5::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        let d = &mut m.disc;
        (d.state, d.x, d.y) = (0x84, 400.0, 280.0);
        (m.players[1].x, m.players[1].y) = (500.0, 280.0);
        assert!((0..100).any(|_| counter(&mut m, 1, 0)));
        assert!(matches!(m.players[1].state, 0x15 | 0x1b), "{:#x}", m.players[1].state);
    }

    #[test]
    fn contre_la_sorte_6_il_suit_le_foret_et_fuit_les_obus() {
        let mut m = arena([
            Player::new(&crate::engine::kind6::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.vx) = (0x88, 150.0, 200.0, 2.0);
        (m.players[1].x, m.players[1].y) = (500.0, 280.0);
        // Le disque est au-delà du filet, presque droit devant lui.
        assert!(counter(&mut m, 1, 0));
        assert!(matches!(m.players[1].state, 0 | 5), "{:#x}", m.players[1].state);
        m.disc.state = 6;
        m.players[0].state = 0x96;
        // Coincé en bas au fond, il ne plonge ni vers le bas ni vers le fond.
        (m.players[1].x, m.players[1].y) = (m.court_right - 50.0, m.court_bottom - 50.0);
        for _ in 0..50 {
            assert!(counter(&mut m, 1, 0));
            assert!(matches!(m.players[1].state, 0x15 | 0x19 | 0x17));
        }
    }

    #[test]
    fn contre_la_sorte_7_il_plonge_sur_le_super_et_hors_de_la_zone() {
        let mut m = arena([
            Player::new(&crate::engine::kind7::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        let d = &mut m.disc;
        (d.state, d.x, d.y) = (0x9c, 400.0, 150.0);
        (m.players[1].x, m.players[1].y) = (560.0, 380.0);
        m.cpu_level = 1;
        assert!((0..100).any(|_| counter(&mut m, 1, 0)));
        assert_eq!(m.players[1].state, 0x19);
        // Avant le filet, il ne fait que regarder.
        m.disc.x = 150.0;
        assert!((0..100).all(|_| !counter(&mut m, 1, 0)));
        // Une zone dans son camp : il plonge en biais vers le disque.
        (m.disc.state, m.disc.x) = (6, 400.0);
        m.players[1].state = 0;
        assert!((0..100).all(|_| !counter(&mut m, 1, 0)));
        m.players[1].zone_in_camp = true;
        assert!((0..100).any(|_| counter(&mut m, 1, 0)));
        assert_eq!((m.players[1].state, m.ai_angle), (0x19, 225.0));
    }

    #[test]
    fn contre_la_sorte_8_il_plonge_sur_la_tornade_et_saute_au_disque_teleguide() {
        let mut m = arena([
            Player::new(&crate::engine::kind8::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.settle_timer) = (0x93, 400.0, 280.0, 30);
        (m.players[1].x, m.players[1].y) = (560.0, 280.0);
        m.cpu_level = 1;
        assert!((0..200).any(|_| counter(&mut m, 1, 0)));
        assert_eq!(m.players[1].state, 0x15);
        m.disc.state = 0x9d;
        assert!((0..200).any(|_| counter(&mut m, 1, 0)));
        assert_eq!(m.players[1].state, 0xc);
        // Dans l'autre camp, il attend.
        m.disc.x = 200.0;
        assert!((0..200).all(|_| !counter(&mut m, 1, 0)));
        // Devant le tir lent, il détourne les yeux ou plonge.
        m.disc.state = 0x8b;
        while !counter(&mut m, 1, 0) {
            assert!(m.field_2c75);
        }
        assert!((0x15..=0x1c).contains(&m.players[1].state));
    }

    #[test]
    fn contre_la_sorte_9_il_saute_a_sa_boucle_et_plonge_devant_son_mur() {
        let mut m = arena([
            Player::new(&crate::engine::kind9::PROFILE, 0),
            Player::new(&crate::engine::jet::PROFILE, 1),
        ]);
        (m.players[1].x, m.players[1].y) = (560.0, 280.0);
        m.cpu_level = 1;
        // Sa boucle, à portée d'un saut.
        let d = &mut m.disc;
        (d.state, d.x, d.y, d.z, d.settle_timer) = (0x90, 540.0, 280.0, -50.0, 30);
        assert!((0..200).any(|_| counter(&mut m, 1, 0)));
        assert_eq!(m.players[1].state, 0xc);
        // Plus loin et au ras du sol, il plonge.
        (m.disc.x, m.disc.z) = (340.0, -5.0);
        assert!((0..400).any(|_| counter(&mut m, 1, 0)));
        assert_eq!(m.players[1].state, 0x15);
        // Son mur, encore dans l'autre camp, puis passé dans le sien.
        (m.disc.state, m.disc.x) = (0x92, 150.0);
        assert!(!counter(&mut m, 1, 0));
        m.disc.x = 400.0;
        for _ in 0..50 {
            assert!(counter(&mut m, 1, 0));
            assert!([0x15, 0x17, 0x18].contains(&m.players[1].state));
        }
    }

    #[test]
    fn les_secteurs_d_angle() {
        assert_eq!(sector(10.0), Some(0));
        assert_eq!(sector(350.0), Some(0));
        assert_eq!(sector(22.5), Some(1));
        assert_eq!(sector(300.0), Some(7));
        assert_eq!(sector(-10.0), None);
        assert_eq!(sector(360.0), None);
    }

    #[test]
    fn sans_est_le_secteur_est_va_aux_diagonales() {
        let mut m = jet();
        m.ai_angle = 10.0;
        assert!(aim(&mut m, 1, &WALK, Aim::NoEast));
        assert_eq!((m.players[1].state, m.ai_angle), (8, 45.0));
        m.ai_angle = 350.0;
        aim(&mut m, 1, &WALK, Aim::NoEast);
        assert_eq!((m.players[1].state, m.ai_angle), (6, 315.0));
    }

    #[test]
    fn pres_de_sa_ligne_le_plongeon_en_biais_se_redresse() {
        let mut m = jet();
        m.players[1].x = 560.0;
        m.ai_angle = 40.0;
        aim(&mut m, 1, &DIVE, Aim::Guarded);
        assert_eq!((m.players[1].state, m.ai_angle), (0x18, 90.0));
    }

    #[test]
    fn la_tenue_choisit_un_lancer() {
        let mut m = jet();
        m.cpu_level = 1;
        m.players[1].state = 0x33;
        let mut thrown = false;
        for _ in 0..200 {
            holding(&mut m, 1);
            if m.players[1].state != 0x33 {
                thrown = true;
                break;
            }
        }
        assert!(thrown);
        assert!(matches!(
            m.players[1].state,
            0x28 | 0x29 | 0x2a | 0x2b | 0x82
        ));
    }

    /// Joue le match jusqu'au bout ; rend le nombre d'images et les états
    /// pris par l'ordinateur.
    fn play(m: &mut Match) -> (i32, std::collections::BTreeSet<i32>) {
        let (mut frames, mut states) = (0, std::collections::BTreeSet::new());
        while m.flow_phase != 100 && frames < 60000 {
            crate::engine::frame::step(m, true);
            states.insert(m.players[1].state);
            frames += 1;
        }
        (frames, states)
    }

    #[test]
    fn l_ordinateur_bat_un_joueur_immobile() {
        let mut m = jet();
        let (frames, states) = play(&mut m);
        assert_eq!(m.flow_phase, 100);
        assert!(
            states.contains(&0x33),
            "l'ordinateur rattrape et tient le disque"
        );
        assert_eq!(m.games, [0, 2], "et gagne le match ({frames} images)");
    }

    #[test]
    fn l_ordinateur_de_la_sorte_2_bat_un_joueur_immobile() {
        use crate::engine::player::Player;
        let mut m = arena([
            Player::new(&crate::engine::jet::PROFILE, 0),
            Player::new(&crate::engine::kind2::PROFILE, 1),
        ]);
        let (frames, states) = play(&mut m);
        assert_eq!(m.flow_phase, 100);
        assert!(
            states.contains(&0x33),
            "l'ordinateur rattrape et tient le disque"
        );
        assert!(states.contains(&100), "et file en ruée");
        assert_eq!(m.games, [0, 2], "et gagne le match ({frames} images)");
    }
}
