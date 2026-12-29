//! Le cerveau d'un combattant (pour jet, `FUN_005349b0` pour le joueur 0,
//! `FUN_0054cc60` et `FUN_005643e0` pour le joueur 1) : chaque image, il
//! recalcule les boîtes du joueur, lit ses entrées ou la décision de
//! l'ordinateur ([`decide`]) selon l'état, rattrape le disque ou se fait
//! toucher, et enchaîne les états.
//!
//! Ici les états prêts, la marche, le saut et les plongeons ; [`throws`] les
//! lancers ; [`receive`] la suite des rattrapages ; [`moves`] le super et les
//! poses. Les coups spéciaux sont à chaque sorte ([`super::Moves::brain`]).

use crate::engine::flaws::Flaw;
use super::hit::get_hit;
use super::{CatchSpray, Dive, GlideWays, JumpFlash, Steering, cpu_move, decide, decide_as, fx, profile_of};
use super::{moves, receive, throws};
use crate::engine::{Match, ai, collide_box};

/// L'écart en hauteur toléré pour rattraper le disque à l'arrêt ou en plongeon.
const CATCH_Z_RANGE: f32 = 30.0;
/// Le même, pendant un saut.
const JUMP_CATCH_Z_RANGE: f32 = 20.0;

/// Une image du cerveau du joueur `j`. Le cerveau ordinateur finit l'image
/// par `cpu_tail`, puis vient ce qui suit le joueur dans tous ses états
/// ([`super::Moves::after`]), sauf dans les états qui s'arrêtent avant.
pub fn control(m: &mut Match, j: usize) {
    let profile = profile_of(m, j);
    let p = &mut m.players[j];
    p.catch_box = [0; 4];
    p.body_box = profile.body_box.at(p.x, p.y);
    p.reach_box = profile.reach_box.at(p.x, p.y);
    p.field_6b = false;
    p.anim_phase += 0.01;
    if let Some(length) = profile.constant_trail {
        m.mark_trail(j, length);
    }
    if state_frame(m, j) {
        return;
    }
    if cpu_move(m, j).is_some() {
        cpu_tail(m, j);
    }
    if let Some(after) = profile_of(m, j).moves.after {
        after(m, j);
    }
}

/// L'image de l'état courant ; rend vrai si le cerveau ordinateur s'y arrête.
fn state_frame(m: &mut Match, j: usize) -> bool {
    if let Some(stopped) = (profile_of(m, j).moves.brain)(m, j) {
        return stopped;
    }
    match m.players[j].state {
        0x15..=0x1c => diving(m, j),
        0xc8..=0xca => moves::pose(m, j),
        _ => {
            through_frame(m, j);
            false
        }
    }
}

/// Les états dont le cerveau ordinateur va toujours jusqu'à sa fin.
fn through_frame(m: &mut Match, j: usize) {
    match m.players[j].state {
        0 => ready(m, j),
        1..=8 => running(m, j),
        9 | 0x14 => gliding(m, j),
        10 => recovering(m, j),
        0xb..=0x13 => jumping(m, j),
        0x1e..=0x21 => throws::reflex_catch(m, j),
        0x27 => throws::base_throw(m, j),
        0x28 => throws::charged_throw(m, j),
        0x29 => throws::high_throw(m, j),
        0x2a => throws::curve_throw(m, j, true),
        0x2b => throws::curve_throw(m, j, false),
        0x2d => throws::snap_throw(m, j),
        0x2e => throws::snap_lob(m, j),
        0x30 => receive::pushed(m, j, false),
        0x31 => receive::sliding(m, j, false),
        0x32 => receive::parrying(m, j),
        0x33 => receive::holding(m, j),
        0x34 => receive::sliding(m, j, true),
        0x35 => receive::parried(m, j),
        0x36 => receive::catch_pose(m, j),
        0x37..=0x3a => receive::pushed(m, j, true),
        0x3b => receive::dashing(m, j),
        0x3c => receive::knocked(m, j, false),
        0x3d => receive::knocked(m, j, true),
        0x46 => moves::super_throw(m, j, true),
        0x47 => moves::super_throw(m, j, false),
        0x62 => moves::whiff(m, j),
        99 => moves::jumping_whiff(m, j),
        _ => {}
    }
}

/// La fin du cerveau ordinateur. Face au disque `0x6b`, à moins de 250 du
/// joueur 0, l'ordinateur relâche C et retire sa variante (de 1 à 3) ; entre
/// 100 et 250, une fois sur vingt seulement, sinon il tient C. Plus loin, il
/// tient C.
fn cpu_tail(m: &mut Match, j: usize) {
    if m.disc.state != 0x6b {
        return;
    }
    m.ai_target[0] = m.disc.x - m.players[0].x;
    let gap = m.ai_target[0];
    let rethink = if 250.0 <= gap {
        false
    } else if 100.0 < gap {
        m.rand_mod(20) == 0
    } else {
        true
    };
    if rethink {
        m.players[j].held[2] = false;
        m.ai_move = m.rand_mod(3) + 1;
    } else {
        m.players[j].held[2] = true;
    }
}

/// La boîte de rattrapage des états prêts ([`super::Ready::catch_box`]).
pub(crate) fn place_ready_catch_box(m: &mut Match, j: usize) {
    let catch_box = profile_of(m, j).ready.catch_box;
    let p = &mut m.players[j];
    p.catch_box = catch_box.at(p.x, p.y);
}

/// Le disque est-il dans la boîte de rattrapage du joueur ?
pub(crate) fn disc_in_catch_box(m: &Match, j: usize, z_range: f32) -> bool {
    let p = &m.players[j];
    collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, z_range)
}

/// Le début commun de tous les rattrapages : le son, la hitbox du disque
/// effacée, sa vitesse remise positive, et l'élan pris par le compteur
/// d'animation.
pub(crate) fn take_disc(m: &mut Match, j: usize, anim_rate: f32) {
    m.sounds.push(profile_of(m, j).voices.sounds.catch);
    let d = &mut m.disc;
    d.hitbox = [0; 4];
    if d.vx < 0.0 {
        d.vx = -d.vx;
    }
    if d.vy < 0.0 {
        d.vy = -d.vy;
    }
    let p = &mut m.players[j];
    p.anim_phase += (d.vx + d.vy) * anim_rate;
}

/// Les effets d'un rattrapage, autour du point `(x + 40, y − 10)` : un flash
/// devant le joueur (à `x ± 40`), décalé de `flash_dx`/`flash_dy` à la hauteur
/// `flash_z`, deux éclats à `x ± spark_dx` (le joueur 1 les reçoit en miroir,
/// le flash tourné de 180 degrés), une gerbe de 50 étincelles (angle tiré
/// sous `spray` moins `spray_base`, vitesse tirée sous `spray_speed`) et
/// 8 particules.
pub(crate) struct CatchFx {
    pub(crate) flash_dx: f32,
    pub(crate) flash_dy: f32,
    pub(crate) flash_z: f32,
    pub(crate) spark_dx: f32,
    pub(crate) spark_z: f32,
    pub(crate) spray_dx: f32,
    pub(crate) spray: i32,
    pub(crate) spray_base: f32,
    pub(crate) spray_speed: i32,
}

pub(crate) fn catch_fx(m: &mut Match, j: usize, c: CatchFx) {
    let (x, y, dz) = (m.players[j].x, m.players[j].y, m.disc.z);
    let (flash_x, flash_angle, spark_x) = if j == 0 {
        (x + 40.0 + c.flash_dx, 0.0, x + c.spark_dx)
    } else {
        ((x - 40.0) - c.flash_dx, 180.0, x - c.spark_dx)
    };
    // Les étincelles et les particules partent du côté de la sorte.
    let (side_x, spray_x, (span, base), way) = match profile_of(m, j).catch.spray[j] {
        CatchSpray::Right => (x + 40.0, x + 40.0 + c.spray_dx, (c.spray, -c.spray_base), 1.0),
        CatchSpray::Left => (x - 40.0, x - 40.0 + c.spray_dx, (c.spray, -c.spray_base), 1.0),
        CatchSpray::LeftReversed => (x - 40.0, x - 40.0, (180, 90.0), -1.0),
        CatchSpray::RightReversed => (x + 40.0, x + 40.0, (180, -90.0), -1.0),
        CatchSpray::LeftOutward => (x - 40.0, (x - 40.0) - c.spray_dx, (c.spray, c.spray_base), 1.0),
    };
    fx(
        m,
        j,
        0xb,
        0,
        flash_angle,
        flash_x,
        y + c.flash_dy,
        c.flash_z,
        0.0,
        0.2,
        0.2,
        1.0,
    );
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        fx(
            m,
            j,
            8,
            0,
            angle,
            spark_x,
            y - 25.0,
            c.spark_z,
            0.0,
            0.5,
            1.0,
            0.3,
        );
    }
    for _ in 0..50 {
        let angle = m.rand_mod(span) as f32 + base;
        let vz = -(m.rand_mod(5) as f32);
        let speed = m.rand_mod(c.spray_speed) as f32 * way;
        m.fx_emit_a(
            spray_x,
            y - 10.0,
            dz,
            [0.2, 0.4, 1.0],
            speed,
            vz,
            angle,
        );
    }
    for _ in 0..8 {
        let angle = m.rand_mod(360) as f32;
        let speed = (m.rand_mod(6) as f32 + 2.0) * way;
        m.fx_emit_b(side_x, y - 10.0, dz, [0.0, 0.3, 0.3], speed, angle);
    }
}

/// `substate` augmenté de la somme des valeurs absolues tronquées de la
/// quantité de mouvement du disque, puis multiplié par le facteur de la
/// sorte ([`super::Catch::push_scale`]) : la durée de la poussée que le
/// rattrapage transmet au joueur `j`.
pub(super) fn push_frames(m: &Match, j: usize, substate: i32, momentum: [f32; 3]) -> i32 {
    let mut n = substate;
    for axis in momentum {
        if 0.0 < axis {
            n += axis as i32;
        } else {
            n -= axis as i32;
        }
    }
    (n as f32 * profile_of(m, j).catch.push_scale) as i32
}

/// Le rattrapage depuis un état prêt (`0`, `1..8`) : le disque passe tenu
/// (`6`), le joueur en tenue (`0x34`, ou `0x31`) avec une poussée
/// `momentum · rate / durée`, et deux étincelles à `spark_dx` devant lui.
/// C'est aussi celui du plongeon de la sorte 3.
pub(crate) fn ready_catch(
    m: &mut Match,
    j: usize,
    anim_rate: f32,
    spark_dx: f32,
    spray_speed: i32,
    push_rate: f32,
) {
    take_disc(m, j, anim_rate);
    let z = 0.0;
    catch_fx(
        m,
        j,
        CatchFx {
            flash_dx: 0.0,
            flash_dy: -10.0,
            flash_z: z,
            spark_dx,
            spark_z: z,
            spray_dx: 0.0,
            spray: 180,
            spray_base: 90.0,
            spray_speed,
        },
    );
    m.disc.z = -10.0;
    let momentum = m.disc.momentum;
    let frames = push_frames(m, j, 0, momentum);
    let p = &mut m.players[j];
    p.super_code = m.disc.state;
    m.disc.state = 6;
    p.state = if m.field_2c71 { 0x31 } else { 0x34 };
    m.freeze += 3;
    (p.knock_x, p.knock_y, p.knock_z) = (momentum[0], momentum[1], momentum[2]);
    p.substate = frames;
    if p.substate == 0 {
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
    } else {
        let n = p.substate as f32;
        p.vx = (momentum[0] * push_rate) / n;
        p.vy = (momentum[1] * push_rate) / n;
        p.speed = (momentum[2] * push_rate) / n;
    }
}

/// État `0`, prêt : lit les entrées, rattrape le disque qui entre dans sa
/// boîte, ou se fait toucher par un disque qui ne se rattrape pas. Certaines
/// sortes s'y arrêtent net ([`super::Ready::halts`]).
fn ready(m: &mut Match, j: usize) {
    let profile = profile_of(m, j);
    let ready = &profile.ready;
    m.shouted[j] = false;
    let p = &mut m.players[j];
    p.facing_scale = 1.0;
    p.z = 0.0;
    if ready.halts {
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
    }
    decide(m, 0, j);
    place_ready_catch_box(m, j);
    if !m.disc.uncatchable {
        if disc_in_catch_box(m, j, CATCH_Z_RANGE) {
            // Les éclats sont en miroir au joueur 1 : retournés, ils restent à droite.
            let spark_dx = if j == 1 && profile.catch.p1_ready_sparks_stay && m.has(Flaw::Flair) { -10.0 } else { 10.0 };
            ready_catch(m, j, profile.catch.anim_rates[0], spark_dx, 10, ready.idle_push);
        }
    } else {
        get_hit(m, j);
    }
    cycle(m, j, ready.idle_cycle);
}

/// États `1..8`, la marche : comme l'état prêt, avec un autre élan.
fn running(m: &mut Match, j: usize) {
    let profile = profile_of(m, j);
    let ready = &profile.ready;
    m.shouted[j] = false;
    m.players[j].facing_scale = 1.0;
    decide(m, 0, j);
    place_ready_catch_box(m, j);
    if !m.disc.uncatchable {
        if disc_in_catch_box(m, j, CATCH_Z_RANGE) {
            ready_catch(m, j, profile.catch.anim_rates[1], 10.0, 20, ready.run_push);
        }
    } else {
        get_hit(m, j);
    }
    cycle(m, j, ready.run_cycle);
}

/// Le sous-état avance et reboucle après `last`, s'il y a un cycle.
fn cycle(m: &mut Match, j: usize, last: Option<i32>) {
    let p = &mut m.players[j];
    p.substate += 1;
    if let Some(last) = last
        && last < p.substate
    {
        p.substate = 0;
    }
}

/// État `10`, la reprise : quelques images sans commande, puis l'état prêt.
fn recovering(m: &mut Match, j: usize) {
    let last = profile_of(m, j).ready.recovery;
    m.shouted[j] = false;
    decide(m, 99999, j);
    let p = &mut m.players[j];
    p.substate += 1;
    if last < p.substate {
        p.state = 0;
        p.substate = 0;
    }
    get_hit(m, j);
}

/// États `0xb..0x13`, le saut (B) : dans les 20 premières images, un disque
/// en l'air (`z < −10`) se rattrape (la boîte ne suit le joueur qu'au
/// début) ; ensuite le joueur peut être touché. La physique le fait
/// retomber ; chez les sortes qui planent, le saut continue en plané.
fn jumping(m: &mut Match, j: usize) {
    let jump = &profile_of(m, j).jump;
    m.shouted[j] = false;
    m.players[j].facing_scale = 1.0;
    if m.players[j].substate < jump.catch_frames {
        place_ready_catch_box(m, j);
    }
    let mode = if m.players[j].substate < jump.early_frames {
        jump.early_mode
    } else {
        jump.late_mode
    };
    decide(m, mode, j);
    if !jump.counts_late {
        m.players[j].substate += 1;
    }
    if m.players[j].substate < 0x15 {
        if m.disc.z < -10.0 && !m.disc.uncatchable && disc_in_catch_box(m, j, JUMP_CATCH_Z_RANGE) {
            jump_catch(m, j);
        }
    } else {
        get_hit(m, j);
    }
    if jump.counts_late {
        m.players[j].substate += 1;
    }
    let p = &mut m.players[j];
    if let Some(glide) = &jump.glide
        && glide.after < p.substate
    {
        // Les directions qui reculent : la gauche pour le joueur 0, la
        // droite pour le joueur 1.
        let backward = if j == 0 {
            [0xc, 0x10, 0x12]
        } else {
            [0xd, 0x11, 0x13]
        };
        let backs = backward.contains(&p.state);
        let back = match glide.ways {
            GlideWays::Mirrored => backs,
            GlideWays::P1Swapped => backs != (j == 1),
            GlideWays::Single => false,
        };
        p.state = if back { 0x14 } else { 9 };
        p.substate = 0;
    }
}

/// États `9` et `0x14`, le plané (sortes qui planent) : le joueur peut y
/// être touché, et la physique le pose. Il s'y dirige sur un cycle ou lit
/// un mode ([`super::Steering`]).
fn gliding(m: &mut Match, j: usize) {
    m.shouted[j] = false;
    let glide = profile_of(m, j)
        .jump
        .glide
        .as_ref()
        .expect("seules les sortes qui planent passent en plané");
    match glide.steering {
        Steering::Cycle(last) => {
            cycle(m, j, last);
            decide(m, 0x1f, j);
        }
        Steering::Mode(mode) => {
            decide(m, mode, j);
            m.players[j].substate += 1;
        }
    }
    get_hit(m, j);
}

/// Le rattrapage en l'air, ses éclats à la hauteur du disque.
fn jump_catch(m: &mut Match, j: usize) {
    let anim_rate = profile_of(m, j).catch.anim_rates[2];
    take_disc(m, j, anim_rate);
    let dz = m.disc.z;
    let p1_flash = if m.has(Flaw::Flair) { profile_of(m, j).jump.p1_flash } else { JumpFlash::Mirrored };
    let (flash_dx, flash_dy) = match (j, p1_flash) {
        (0, _) | (_, JumpFlash::Mirrored) => (-dz, 10.0),
        (_, JumpFlash::Raised) => (-dz, -10.0),
        (_, JumpFlash::Behind) => (-80.0 - dz, -10.0),
    };
    catch_fx(
        m,
        j,
        CatchFx {
            flash_dx,
            flash_dy,
            flash_z: dz,
            spark_dx: -dz,
            spark_z: dz,
            spray_dx: -dz,
            spray: 180,
            spray_base: 90.0,
            spray_speed: 20,
        },
    );
    hold_in_air(m, j);
}

/// Le disque rattrapé en l'air est tenu : la pose `0x36`, le disque à l'état
/// `0x32`, et une petite part de son élan.
pub(crate) fn hold_in_air(m: &mut Match, j: usize) {
    let momentum = m.disc.momentum;
    let share = profile_of(m, j).jump.catch_momentum;
    let p = &mut m.players[j];
    p.state = 0x36;
    p.substate = 0;
    p.super_code = m.disc.state;
    m.disc.state = 0x32;
    m.freeze += 3;
    if momentum[0] != 0.0 {
        p.vx += momentum[0] * share[0];
    }
    if momentum[1] != 0.0 {
        p.vy += momentum[1] * share[1];
    }
    p.speed = if momentum[2] == 0.0 {
        0.0
    } else {
        momentum[2] * share[2] + p.speed
    };
}

/// Les angles de la traînée et des étincelles d'un plongeon `0x15..0x1c`.
fn dive_angles(state: i32) -> (f32, f32) {
    match state {
        0x15 => (180.0, 0.0),
        0x16 => (0.0, 180.0),
        0x17 => (270.0, 90.0),
        0x18 => (90.0, 270.0),
        0x19 => (225.0, 45.0),
        0x1a => (315.0, 135.0),
        0x1b => (135.0, 315.0),
        _ => (45.0, 225.0),
    }
}

/// États `0x15..0x1c`, le plongeon : dirigeable les 10 premières images
/// (B, le mode de la sorte ; l'ordinateur, la tranche du plongeon de sa
/// décision), il rattrape le disque dans une boîte allongée devant le
/// joueur ; à sa fin, la reprise `10`, où le cerveau ordinateur s'arrête.
fn diving(m: &mut Match, j: usize) -> bool {
    let dive = profile_of(m, j)
        .dive
        .as_ref()
        .expect("une sorte sans plongeon commun a le sien dans ses coups");
    if m.players[j].substate < 0xb {
        decide_as(m, dive.mode, ai::DIVE_MODE, j);
    } else {
        decide(m, 999999, j);
    }
    if m.players[j].substate == 1 {
        m.sounds.push(profile_of(m, j).voices.sounds.dash);
    }
    if let Some(sound) = dive.whirl
        && j == 0
        && m.players[j].substate % 8 == 0
    {
        m.sounds.push(sound);
    }
    m.players[j].substate += 1;
    let substate = m.players[j].substate;
    if dive.frames <= substate {
        m.players[j].state = 10;
        m.players[j].substate = 0;
        return true;
    }
    if dive.vulnerable[j].contains(&substate) {
        get_hit(m, j);
    }
    m.mark_trail(j, 10);
    if dive.whirl.is_some() {
        whirl_dust(m, j);
    }
    let p = &mut m.players[j];
    let state = p.state;
    if (0x15..=0x1c).contains(&state) {
        if substate < dive.catch_until {
            p.catch_box = dive.catch_boxes[(state - 0x15) as usize].at(p.x, p.y);
        }
        dive_trail(m, j, substate);
    }
    if !m.disc.uncatchable && disc_in_catch_box(m, j, CATCH_Z_RANGE) {
        dive_catch(m, j, dive);
    }
    false
}

/// La poussière d'un plongeon en vrille, au hasard à 20 du joueur.
fn whirl_dust(m: &mut Match, j: usize) {
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    let ty = (m.rand_mod(40) as f32 + y) - 20.0;
    let tx = (m.rand_mod(40) as f32 + x) - 20.0;
    let angle = m.rand_mod(360) as f32;
    fx(m, j, 0x10, 0, angle, tx, ty, z, 0.0, 1.0, 0.8, 0.6);
}

/// Les effets du plongeon `0x15..0x1c` à son image `substate` : la traînée
/// et la poussière du départ, puis une étincelle une image sur deux.
pub(crate) fn dive_trail(m: &mut Match, j: usize, substate: i32) {
    let state = m.players[j].state;
    dive_trail_as(m, j, state, substate, 0.0);
}

/// [`dive_trail`] du plongeon `state`, l'anneau du départ tourné de `ring`.
pub(crate) fn dive_trail_as(m: &mut Match, j: usize, state: i32, substate: i32, ring: f32) {
    let trail = &profile_of(m, j).p1_dive_trail;
    let mirrors = j == 1 && trail.mirrored.contains(&state);
    let flawed = j == 1 && m.has(Flaw::Flair);
    let swaps = flawed && trail.swaps_dust && matches!(state, 0x15 | 0x16);
    let dust = if flawed && trail.triples_dust && state == 0x18 { 3 } else { 1 };
    let p = &m.players[j];
    let (x, y, z) = (p.x, p.y, p.z);
    let (trail_angle, spark_angle) = dive_angles(state);
    let trail_angle = if swaps { 180.0 - trail_angle } else { trail_angle };
    if substate == 2 {
        for _ in 0..dust {
            fx(m, j, 0x12, 0, trail_angle, x, y, z, 0.0, 1.0, 0.7, 0.4);
        }
        fx(m, j, 0xf, 0, ring, x, y, z, 0.0, 1.0, 0.8, 0.6);
    }
    let last = if state == 0x16 { 0xe } else { 0xd };
    if 2 < substate && substate < last && substate % 2 == 0 {
        // (La sorte 2 écrit l'écart en y de son joueur 1 `(r − 40) + (y − 20)` : la même
        // valeur, au dernier bit près d'une position d'effet.)
        let spread_x = |m: &mut Match| {
            let r = m.rand_mod(80);
            if mirrors {
                x - (r - 40) as f32
            } else {
                r as f32 + (x - 40.0)
            }
        };
        let (sx, sy) = match state {
            0x15 | 0x16 => (x, m.rand_mod(80) as f32 + (y - 60.0)),
            0x17 | 0x18 => (spread_x(m), y),
            _ => {
                let sy = m.rand_mod(80) as f32 + (y - 40.0);
                (spread_x(m), sy)
            }
        };
        fx(m, j, 0x11, 0, spark_angle, sx, sy, z, 0.0, 0.2, 0.5, 1.0);
    }
}

/// Le rattrapage en plongeon : le disque tenu (`6`) à la hauteur du joueur,
/// la réception `0x37..0x3a` selon la direction (ou `0x30`), et une poussée
/// répartie sur la durée qu'elle donne. Un plongeon vers son propre but est
/// freiné.
pub(crate) fn dive_catch(m: &mut Match, j: usize, dive: &Dive) {
    take_disc(m, j, dive.anim_rate);
    catch_fx(
        m,
        j,
        CatchFx {
            flash_dx: 0.0,
            flash_dy: -10.0,
            flash_z: 0.0,
            spark_dx: 10.0,
            spark_z: 0.0,
            spray_dx: 0.0,
            spray: 360,
            spray_base: 0.0,
            spray_speed: 20,
        },
    );
    let momentum = m.disc.momentum;
    let frames = push_frames(m, j, m.players[j].substate, momentum);
    let brakes_forward = dive.p1_brakes_forward && m.has(Flaw::DiveBrake);
    let p = &mut m.players[j];
    p.super_code = m.disc.state;
    m.disc.state = 6;
    m.disc.y = p.y;
    m.freeze += 3;
    let backward = if j == 0 || brakes_forward {
        [0x15, 0x19, 0x1b]
    } else {
        [0x16, 0x1a, 0x1c]
    };
    if backward.contains(&p.state) {
        p.vx *= dive.brake;
        p.vy *= dive.brake;
    }
    if m.field_2c71 {
        p.state = 0x30;
    } else if (0x15..=0x1c).contains(&p.state) {
        p.state = dive.receptions[(p.state - 0x15) as usize];
    }
    (p.knock_x, p.knock_y, p.knock_z) = (momentum[0], momentum[1], momentum[2]);
    p.substate = frames;
    if p.substate == 0 {
        p.vx = 0.0;
        p.vy = 0.0;
        p.speed = 0.0;
    } else {
        p.vx += momentum[0] * dive.push;
        p.vy += momentum[1] * dive.push;
        let n = p.substate as f32;
        p.knock_x = p.vx / n;
        p.knock_y = p.vy / n;
    }
    p.knock_z = p.substate as f32;
    p.substate = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Buttons;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        m.court_top = 100.0;
        m.court_left = 17.0;
        m.court_right = 623.0;
        m.court_bottom = 400.0;
        m.center_x = 320.0;
        m.players[0].x = 200.0;
        m.players[0].y = 250.0;
        m
    }

    #[test]
    fn a_l_arret_le_disque_qui_arrive_est_rattrape() {
        let mut m = arena();
        m.disc.x = 220.0;
        m.disc.y = 250.0;
        m.disc.z = -5.0;
        m.disc.vx = -6.0;
        m.disc.hitbox = [202, 232, 238, 268];
        m.disc.state = 0x65;
        m.disc.momentum = [-6.0, 1.0, 0.0];
        control(&mut m, 0);
        let p = &m.players[0];
        assert_eq!(p.state, 0x34, "en tenue");
        assert_eq!(
            p.super_code, 0x65,
            "le code de super vient de l'état du disque"
        );
        assert_eq!((m.disc.state, m.disc.z, m.disc.vx), (6, -10.0, 6.0));
        assert_eq!(m.freeze, 3);
        // |−6| + |1| = 7, × 0,28 = 1,96 → 1, puis +1 en fin d'image.
        assert_eq!(p.substate, 2);
        assert!((p.vx + 4.8).abs() < 1e-5 && (p.vy - 0.8).abs() < 1e-5);
        assert_eq!(m.sounds.flush(), vec![5]);
    }

    #[test]
    fn la_reprise_dure_quatre_images() {
        let mut m = arena();
        m.players[0].state = 10;
        for _ in 0..3 {
            control(&mut m, 0);
            assert_eq!(m.players[0].state, 10);
        }
        control(&mut m, 0);
        assert_eq!((m.players[0].state, m.players[0].substate), (0, 0));
    }

    #[test]
    fn le_plongeon_dure_treize_images_puis_reprend() {
        let mut m = arena();
        m.input[0] = Buttons {
            a: true,
            right: true,
            ..Buttons::default()
        };
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 0x16);
        // L'image de l'état prêt a déjà avancé le sous-compteur à 1.
        assert_eq!(m.players[0].substate, 1);
        m.input[0] = Buttons::default();
        for _ in 0..12 {
            control(&mut m, 0);
            assert_eq!(m.players[0].state, 0x16);
        }
        control(&mut m, 0);
        assert_eq!(m.players[0].state, 10);
        let p = &m.players[0];
        assert_eq!(p.catch_box, [0; 4], "hors de l'état, plus de boîte");
    }

    #[test]
    fn en_plongeon_la_boite_s_allonge_devant() {
        let mut m = arena();
        m.players[0].state = 0x16;
        m.players[0].substate = 3;
        control(&mut m, 0);
        assert_eq!(m.players[0].catch_box, [200, 210, 280, 290]);
        assert!(m.trail_on[0]);
    }
}
