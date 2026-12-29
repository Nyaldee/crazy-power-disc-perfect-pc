//! Le dessin des effets typés ([`crate::engine::effects`]) dans le tri du
//! peintre. Chaque joueur pose ses effets en deux groupes : derrière lui,
//! avant sa traînée (`FUN_00453310` pour le joueur 0, `FUN_00456c60` pour le
//! joueur 1), et devant lui, après son corps (`FUN_00454aa0`,
//! `FUN_00458230`). Le disque pose ceux de la scène de même : derrière lui,
//! avant sa traînée (`FUN_00450760`), et devant, après lui (`FUN_00452590`).
//! Les effets de premier plan viennent après tout le reste, avec les
//! particules (`FUN_0045a230`).
//! Chaque groupe parcourt, dans un ordre fixe, la plage de son émetteur dans
//! la réserve de chaque type, et pose chaque effet vivant une fois ou
//! plusieurs (les lueurs s'additionnent). Seuls les types qu'émet le code
//! porté y figurent.
//!
//! Chaque effet est un sprite transcrit ([`crate::game_sprites`]) qui reçoit
//! sa position décalée de la secousse, sa hauteur, son compteur, son angle
//! et sa teinte ; les types 0 à 3 reçoivent leur sens au lieu de l'angle et
//! de la teinte, les types 4, 5 et 7 n'ont pas de teinte, et le type 6
//! reçoit son `x` sans la secousse. Quelques-uns tirent au hasard, sur le
//! générateur du match, comme sa logique.

use crate::engine::flaws::Flaw;
use crate::data::Assets;
use crate::engine::Match;
use crate::engine::effects::{self, Effect, FLOOR_HALOS, FOREGROUND, SCENE, SCENE_SKIDS, SKIDS, Shard};
use crate::engine::goal_rays::GoalRay;
use crate::engine::kind6::missiles::Missile;
use crate::game_sprites::{self as s, GameSprite};
use crate::gfx::Gfx;
use crate::render::Renderer;
use crate::rng::Rng;
use crate::sheets::Sheets;

/// Les feuilles des effets (`EFFECT_00.ghp` à `EFFECT_02.ghp`,
/// `EFFECT_04.ghp` pour les effets `0x27`, `0x3a`, `0x3b` et `0x41`,
/// `EFFECT_05.ghp` pour les effets `0x42` et `0x43`, et `DISK_01.ghp` pour
/// l'effet `0x20`).
const SLOTS: [u8; 6] = [0x5a, 0x5b, 0x5c, 0x5e, 0x5f, 0x29];

/// Celles des effets au sol : les halos, la mire et les sceaux de la sorte 6
/// (`EFFECT_01.ghp`, `EFFECT_03.ghp`, `EFFECT_05.ghp`).
const FLOOR_SLOTS: [u8; 3] = [0x5b, 0x5d, 0x5f];

/// Celles d'un missile de la sorte 6 : sa flamme (`EFFECT_00.ghp`) et son
/// corps (`EFFECT_03.ghp`).
const MISSILE_SLOTS: [u8; 2] = [0x5a, 0x5d];

/// Ce qu'un groupe parcourt : un type, une partie de sa réserve, les
/// dérapages du disque d'un côté, les éclats ou les rayons des buts.
#[derive(Clone, Copy)]
pub enum Pass {
    Kind(u8),
    /// Les emplacements `from..to` de la réserve d'un type, quand le jeu
    /// partage la plage d'un émetteur entre deux groupes, ou n'en tient pas
    /// compte.
    Slots(u8, usize, usize),
    /// Les dérapages derrière le disque (`false`) ou devant (`true`).
    Skids(bool),
    /// Les éclats (`FUN_00494c30`).
    Shards,
    /// Les rayons des buts (`FUN_00495180`).
    GoalRays,
}

use Pass::{GoalRays, Kind, Shards, Skids, Slots};

/// Les types dessinés derrière chaque joueur, et combien de fois chaque
/// effet. Le jeu ne dessine pas l'effet `0x1f` du joueur 1, qu'il émet
/// pourtant : `FUN_00456c60` saute sa plage. Le joueur 0 ne pose ici que la
/// première moitié de sa plage de l'effet `0x2c` ; l'autre passe devant lui.
const BEHIND: [&[(Pass, usize)]; 2] = [
    &[
        (Kind(0x32), 1),
        (Kind(0x2d), 2),
        (Slots(0x2c, 0, 10), 2),
        (Kind(0x3a), 1),
        (Kind(0x10), 1),
        (Kind(0x12), 1),
        (Kind(0x13), 2),
        (Kind(0xc), 2),
        (Kind(0x15), 1),
        (Kind(0x1d), 1),
        (Kind(0x1a), 1),
        (Kind(0x1f), 2),
        (Kind(0x24), 1),
        (Kind(0xf), 1),
        (Kind(0x2b), 1),
        (Kind(0x2e), 1),
        (Kind(0x3e), 1),
    ],
    &[
        (Kind(0x32), 1),
        (Kind(0x2d), 2),
        (Kind(0x2c), 2),
        (Kind(0x3a), 1),
        (Kind(0x10), 1),
        (Kind(0x12), 1),
        (Kind(0x13), 2),
        (Kind(0xc), 2),
        (Kind(0x15), 1),
        (Kind(0x1d), 1),
        (Kind(0x1a), 1),
        (Kind(0x24), 1),
        (Kind(0x2b), 1),
        (Kind(0xf), 1),
        (Kind(0x2e), 1),
        (Kind(0x3e), 1),
    ],
];

/// Les types dessinés devant chaque joueur, et combien de fois chaque
/// effet : seul le joueur 0 y pose l'effet `0x2c` (la seconde moitié de sa
/// plage).
const FRONT: [&[(Pass, usize)]; 2] = [
    &[
        (Kind(0x42), 1),
        (Kind(0x3b), 1),
        (Kind(0x33), 1),
        (Kind(0x31), 1),
        (Shards, 1),
        (Slots(0x2c, 10, 20), 2),
        (Kind(0x2a), 1),
        (Kind(0x22), 2),
        (Kind(0x16), 1),
        (Kind(0xe), 2),
        (Kind(7), 1),
        (Kind(1), 1),
        (Kind(0xd), 2),
        (Kind(6), 1),
        (Kind(2), 1),
        (Kind(3), 1),
        (Kind(8), 2),
        (Kind(9), 2),
        (Kind(0xa), 2),
        (Kind(0xb), 5),
        (Kind(0x11), 1),
        (Kind(0x14), 2),
        (Kind(0x17), 1),
        (Kind(0x1c), 1),
        (Kind(0x26), 1),
    ],
    &[
        (Kind(0x42), 1),
        (Kind(0x3b), 1),
        (Kind(0x33), 1),
        (Kind(0x31), 1),
        (Shards, 1),
        (Kind(0x2a), 1),
        (Kind(0x22), 2),
        (Kind(0x16), 1),
        (Kind(0xe), 2),
        (Kind(7), 1),
        (Kind(1), 1),
        (Kind(0xd), 2),
        (Kind(6), 1),
        (Kind(2), 1),
        (Kind(3), 1),
        (Kind(8), 2),
        (Kind(9), 2),
        (Kind(0xa), 2),
        (Kind(0xb), 5),
        (Kind(0x11), 1),
        (Kind(0x14), 2),
        (Kind(0x17), 1),
        (Kind(0x1c), 1),
        (Kind(0x26), 1),
    ],
];

/// Les effets de la scène dessinés derrière le disque.
const BEHIND_DISC: [(Pass, usize); 27] = [
    (Kind(0x44), 1),
    (Kind(0x30), 1),
    (Kind(0x2e), 1),
    (Kind(7), 1),
    (Kind(0x2f), 1),
    (Kind(0x2a), 1),
    (Kind(0x28), 1),
    (Kind(0x27), 1),
    (Kind(0x21), 1),
    (Kind(0x29), 1),
    (Kind(0x1d), 1),
    (Kind(0x1a), 1),
    (Kind(0xf), 1),
    (Skids(false), 1),
    (Kind(5), 1),
    (Kind(8), 1),
    (Kind(9), 2),
    (Kind(0xc), 2),
    (Kind(0xe), 2),
    (Kind(0x1c), 2),
    (Kind(0x1e), 1),
    (Kind(0x23), 1),
    (Kind(0x3d), 1),
    (Kind(0x3e), 1),
    (Kind(0x3f), 1),
    (Kind(0x40), 1),
    (Kind(0x41), 1),
];

/// Les effets de la scène dessinés devant le disque.
const FRONT_DISC: [(Pass, usize); 14] = [
    (Shards, 1),
    (Kind(0x43), 1),
    (Kind(0x42), 1),
    (Kind(0xa), 1),
    (Kind(0x2b), 1),
    (Kind(0x24), 1),
    (Kind(0x20), 1),
    (Skids(true), 1),
    (Kind(4), 1),
    (GoalRays, 1),
    (Kind(0x13), 1),
    (Kind(0x15), 1),
    (Kind(0x17), 1),
    (Kind(0x25), 1),
];

/// Les effets posés au sol, sur toute leur réserve : les halos du surrégime
/// de la sorte 6, les cinq parts de son sceau et sa mire.
const FLOOR: [(Pass, usize); 7] = [
    (Slots(0x15, FLOOR_HALOS.start, FLOOR_HALOS.end), 1),
    (Slots(0x38, 0, 5), 1),
    (Slots(0x37, 0, 5), 1),
    (Slots(0x34, 0, 5), 1),
    (Slots(0x35, 0, 5), 1),
    (Slots(0x36, 0, 5), 1),
    (Slots(0x3c, 0, 2), 1),
];

/// Les effets de premier plan, dans l'ordre de `FUN_0045a230` : ceux que
/// recouvre la mise en scène d'un coup spécial, puis ceux qui la recouvrent.
const UNDER_PASSES: [(Pass, usize); 2] = [(Kind(0x19), 2), (Kind(0x1b), 2)];
const OVER_PASSES: [(Pass, usize); 3] = [(Kind(0x17), 2), (Kind(0x15), 2), (Kind(0x18), 2)];

/// Dessine les effets du joueur `j` derrière lui.
pub fn draw_behind(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    j: usize,
    rng: &Rng,
) {
    draw(r, gfx, assets, m, j, BEHIND[j], rng);
}

/// Dessine les effets du joueur `j` devant lui.
pub fn draw_front(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    j: usize,
    rng: &Rng,
) {
    draw(r, gfx, assets, m, j, FRONT[j], rng);
}

/// Dessine les effets de la scène derrière le disque.
pub fn draw_behind_disc(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    rng: &Rng,
) {
    draw(r, gfx, assets, m, SCENE, &BEHIND_DISC, rng);
}

/// La réserve des gerbes (`0x11`), où le jeu lit par erreur, à la même place, le
/// compteur de l'effet `0x26` du joueur 1 (`FUN_00458230`) : son image ne suit
/// pas son âge.
const BURSTS: u32 = 0xa888;

/// Dessine les effets de la scène devant le disque.
pub fn draw_front_disc(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match, rng: &Rng) {
    draw(r, gfx, assets, m, SCENE, &FRONT_DISC, rng);
}

/// Dessine les effets de premier plan que recouvre la mise en scène d'un
/// coup spécial.
pub fn draw_foreground_under(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    rng: &Rng,
) {
    draw(r, gfx, assets, m, FOREGROUND, &UNDER_PASSES, rng);
}

/// Dessine les effets de premier plan qui recouvrent la mise en scène.
pub fn draw_foreground_over(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    rng: &Rng,
) {
    draw(r, gfx, assets, m, FOREGROUND, &OVER_PASSES, rng);
}

/// Dessine les effets posés au sol, sous tout le reste (`FUN_0086ae20`).
pub fn draw_floor(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match, rng: &Rng) {
    if let Some(sh) = Sheets::load(r, gfx, assets, &FLOOR_SLOTS) {
        let sprites = group(m, 0, &FLOOR, |slot| sh.size(slot), rng);
        sh.draw(r, &sprites);
    }
}

/// Dessine un missile de la sorte 6 : sa flamme (`FUN_0046a980`) deux fois,
/// puis son corps (`FUN_0046a380`).
pub fn draw_missile(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    missile: &Missile,
    rng: &Rng,
) {
    if let Some(sh) = Sheets::load(r, gfx, assets, &MISSILE_SLOTS) {
        let (x, y, z) = (missile.x + m.camera[0], missile.y + m.camera[2], missile.z);
        let turn = if missile.leftward { 180.0 } else { 0.0 };
        let [cr, cg, cb] = missile.color;
        let size = |slot| sh.size(slot);
        let mut sprites = Vec::new();
        for _ in 0..2 {
            sprites.extend(s::sprite_0046a980(size, rng, x, y, z, turn));
        }
        sprites.extend(s::sprite_0046a380(size, x, y, z, missile.timer, turn, cr, cg, cb));
        sh.draw(r, &sprites);
    }
}

/// Les sprites des effets de premier plan, dans l'ordre (sans la mise en
/// scène qui s'intercale).
pub fn foreground(m: &Match, size: impl Fn(u8) -> [f32; 2] + Copy, rng: &Rng) -> Vec<GameSprite> {
    let mut out = group(m, FOREGROUND, &UNDER_PASSES, size, rng);
    out.extend(group(m, FOREGROUND, &OVER_PASSES, size, rng));
    out
}

/// Dessine le second banc de particules (`FUN_0047e010`, chaque particule
/// deux fois), décalé de la secousse : elles pâlissent en vieillissant.
pub fn draw_drifts(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match) {
    if let Some(sh) = Sheets::load(r, gfx, assets, &SLOTS) {
        let sprites = drifts(m, |slot| sh.size(slot));
        sh.draw(r, &sprites);
    }
}

/// Les sprites du second banc.
pub fn drifts(m: &Match, size: impl Fn(u8) -> [f32; 2] + Copy) -> Vec<GameSprite> {
    let [sx, sy] = [m.camera[0], m.camera[2]];
    let mut out = Vec::new();
    for p in m.particles_b.iter() {
        let [cr, cg, cb] = p.color;
        for _ in 0..2 {
            out.extend(s::sprite_0047e010(
                size,
                p.x + sx,
                p.y + sy,
                p.z,
                p.angle,
                p.timer,
                cr,
                cg,
                cb,
            ));
        }
    }
    out
}

fn draw(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    emitter: usize,
    passes: &[(Pass, usize)],
    rng: &Rng,
) {
    if let Some(sh) = Sheets::load(r, gfx, assets, &SLOTS) {
        let sprites = group(m, emitter, passes, |slot| sh.size(slot), rng);
        sh.draw(r, &sprites);
    }
}

/// Les sprites d'un groupe de l'émetteur `emitter` (0 et 1 les joueurs,
/// [`SCENE`] la scène, [`FOREGROUND`] le premier plan) : pour chaque type, les effets vivants de sa plage,
/// chacun dessiné autant de fois que le groupe le demande.
pub fn group(
    m: &Match,
    emitter: usize,
    passes: &[(Pass, usize)],
    size: impl Fn(u8) -> [f32; 2] + Copy,
    rng: &Rng,
) -> Vec<GameSprite> {
    let shake = [m.camera[0], m.camera[2]];
    let mut out = Vec::new();
    for &(pass, times) in passes {
        let (kind, pool, range) = match pass {
            Kind(kind) => {
                let (pool, range) = effects::range_of(kind, emitter);
                (kind, pool, range)
            }
            Slots(kind, from, to) => (kind, effects::range_of(kind, emitter).0, from..to),
            Skids(front) => (0, SKIDS, SCENE_SKIDS[usize::from(front)].clone()),
            Shards => {
                for e in m.fx.shards(emitter) {
                    for _ in 0..times {
                        out.extend(shard(e, shake, size));
                    }
                }
                continue;
            }
            GoalRays => {
                for ray in m.goal_rays.iter().flatten() {
                    for _ in 0..times {
                        out.extend(goal_ray(ray, shake, size));
                    }
                }
                continue;
            }
        };
        for i in range {
            let Some(mut e) = m.fx.slots(pool)[i] else { continue };
            if (kind, emitter) == (0x26, 1) && m.has(Flaw::ShockTimer) {
                e.timer = m.fx.timer(BURSTS, i);
            }
            for _ in 0..times {
                out.extend(sprite(kind, &e, shake, size, rng));
            }
        }
    }
    out
}

/// Le sprite d'un rayon de but.
fn goal_ray(ray: &GoalRay, [sx, sy]: [f32; 2], size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [cr, cg, cb] = ray.color;
    s::sprite_00495180(size, ray.x + sx, ray.y + sy, ray.z, ray.angle, cr, cg, cb)
}

/// Le sprite d'un éclat.
fn shard(e: &Shard, [sx, sy]: [f32; 2], size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [cr, cg, cb] = e.color;
    s::sprite_00494c30(size, e.x + sx, e.y + sy, e.z, e.angle, cr, cg, cb)
}

/// Le sprite d'un effet du type `kind`.
fn sprite(
    kind: u8,
    e: &Effect,
    [sx, sy]: [f32; 2],
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
) -> Option<GameSprite> {
    let (x, y, z, t, a) = (e.x + sx, e.y + sy, e.z, e.timer, e.angle);
    let [cr, cg, cb] = e.color;
    let tag = i32::from(e.tag);
    match kind {
        0 => s::sprite_00478c20(size, x, y, z, t, tag),
        1 => s::sprite_00479fe0(size, x, y, z, t, tag),
        2 => s::sprite_0047ac00(size, x, y, z, t, tag),
        3 => s::sprite_0047b110(size, x, y, z, t, tag),
        4 => s::sprite_004791a0(size, x, y, z, t, a),
        5 => s::sprite_004799b0(size, rng, x, y, z, a),
        6 => s::sprite_0047a4e0(size, e.x, y, z, t, a),
        7 => s::sprite_0047b6d0(size, x, y, z, t, a),
        8 => s::sprite_0047e560(size, x, y, z, t, a, cr, cg, cb),
        9 => s::sprite_0047eab0(size, x, y, z, t, a, cr, cg, cb),
        0xa => s::sprite_0047f000(size, x, y, z, t, a, cr, cg, cb),
        0xb => s::sprite_0047f650(size, x, y, z, t, a, cr, cg, cb),
        0xc => s::sprite_0047fcb0(size, x, y, z, t, a, cr, cg, cb),
        0xd => s::sprite_00480320(size, x, y, z, t, a, cr, cg, cb),
        0xe => s::sprite_00480980(size, x, y, z, t, a, cr, cg, cb),
        0xf => s::sprite_00480ef0(size, x, y, z, t, a, cr, cg, cb),
        0x10 => s::sprite_004817a0(size, x, y, z, t, a, cr, cg, cb),
        0x11 => s::sprite_00481fb0(size, x, y, z, t, a, cr, cg, cb),
        0x12 => s::sprite_00482500(size, x, y, z, t, a, cr, cg, cb),
        0x13 | 0x14 => s::sprite_00482cc0(size, x, y, z, t, a, cr, cg, cb),
        0x15 | 0x16 => s::sprite_00483480(size, x, y, z, t, a, cr, cg, cb),
        0x17 => s::sprite_00483ae0(size, x, y, z, t, a, cr, cg, cb),
        0x18 => s::sprite_00484000(size, x, y, z, t, a, cr, cg, cb),
        0x19 => s::sprite_004845c0(size, x, y, z, t, a, cr, cg, cb),
        0x1a => s::sprite_00484de0(size, x, y, z, t, a, cr, cg, cb),
        0x1b => s::sprite_00485640(size, x, y, z, t, a, cr, cg, cb),
        0x1c => s::sprite_00485d90(size, x, y, z, t, a, cr, cg, cb),
        0x1d => s::sprite_00486a60(size, x, y, z, t, a, cr, cg, cb),
        0x1e => s::sprite_00486550(size, x, y, z, a, cr, cg, cb),
        0x1f => s::sprite_00487000(size, x, y, z, t, a, cr, cg, cb),
        0x20 => s::sprite_00487550(size, x, y, z, t, a),
        0x21 => s::sprite_00487b70(size, rng, x, y, z, a, cr, cg, cb),
        0x22 => s::sprite_00488170(size, x, y, z, t, a, cr, cg, cb),
        0x23 => s::sprite_00488760(size, x, y, z, a, cr, cg, cb),
        0x24 => s::sprite_00488d60(size, rng, x, y, z, t, a, cr, cg, cb),
        0x25 => s::sprite_00489510(size, rng, x, y, z, a, cr, cg, cb),
        0x26 => s::sprite_00489b10(size, x, y, z, t, a, cr, cg, cb),
        0x27 => s::sprite_0048a1d0(size, x, y, z, t, a, cr, cg, cb),
        0x28 => s::sprite_0048a790(size, x, y, z, a, cr, cg, cb),
        0x29 => s::sprite_0048aca0(size, x, y, z, a, cr, cg, cb),
        0x2a => s::sprite_0048b1f0(size, x, y, z, t, a, cr, cg, cb),
        0x2b => s::sprite_0048b900(size, rng, x, y, z, t, a, cr, cg, cb),
        0x2c => s::sprite_0048c100(size, x, y, z, t, a, cr, cg, cb),
        0x2d => s::sprite_0048c830(size, x, y, z, t, a, cr, cg, cb),
        0x2e => s::sprite_0048cd60(size, x, y, z, t, a, cr, cg, cb),
        0x2f => s::sprite_0048d470(size, x, y, z, a, cr, cg, cb),
        0x30 => s::sprite_0048db20(size, x, y, z, t, a, cr, cg, cb),
        0x31 => s::sprite_0048e1f0(size, x, y, z, t, a, cr, cg, cb),
        0x32 => s::sprite_0048e970(size, rng, x, y, z, a, cr, cg, cb),
        0x33 => s::sprite_0048eed0(size, x, y, z, t, a, cr, cg, cb),
        0x34 => s::sprite_0048f610(size, rng, x, y, z, a, cr, cg, cb),
        0x35 => s::sprite_0048fb50(size, rng, x, y, z, a, cr, cg, cb),
        0x36 => s::sprite_00490090(size, rng, x, y, z, a, cr, cg, cb),
        0x37 => s::sprite_004905d0(size, rng, x, y, z, a, cr, cg, cb),
        0x38 => s::sprite_00490b10(size, rng, x, y, z, a, cr, cg, cb),
        0x3a => s::sprite_0048a1d0(size, x, y, z, t, a, cr, cg, cb),
        0x3b => s::sprite_00491050(size, x, y, z, t, a, cr, cg, cb),
        0x3c => s::sprite_004915f0(size, x, y, z, a, cr, cg, cb),
        0x3d => s::sprite_00491b00(size, x, y, z, t, a, cr, cg, cb),
        0x3e => s::sprite_004920a0(size, x, y, z, t, a, cr, cg, cb),
        0x3f => s::sprite_004927c0(size, rng, x, y, z, a, cr, cg, cb),
        0x40 => s::sprite_00492dc0(size, x, y, z, t, a, cr, cg, cb),
        0x41 => s::sprite_00493410(size, x, y, z, t, a, cr, cg, cb),
        0x42 => s::sprite_004939d0(size, x, y, z, t, a, cr, cg, cb),
        0x43 => s::sprite_00494000(size, x, y, z, t, a, cr, cg, cb),
        0x44 => s::sprite_004946e0(size, x, y, z, a, cr, cg, cb),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{jet, stage};

    fn arena() -> Match {
        let mut m = Match::new(jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        m
    }

    #[test]
    fn chaque_joueur_dessine_sa_plage() {
        let mut m = arena();
        let size = |_| [1024.0, 1024.0];
        let rng = Rng::new(1);
        m.fx_emit(0xd, 0, 0.0, 100.0, 200.0, 0.0, 0.0, 0.2, 0.4, 1.0);
        assert_eq!(
            group(&m, 0, FRONT[0], size, &rng).len(),
            2,
            "l'effet 0xd est posé deux fois"
        );
        assert!(
            group(&m, 1, FRONT[1], size, &rng).is_empty(),
            "rien dans la plage du joueur 1"
        );
        m.fx_emit_p1(0x13, 0, 0.0, 100.0, 200.0, 0.0, 0.0, 0.5, 0.5, 1.0);
        assert_eq!(group(&m, 1, BEHIND[1], size, &rng).len(), 2);
    }

    /// Le surrégime de la sorte 6 couvre le sol : les cinq parts de son
    /// sceau, et rien d'elles dans les groupes du joueur.
    #[test]
    fn le_sceau_est_pose_au_sol() {
        let mut m = arena();
        let size = |_| [1024.0, 1024.0];
        let rng = Rng::new(1);
        for kind in 0x34..=0x38 {
            m.fx_emit_p1(kind, 0, 0.0, 480.0, 280.0, 0.0, 0.0, 1.0, 1.0, 1.0);
        }
        assert_eq!(group(&m, 0, &FLOOR, size, &rng).len(), 5);
        assert!(group(&m, 1, BEHIND[1], size, &rng).is_empty());
        assert!(group(&m, 1, FRONT[1], size, &rng).is_empty());
    }

    #[test]
    fn la_scene_dessine_autour_du_disque() {
        let mut m = arena();
        let size = |_| [1024.0, 1024.0];
        let rng = Rng::new(1);
        m.fx_spawn(0, 1, 0.0, 100.0, 200.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        m.fx_spawn(0, 1, 1.0, 100.0, 200.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        m.fx_spawn(0x1c, 0, 0.0, 100.0, 200.0, 0.0, 0.0, 1.0, 0.2, 0.1);
        assert_eq!(
            group(&m, SCENE, &BEHIND_DISC, size, &rng).len(),
            3,
            "un dérapage et deux fois l'effet 0x1c"
        );
        assert_eq!(
            group(&m, SCENE, &FRONT_DISC, size, &rng).len(),
            1,
            "l'autre dérapage"
        );
    }
}
