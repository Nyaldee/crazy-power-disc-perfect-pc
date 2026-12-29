//! Le décor du match, dans l'ordre du jeu : le fond (`FUN_00861bf0`),
//! dessiné avant tout le reste, avec ses spectateurs, les objets du court
//! qui tremblent quand on les heurte et le tableau de score (les points, les
//! manches gagnées, le chrono) ; puis le premier plan (`FUN_00868cc0`),
//! dessiné après le tri du peintre, et l'arbitre (`FUN_00765b40`), commun à
//! tous les stages. Chaque élément est un sprite transcrit de sa fonction
//! ([`crate::game_sprites`]) ; ce module en reprend les appels, avec les
//! arguments du jeu. Tout est décalé de la secousse de l'écran, sauf deux
//! palmiers du premier plan du stage 0, qu'elle déplace de 1,4 et 1,6 fois
//! plus (la parallaxe).
//!
//! Chaque stage a sa feuille de décor (`STAGE_n_0.ghp`), que son chargement
//! (`FUN_0040a8d0` pour le stage 0, puis `FUN_0040a940`…) range toujours à
//! l'emplacement `0x46`. Les obstacles des stages 3 et 4 se dessinent dans le
//! tri du peintre (`crate::matchview`), comme ceux que pose le boss ; les plots
//! du stage 5, eux, font partie du fond.

use crate::data::Assets;
use crate::engine::Match;
use crate::engine::obstacles::Kind;
use crate::game_sprites::{self as s, GameSprite};
use crate::gfx::Gfx;
use crate::render::Renderer;
use crate::rng::Rng;
use crate::sheets::Sheets;

/// Les feuilles communes du décor et de l'arbitre.
const SLOTS: [u8; 5] = [0x32, 0x33, 0x34, 0x3c, 0x50];

/// Les feuilles des obstacles que pose le boss, celles des effets
/// (`EFFECT_00.ghp` à `EFFECT_03.ghp` et `EFFECT_05.ghp`).
const OBSTACLE_SLOTS: [u8; 5] = [0x5a, 0x5b, 0x5c, 0x5d, 0x5f];

/// La feuille de la zone de la sorte 7 (`EFFECT_02.ghp`).
const ZONE_SLOT: u8 = 0x5c;

/// L'emplacement de la feuille du stage.
const STAGE_SLOT: u8 = 0x46;

/// La feuille de chaque stage.
const STAGE_SHEETS: [&str; 6] = [
    "STAGE_1_0.ghp",
    "STAGE_2_0.ghp",
    "STAGE_3_0.ghp",
    "STAGE_4_0.ghp",
    "STAGE_5_0.ghp",
    "STAGE_6_0.ghp",
];

/// La taille de chaque feuille.
type Size<'a> = &'a dyn Fn(u8) -> [f32; 2];

fn load(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match) -> Option<Sheets> {
    Sheets::load_with(
        r,
        gfx,
        assets,
        &SLOTS,
        &[(STAGE_SLOT, STAGE_SHEETS[m.stage])],
    )
}

/// Dessine le fond et le tableau de score.
pub fn draw_back(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match) {
    if let Some(sh) = load(r, gfx, assets, m) {
        sh.draw(r, &back(m, &|slot| sh.size(slot)));
    }
}

/// Dessine le premier plan, puis l'arbitre.
pub fn draw_front(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match) {
    if let Some(sh) = load(r, gfx, assets, m) {
        let size = |slot| sh.size(slot);
        sh.draw(r, &front(m, &size));
        sh.draw(r, &referee(m, size).into_iter().collect::<Vec<_>>());
    }
}

/// Dessine l'obstacle `i`, à sa place dans le tri du peintre.
pub fn draw_obstacle(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match, i: usize) {
    if let Some(sh) = Sheets::load_with(r, gfx, assets, &OBSTACLE_SLOTS, &[(STAGE_SLOT, STAGE_SHEETS[m.stage])]) {
        let sprites = obstacle(m, i, |slot| sh.size(slot));
        sh.draw(r, &sprites);
    }
}

/// Dessine au sol la zone interdite de la sorte 7, l'obstacle `i`.
pub fn draw_zone(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match, i: usize) {
    if let Some(sh) = Sheets::load(r, gfx, assets, &[ZONE_SLOT]) {
        sh.draw(r, &zone(m, i, |slot| sh.size(slot)));
    }
}

/// La zone de la sorte 7, étirée sur sa boîte : le trou sombre
/// (`FUN_0088e500`), puis deux fois sa lueur (`FUN_0088ea00`), qui le dépasse
/// d'un cinquième vers le haut et vacille au hasard.
fn zone(m: &Match, i: usize, size: impl Fn(u8) -> [f32; 2] + Copy) -> Vec<GameSprite> {
    let [left, top, right, bottom] = m.obstacles[i].hitbox;
    let (sx, sy) = (m.camera[0], m.camera[2]);
    let glow = || s::sprite_0088ea00(size, &m.rng, left, top, right, bottom, sx, sy);
    let hole = s::sprite_0088e500(size, left, top, right, bottom, sx, sy);
    [hole, glow(), glow()].into_iter().flatten().collect()
}

/// Un obstacle (`FUN_0088bdd0`). Sur la feuille du stage, le garde-but
/// (`FUN_0088c9d0`) tremble au hasard de deux pixels ; le déflecteur
/// (`FUN_0088d6f0`) suit le tremblement du filet, et son image son compteur.
/// Ceux du boss sont sur les feuilles des effets : la bombe (`FUN_0088ce00`,
/// et sa cible au sol `FUN_0088d2c0` une fois posée), la boule de feu (deux
/// anneaux, quatre flammes `FUN_0088df50` à un quart de tour, un cœur
/// `FUN_0088db00`), le rayon (cinq couches, puis quatre souffles à sa source
/// `FUN_008908b0`) et sa charge (`FUN_008910d0`).
/// Les plots du stage 5 et la zone de la sorte 7 n'y ont pas d'image : le fond
/// dessine les uns, [`zone`] l'autre.
pub fn obstacle(m: &Match, i: usize, size: impl Fn(u8) -> [f32; 2] + Copy) -> Vec<GameSprite> {
    let o = &m.obstacles[i];
    let (x, y, z, t) = (o.x + m.camera[0], o.y + m.camera[2], o.z, o.timer);
    let mut out = Vec::new();
    match o.kind {
        Kind::GoalGuard => out.extend(s::sprite_0088c9d0(size, &m.rng, x, y)),
        Kind::Deflector => out.extend(s::sprite_0088d6f0(size, &m.rng, m.wall_shake[0] + x, y, t)),
        Kind::Bomb => {
            out.extend(s::sprite_0088ce00(size, o.variant, x, y, z, t));
            if o.variant == 1 {
                out.extend(s::sprite_0088d2c0(size, x, y, t));
            }
        }
        Kind::FireBall => {
            let x = m.wall_shake[0] + x;
            let turn = (t * 28) as f32;
            out.extend(s::sprite_00486a60(size, x, y, z, 5, turn, 1.0, 0.5, 0.2));
            out.extend(s::sprite_00486a60(size, x, y, z, 8, turn, 1.0, 0.2, 0.0));
            for quarter in 0..4 {
                out.extend(s::sprite_0088df50(size, &m.rng, x, y, z, t + quarter * 90));
            }
            out.extend(s::sprite_0088db00(size, x, y, z, t));
        }
        Kind::Beam => {
            out.extend(s::sprite_008902d0(size, &m.rng, x, y, z));
            out.extend(s::sprite_0088fd00(size, &m.rng, x, y, z));
            out.extend(s::sprite_0088eff0(size, x, y, z, t));
            out.extend(s::sprite_0088f5d0(size, x, y, z, t));
            let (away, angle) = if 320.0 <= o.x { (-1.0, 180.0) } else { (1.0, 0.0) };
            for (dx, dy, dz) in [(80.0, 0.0, 0.0), (120.0, -100.0, 100.0)] {
                for late in [0, 6] {
                    out.extend(s::sprite_008908b0(size, away * dx + x, y + dy, z + dz, t + late, angle));
                }
            }
        }
        Kind::Charge => out.extend(s::sprite_008910d0(size, x, y, z, t)),
        Kind::Pad | Kind::Zone => {}
    }
    out
}

/// L'arbitre (`FUN_00765b40`) : posé sur la ligne que suit la manche, au
/// milieu du court, sa pose est la phase de la manche et son image avance
/// avec le compteur de la manche. Les poses hors de 0 à 9 ne dessinent rien.
pub fn referee(m: &Match, size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let (sx, sy) = (m.camera[0], m.camera[2]);
    s::sprite_00765b40(
        size,
        m.judge_x + sx,
        m.judge_y + sy,
        m.round_phase,
        m.round_timer,
    )
}

/// Ce que lit le décor : la secousse, le compteur du stage, la boîte du
/// filet et le tremblement des objets du court (`+0x15f68`…`+0x15f88` :
/// filet, mur du haut, mur du bas, but droit, but gauche).
struct Scene {
    sx: f32,
    sy: f32,
    t: i32,
    box_top: i32,
    box_bottom: i32,
    shake: [f32; 5],
}

impl Scene {
    fn of(m: &Match) -> Scene {
        let [_, box_top, _, box_bottom] = m.net_box;
        Scene {
            sx: m.camera[0],
            sy: m.camera[2],
            t: m.stage_frames,
            box_top,
            box_bottom,
            shake: m.wall_shake,
        }
    }
}

/// Le fond (`FUN_00861bf0`), `size` donnant la taille de chaque feuille.
/// Aux stages 3 et 4, un élément du filet se pose après le tableau de score.
pub fn back(m: &Match, size: Size) -> Vec<GameSprite> {
    let c = Scene::of(m);
    let (sprites, over_board) = match m.stage {
        0 => (back_0(m, &c, size), None),
        1 => (back_1(m, &c, size), None),
        2 => (back_2(m, &c, size), None),
        3 => (
            back_3(m, &c, size),
            s::sprite_00850e90(size, c.sx, c.sy, c.shake[0], m.center_x, c.box_top),
        ),
        4 => (
            back_4(m, &c, size),
            s::sprite_00856c20(size, c.sx, c.sy, c.shake[0], m.center_x, c.box_top),
        ),
        5 => (back_5(m, &c, size), None),
        _ => return Vec::new(),
    };
    let mut out: Vec<GameSprite> = sprites.into_iter().flatten().collect();
    out.extend(BOARDS[m.stage].draw_back(m, &c, size));
    out.extend(over_board);
    out
}

/// Le premier plan (`FUN_00868cc0`).
pub fn front(m: &Match, size: Size) -> Vec<GameSprite> {
    let c = Scene::of(m);
    let sprites = match m.stage {
        0 => front_0(&c, size),
        1 => front_1(&c, size),
        2 => front_2(&c, size),
        3 => front_3(&c, size),
        4 => front_4(&c, size),
        5 => front_5(&c, size),
        _ => return Vec::new(),
    };
    let mut out: Vec<GameSprite> = sprites.into_iter().flatten().collect();
    out.extend(BOARDS[m.stage].draw_front(m, &c, size));
    out
}

/// Le stage 0 : les spectateurs, puis les objets du court.
fn back_0(m: &Match, c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        t,
        box_top,
        box_bottom,
        shake,
    } = *c;
    vec![
        s::sprite_0083d3f0(size, sx, sy),
        s::sprite_008418f0(size, 325.0 + sx, -122.0 + sy, 360.0),
        s::sprite_0083ceb0(size, 66.0 + sx, -87.0 + sy, 360.0),
        s::sprite_00838910(size, 316.0 + sx, -64.0 + sy, t + 8, 360.0),
        s::sprite_00838330(size, 267.0 + sx, -56.0 + sy, t + 2, 0.0),
        s::sprite_0083a490(size, 368.0 + sx, -42.0 + sy, t + 6, 0.0),
        s::sprite_00839970(size, 202.0 + sx, -34.0 + sy, 0.0),
        s::sprite_0083b050(size, 157.0 + sx, -49.0 + sy, t + 2, 360.0),
        s::sprite_0083c970(size, -8.0 + sx, -20.0 + sy, 360.0),
        s::sprite_0083c970(size, 442.0 + sx, -18.0 + sy, 0.0),
        s::sprite_00837840(size, 149.0 + sx, -16.0 + sy, 0.0),
        s::sprite_00838ef0(size, 502.0 + sx, 14.0 + sy, 0.0),
        s::sprite_00837d50(size, 164.0 + sx, 19.0 + sy, t + 4, 360.0),
        s::sprite_0083c430(size, 385.0 + sx, 25.0 + sy, 0.0),
        s::sprite_0083aa70(size, 282.0 + sx, 21.0 + sy, t + 10, 0.0),
        s::sprite_0083c430(size, 385.0 + sx, 25.0 + sy, 360.0),
        s::sprite_00839eb0(size, 348.0 + sx, 31.0 + sy, t + 4, 0.0),
        s::sprite_00838910(size, 70.0 + sx, 32.0 + sy, t + 8, 0.0),
        s::sprite_0083b6f0(size, 340.0 + sx, 55.0 + sy, t + 2, 0.0),
        s::sprite_00838910(size, 204.0 + sx, 56.0 + sy, t + 2, 360.0),
        s::sprite_0083bd90(size, 419.0 + sx, 62.0 + sy, t + 2, 0.0),
        s::sprite_0083b6f0(size, 73.0 + sx, 62.0 + sy, t + 2, 360.0),
        s::sprite_00837330(size, 137.0 + sx, 62.0 + sy, 0.0),
        s::sprite_0083bd90(size, 167.0 + sx, 65.0 + sy, t + 2, 360.0),
        s::sprite_00838910(size, 470.0 + sx, 70.0 + sy, t + 10, 360.0),
        s::sprite_008418f0(size, -230.0 + sx, 64.0 + sy, 0.0),
        s::sprite_0083ceb0(size, 548.0 + sx, 75.0 + sy, 0.0),
        s::sprite_00837330(size, 555.0 + sx, 101.0 + sy, 0.0),
        s::sprite_00837d50(size, 396.0 + sx, 104.0 + sy, t + 6, 360.0),
        s::sprite_00837840(size, 518.0 + sx, 111.0 + sy, 360.0),
        s::sprite_00839430(size, 151.0 + sx, 114.0 + sy, 0.0),
        s::sprite_00838910(size, 85.0 + sx, 122.0 + sy, t + 4, 360.0),
        s::sprite_0083b050(size, 108.0 + sx, 127.0 + sy, t + 2, 0.0),
        s::sprite_00838330(size, 454.0 + sx, 133.0 + sy, t, 0.0),
        s::sprite_00837d50(size, 36.0 + sx, 136.0 + sy, t + 8, 0.0),
        s::sprite_0083e360(size, sx, sy, shake[1], box_top),
        s::sprite_0083e740(size, sx, sy, shake[2], box_bottom),
        s::sprite_0083f6c0(size, sx, sy, shake[3]),
        s::sprite_0083eb20(size, sx, sy, shake[0], m.center_x, box_top, box_bottom),
        s::sprite_0083faa0(size, sx, sy, shake[3]),
        s::sprite_0083fe80(size, sx, sy, shake[4]),
        s::sprite_0083d7c0(size, sx, sy, shake[1], box_top),
        s::sprite_0083df80(size, sx, sy, shake[0], m.center_x, box_top, box_bottom),
        s::sprite_00840260(size, sx, sy, box_top),
    ]
}

/// Le stage 1 : les spectateurs, puis les objets du court.
fn back_1(m: &Match, c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        t,
        box_top,
        box_bottom,
        shake,
    } = *c;
    vec![
        s::sprite_00843480(size, sx, sy),
        s::sprite_00838330(size, 228.0 + sx, -154.0 + sy, t + 8, 0.0),
        s::sprite_00837330(size, 316.0 + sx, -146.0 + sy, 0.0),
        s::sprite_0083c970(size, 391.0 + sx, -125.0 + sy, 0.0),
        s::sprite_00837840(size, 263.0 + sx, -108.0 + sy, 0.0),
        s::sprite_0083bd90(size, 280.0 + sx, -73.0 + sy, t + 10, 0.0),
        s::sprite_0083ceb0(size, 454.0 + sx, -63.0 + sy, 0.0),
        s::sprite_0083b050(size, 359.0 + sx, -62.0 + sy, t + 10, 360.0),
        s::sprite_0083b6f0(size, 318.0 + sx, -60.0 + sy, t + 5, 0.0),
        s::sprite_00838330(size, 413.0 + sx, -52.0 + sy, t + 8, 0.0),
        s::sprite_0083b6f0(size, 446.0 + sx, -7.0 + sy, t + 20, 0.0),
        s::sprite_0083aa70(size, 329.0 + sx, -4.0 + sy, t + 10, 0.0),
        s::sprite_00838910(size, 275.0 + sx, sy, t + 20, 0.0),
        s::sprite_00837d50(size, 210.0 + sx, 1.0 + sy, t, 0.0),
        s::sprite_0083bd90(size, 29.0 + sx, 24.0 + sy, t + 5, 360.0),
        s::sprite_00838910(size, 132.0 + sx, 27.0 + sy, t + 10, 360.0),
        s::sprite_00838910(size, 405.0 + sx, 31.0 + sy, t + 20, 0.0),
        s::sprite_00837330(size, 456.0 + sx, 32.0 + sy, 0.0),
        s::sprite_00839430(size, 261.0 + sx, 35.0 + sy, 0.0),
        s::sprite_00837d50(size, 51.0 + sx, 54.0 + sy, t, 0.0),
        s::sprite_00838ef0(size, 365.0 + sx, 58.0 + sy, 0.0),
        s::sprite_00837d50(size, 151.0 + sx, 64.0 + sy, t + 10, 0.0),
        s::sprite_00839970(size, 311.0 + sx, 65.0 + sy, 0.0),
        s::sprite_00839eb0(size, 95.0 + sx, 68.0 + sy, t + 10, 0.0),
        s::sprite_0083a490(size, 187.0 + sx, 70.0 + sy, t + 20, 0.0),
        s::sprite_00839eb0(size, 475.0 + sx, 82.0 + sy, t + 15, 0.0),
        s::sprite_0083bd90(size, 396.0 + sx, 88.0 + sy, t + 20, 0.0),
        s::sprite_00838330(size, -5.0 + sx, 103.0 + sy, t, 0.0),
        s::sprite_0083bd90(size, 109.0 + sx, 105.0 + sy, t + 20, 0.0),
        s::sprite_00837d50(size, 430.0 + sx, 106.0 + sy, t, 0.0),
        s::sprite_0083b050(size, 58.0 + sx, 120.0 + sy, t + 20, 0.0),
        s::sprite_0083b6f0(size, 405.0 + sx, 121.0 + sy, t + 25, 360.0),
        s::sprite_00837840(size, 183.0 + sx, 124.0 + sy, 0.0),
        s::sprite_00837330(size, 149.0 + sx, 124.0 + sy, 0.0),
        s::sprite_00838910(size, 474.0 + sx, 133.0 + sy, t + 10, 0.0),
        s::sprite_00838330(size, 554.0 + sx, 140.0 + sy, t + 5, 0.0),
        s::sprite_0083b6f0(size, 72.0 + sx, 142.0 + sy, t + 15, 360.0),
        s::sprite_0083b050(size, 520.0 + sx, 153.0 + sy, t, 0.0),
        s::sprite_00837d50(size, 20.0 + sx, 158.0 + sy, t + 20, 0.0),
        s::sprite_00838910(size, 445.0 + sx, 160.0 + sy, t + 10, 360.0),
        s::sprite_008443f0(size, sx, sy, shake[1], box_top),
        s::sprite_008447d0(size, sx, sy, shake[2], box_bottom),
        s::sprite_00845f10(size, sx, sy, shake[3]),
        s::sprite_00844bb0(size, sx, sy, shake[0], m.center_x, box_top),
        s::sprite_00845750(size, sx, sy, shake[3]),
        s::sprite_00845b30(size, sx, sy, shake[4]),
        s::sprite_00843850(size, sx, sy, shake[1], box_top),
        s::sprite_00844010(size, sx, sy, shake[0], m.center_x, box_top),
        s::sprite_008462f0(size, sx, sy, box_top),
    ]
}

/// Le stage 2 : le fond et deux éléments qui le traversent en sens
/// contraires (un cycle de 420 images), les premiers objets du court, le
/// viseur laser croisé sur le disque (quatre rayons, tournés d'un quart de
/// tour, qui scintillent au hasard), un second plan, les spectateurs, puis
/// les autres objets du court.
fn back_2(m: &Match, c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        t,
        box_top,
        box_bottom,
        shake,
    } = *c;
    let rng = &m.rng;
    let drift = (t % 420) * 2;
    let (dx, dy) = (m.disc.x + sx, m.disc.y + sy);
    vec![
        s::sprite_008496c0(size, sx, sy),
        s::sprite_00849e80(size, (drift - 100) as f32 + sx, sy, 0),
        s::sprite_00849e80(size, (740 - drift) as f32 + sx, sy, 1),
        s::sprite_00849aa0(size, sx, sy),
        s::sprite_0084b360(size, sx, sy, shake[1], box_top),
        s::sprite_0084ce80(size, sx, sy, shake[3]),
        s::sprite_0084bb20(size, sx, sy, shake[0], m.center_x, box_top),
        s::sprite_0084a290(size, rng, dx, dy, 0),
        s::sprite_0084a290(size, rng, dx, dy, 90),
        s::sprite_0084a290(size, rng, dx, dy, 180),
        s::sprite_0084a290(size, rng, dx, dy, 270),
        s::sprite_008492f0(size, sx, sy),
        s::sprite_0083a490(size, 198.0 + sx, -214.0 + sy, t, 0.0),
        s::sprite_0083b6f0(size, 343.0 + sx, -175.0 + sy, t + 10, 360.0),
        s::sprite_00838910(size, 442.0 + sx, -167.0 + sy, t, 360.0),
        s::sprite_00838330(size, 247.0 + sx, -167.0 + sy, t + 15, 360.0),
        s::sprite_0083bd90(size, 405.0 + sx, -142.0 + sy, t + 5, 0.0),
        s::sprite_00837d50(size, 222.0 + sx, -134.0 + sy, t + 15, 0.0),
        s::sprite_00839430(size, 155.0 + sx, -107.0 + sy, 0.0),
        s::sprite_0083ceb0(size, 2.0 + sx, -99.0 + sy, 360.0),
        s::sprite_0083aa70(size, 19.0 + sx, -223.0 + sy, t + 8, 0.0),
        s::sprite_0083b050(size, 335.0 + sx, -94.0 + sy, t + 10, 0.0),
        s::sprite_00839eb0(size, 83.0 + sx, -79.0 + sy, t, 0.0),
        s::sprite_0083a490(size, 37.0 + sx, -64.0 + sy, t + 20, 0.0),
        s::sprite_00838910(size, 421.0 + sx, -57.0 + sy, t + 10, 360.0),
        s::sprite_00837840(size, 150.0 + sx, -66.0 + sy, 0.0),
        s::sprite_0083c970(size, 533.0 + sx, -51.0 + sy, 0.0),
        s::sprite_00838ef0(size, 550.0 + sx, -165.0 + sy, 0.0),
        s::sprite_00838910(size, 280.0 + sx, -38.0 + sy, t, 360.0),
        s::sprite_0083a490(size, 356.0 + sx, -37.0 + sy, t + 15, 0.0),
        s::sprite_0083b6f0(size, 308.0 + sx, -34.0 + sy, t, 0.0),
        s::sprite_00837330(size, 279.0 + sx, -25.0 + sy, 360.0),
        s::sprite_00838910(size, 195.0 + sx, -22.0 + sy, t, 360.0),
        s::sprite_00837330(size, 244.0 + sx, -22.0 + sy, 0.0),
        s::sprite_00837d50(size, 449.0 + sx, -18.0 + sy, t + 5, 0.0),
        s::sprite_00839970(size, 493.0 + sx, -14.0 + sy, 0.0),
        s::sprite_00837330(size, 571.0 + sx, 5.0 + sy, 0.0),
        s::sprite_00837840(size, 536.0 + sx, 6.0 + sy, 0.0),
        s::sprite_00838330(size, 390.0 + sx, 7.0 + sy, t, 360.0),
        s::sprite_00837d50(size, 172.0 + sx, 16.0 + sy, t + 10, 360.0),
        s::sprite_00838330(size, 114.0 + sx, 22.0 + sy, t, 0.0),
        s::sprite_00838910(size, 426.0 + sx, 24.0 + sy, t + 20, 0.0),
        s::sprite_0083b050(size, 20.0 + sx, 28.0 + sy, t + 10, 360.0),
        s::sprite_0083b6f0(size, 83.0 + sx, 31.0 + sy, t, 0.0),
        s::sprite_00837d50(size, 157.0 + sx, 44.0 + sy, t, 0.0),
        s::sprite_00838910(size, -18.0 + sx, 60.0 + sy, t + 5, 360.0),
        s::sprite_0083bd90(size, 583.0 + sx, 68.0 + sy, t, 0.0),
        s::sprite_0083b6f0(size, 547.0 + sx, 70.0 + sy, t, 0.0),
        s::sprite_0083b050(size, 502.0 + sx, 75.0 + sy, t, 0.0),
        s::sprite_00838910(size, 54.0 + sx, 77.0 + sy, t, 0.0),
        s::sprite_0084b740(size, sx, sy, shake[2], box_bottom),
        s::sprite_0084c6c0(size, sx, sy, shake[3]),
        s::sprite_0084caa0(size, sx, sy, shake[4]),
        s::sprite_0084a7c0(size, sx, sy, shake[1], box_top),
        s::sprite_0084af80(size, sx, sy, shake[0], m.center_x, box_top),
        s::sprite_0084d260(size, sx, sy, box_top),
    ]
}

/// Le stage 3 : le fond et ses spectateurs du haut (dessinés si la caméra
/// est descendue), deux panneaux et leurs supports, les spectateurs, puis
/// les objets du court.
fn back_3(m: &Match, c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        t,
        box_top,
        box_bottom,
        shake,
    } = *c;
    let mut out = vec![s::sprite_00850300(size, sx, sy)];
    if 0.0 < sy {
        out.extend([
            s::sprite_0083c970(size, 528.0 + sx, -116.0 + sy, 0.0),
            s::sprite_0083ceb0(size, 424.0 + sx, -116.0 + sy, 360.0),
            s::sprite_0083c970(size, 320.0 + sx, -116.0 + sy, 0.0),
            s::sprite_0083ceb0(size, 216.0 + sx, -116.0 + sy, 360.0),
            s::sprite_0083c970(size, 112.0 + sx, -116.0 + sy, 0.0),
            s::sprite_0083ceb0(size, 8.0 + sx, -158.0 + sy, 360.0),
            s::sprite_0083a490(size, 387.0 + sx, -90.0 + sy, t, 0.0),
            s::sprite_0083bd90(size, 292.0 + sx, -45.0 + sy, t, 0.0),
            s::sprite_0083aa70(size, 214.0 + sx, -50.0 + sy, t, 0.0),
            s::sprite_00839eb0(size, 254.0 + sx, -33.0 + sy, t, 0.0),
            s::sprite_00837d50(size, 322.0 + sx, -10.0 + sy, t, 0.0),
        ]);
    }
    out.extend([
        s::sprite_008546d0(size, 20.0 + sx, 144.0 + sy),
        s::sprite_008546d0(size, 312.0 + sx, 144.0 + sy),
        s::sprite_008542e0(size, 1, 75.0 + sx, 44.0 + sy),
        s::sprite_008542e0(size, 0, 367.0 + sx, 44.0 + sy),
        s::sprite_0083bd90(size, 26.0 + sx, 11.0 + sy, t, 0.0),
        s::sprite_00838910(size, 540.0 + sx, 25.0 + sy, t, 360.0),
        s::sprite_00837d50(size, 426.0 + sx, 63.0 + sy, t, 0.0),
        s::sprite_00838330(size, 485.0 + sx, 66.0 + sy, t, 0.0),
        s::sprite_00837840(size, 534.0 + sx, 68.0 + sy, 0.0),
        s::sprite_00839970(size, 354.0 + sx, 62.0 + sy, 0.0),
        s::sprite_0083b6f0(size, 272.0 + sx, 13.0 + sy, t, 0.0),
        s::sprite_00838910(size, 396.0 + sx, 67.0 + sy, t, 360.0),
        s::sprite_00837330(size, 294.0 + sx, 44.0 + sy, 0.0),
        s::sprite_0083b6f0(size, 181.0 + sx, 62.0 + sy, t, 0.0),
        s::sprite_0083b050(size, 113.0 + sx, 56.0 + sy, t, 0.0),
        s::sprite_00837330(size, 100.0 + sx, 59.0 + sy, 0.0),
        s::sprite_00837840(size, 41.0 + sx, 59.0 + sy, 0.0),
        s::sprite_00838910(size, 121.0 + sx, 106.0 + sy, t, 0.0),
        s::sprite_00838330(size, 62.0 + sx, 106.0 + sy, t, 0.0),
        s::sprite_00837d50(size, 3.0 + sx, 106.0 + sy, t, 0.0),
        s::sprite_0083bd90(size, 542.0 + sx, 106.0 + sy, t, 0.0),
        s::sprite_0083b6f0(size, 497.0 + sx, 106.0 + sy, t, 0.0),
        s::sprite_0083b050(size, 452.0 + sx, 106.0 + sy, t, 0.0),
        s::sprite_00851270(size, sx, sy, shake[1], box_top),
        s::sprite_00851650(size, sx, sy, shake[2], box_bottom),
        s::sprite_008525e0(size, sx, sy, shake[3]),
        s::sprite_00851a30(size, sx, sy, shake[0], m.center_x, box_top),
        s::sprite_008529c0(size, sx, sy, shake[3]),
        s::sprite_00852da0(size, sx, sy, shake[4]),
        s::sprite_008506d0(size, sx, sy, shake[1], box_top),
        s::sprite_00853180(size, sx, sy, box_top),
    ]);
    out
}

/// Le stage 4 : le fond, les spectateurs (ceux du haut si la caméra est
/// descendue), puis les objets du court.
fn back_4(m: &Match, c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        t,
        box_top,
        box_bottom,
        shake,
    } = *c;
    let mut out = vec![s::sprite_00850300(size, sx, sy)];
    if 0.0 < sy {
        out.extend([
            s::sprite_0083ceb0(size, 66.0 + sx, -87.0 + sy, 360.0),
            s::sprite_00838910(size, 316.0 + sx, -64.0 + sy, t + 8, 360.0),
            s::sprite_00838330(size, 267.0 + sx, -56.0 + sy, t + 2, 0.0),
            s::sprite_0083a490(size, 368.0 + sx, -42.0 + sy, t + 6, 0.0),
            s::sprite_00839970(size, 202.0 + sx, -34.0 + sy, 0.0),
            s::sprite_0083b050(size, 157.0 + sx, -49.0 + sy, t + 2, 360.0),
            s::sprite_0083c970(size, -8.0 + sx, -20.0 + sy, 360.0),
            s::sprite_0083c970(size, 442.0 + sx, -18.0 + sy, 0.0),
            s::sprite_00837840(size, 149.0 + sx, -16.0 + sy, 0.0),
        ]);
    }
    out.extend([
        s::sprite_00838ef0(size, 502.0 + sx, 14.0 + sy, 0.0),
        s::sprite_00837d50(size, 164.0 + sx, 19.0 + sy, t + 4, 360.0),
        s::sprite_0083c430(size, 385.0 + sx, 25.0 + sy, 0.0),
        s::sprite_0083aa70(size, 282.0 + sx, 21.0 + sy, t + 10, 0.0),
        s::sprite_0083c430(size, 385.0 + sx, 25.0 + sy, 360.0),
        s::sprite_00839eb0(size, 348.0 + sx, 31.0 + sy, t + 4, 0.0),
        s::sprite_00838910(size, 70.0 + sx, 32.0 + sy, t + 8, 0.0),
        s::sprite_0083b6f0(size, 340.0 + sx, 55.0 + sy, t + 2, 0.0),
        s::sprite_00838910(size, 204.0 + sx, 56.0 + sy, t + 2, 360.0),
        s::sprite_0083bd90(size, 419.0 + sx, 62.0 + sy, t + 2, 0.0),
        s::sprite_0083b6f0(size, 73.0 + sx, 62.0 + sy, t + 2, 360.0),
        s::sprite_00837330(size, 137.0 + sx, 62.0 + sy, 0.0),
        s::sprite_0083bd90(size, 167.0 + sx, 65.0 + sy, t + 2, 360.0),
        s::sprite_00838910(size, 470.0 + sx, 70.0 + sy, t + 10, 360.0),
        s::sprite_0083ceb0(size, 548.0 + sx, 75.0 + sy, 0.0),
        s::sprite_00837330(size, 555.0 + sx, 101.0 + sy, 0.0),
        s::sprite_00837d50(size, 396.0 + sx, 104.0 + sy, t + 6, 360.0),
        s::sprite_00837840(size, 518.0 + sx, 111.0 + sy, 360.0),
        s::sprite_00839430(size, 151.0 + sx, 114.0 + sy, 0.0),
        s::sprite_00838910(size, 85.0 + sx, 122.0 + sy, t + 4, 360.0),
        s::sprite_0083b050(size, 108.0 + sx, 127.0 + sy, t + 2, 0.0),
        s::sprite_00838330(size, 454.0 + sx, 133.0 + sy, t, 0.0),
        s::sprite_00837d50(size, 36.0 + sx, 136.0 + sy, t + 8, 0.0),
        s::sprite_00857000(size, sx, sy, shake[1], box_top),
        s::sprite_008573e0(size, sx, sy, shake[2], box_bottom),
        s::sprite_00858360(size, sx, sy, shake[3]),
        s::sprite_008577c0(size, sx, sy, shake[0], m.center_x, box_top),
        s::sprite_00858740(size, sx, sy, shake[3]),
        s::sprite_00858b20(size, sx, sy, shake[4]),
        s::sprite_00856460(size, sx, sy, shake[1], box_top),
        s::sprite_00858f00(size, sx, sy, box_top),
    ]);
    out
}

/// Le stage 5 : le fond, les spectateurs (ceux du haut si la caméra est
/// descendue), les objets du court, puis les cinq plots, dont l'image suit
/// la sorte (accélérer ou freiner le disque).
fn back_5(m: &Match, c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        t,
        box_top,
        box_bottom,
        shake,
    } = *c;
    let mut out = vec![s::sprite_0083d3f0(size, sx, sy)];
    if 0.0 < sy {
        out.extend([
            s::sprite_0083aa70(size, 326.0 + sx, -172.0 + sy, t, 0.0),
            s::sprite_0083b050(size, 363.0 + sx, -155.0 + sy, t + 1, 360.0),
            s::sprite_0083b6f0(size, 243.0 + sx, -153.0 + sy, t + 2, 360.0),
            s::sprite_0083b6f0(size, 288.0 + sx, -149.0 + sy, t + 3, 0.0),
            s::sprite_00838330(size, 216.0 + sx, -105.0 + sy, t + 4, 0.0),
            s::sprite_0083b050(size, 310.0 + sx, -96.0 + sy, t + 5, 0.0),
            s::sprite_00837330(size, 287.0 + sx, -88.0 + sy, 0.0),
            s::sprite_00837840(size, 389.0 + sx, -81.0 + sy, 0.0),
            s::sprite_00838330(size, 405.0 + sx, -56.0 + sy, t + 8, 360.0),
            s::sprite_0083ceb0(size, 139.0 + sx, 37.0 + sy, 360.0),
            s::sprite_0083bd90(size, 217.0 + sx, -40.0 + sy, t, 0.0),
            s::sprite_00838910(size, 318.0 + sx, -17.0 + sy, t + 1, 360.0),
            s::sprite_0083bd90(size, 387.0 + sx, -11.0 + sy, t + 2, 0.0),
        ]);
    }
    let rng = &m.rng;
    let pad = |i: usize| m.obstacles.get(i).map_or(0, |o| o.variant);
    out.extend([
        s::sprite_00837d50(size, 282.0 + sx, 5.0 + sy, t + 3, 0.0),
        s::sprite_0083c970(size, 427.0 + sx, 49.0 + sy, 0.0),
        s::sprite_00838ef0(size, 342.0 + sx, 52.0 + sy, 0.0),
        s::sprite_0083b050(size, 421.0 + sx, 86.0 + sy, t + 6, 360.0),
        s::sprite_00837840(size, 414.0 + sx, 83.0 + sy, 0.0),
        s::sprite_00837330(size, 382.0 + sx, 89.0 + sy, 0.0),
        s::sprite_0083b6f0(size, 516.0 + sx, 126.0 + sy, t + 9, 360.0),
        s::sprite_0083b6f0(size, 482.0 + sx, 128.0 + sy, t, 0.0),
        s::sprite_0083b050(size, 414.0 + sx, 130.0 + sy, t + 1, 360.0),
        s::sprite_0083b050(size, 189.0 + sx, 9.0 + sy, t + 2, 360.0),
        s::sprite_0083b6f0(size, 237.0 + sx, 12.0 + sy, t + 3, 0.0),
        s::sprite_00838330(size, 223.0 + sx, 59.0 + sy, t + 4, 0.0),
        s::sprite_00838910(size, 123.0 + sx, 71.0 + sy, t + 5, 360.0),
        s::sprite_00838910(size, 160.0 + sx, 73.0 + sy, t + 6, 0.0),
        s::sprite_0083aa70(size, 156.0 + sx, 83.0 + sy, t + 7, 0.0),
        s::sprite_00838330(size, 105.0 + sx, 100.0 + sy, t + 8, 0.0),
        s::sprite_0083bd90(size, 192.0 + sx, 114.0 + sy, t + 9, 0.0),
        s::sprite_00838330(size, 124.0 + sx, 114.0 + sy, t, 0.0),
        s::sprite_0083bd90(size, 565.0 + sx, 133.0 + sy, t + 1, 0.0),
        s::sprite_00838330(size, 13.0 + sx, 134.0 + sy, t + 2, 360.0),
        s::sprite_0083bd90(size, 452.0 + sx, 137.0 + sy, t + 3, 360.0),
        s::sprite_00839970(size, 79.0 + sx, 143.0 + sy, 0.0),
        s::sprite_00838910(size, 131.0 + sx, 151.0 + sy, t + 5, 360.0),
        s::sprite_0085c5a0(size, sx, sy, shake[1], box_top),
        s::sprite_0085c980(size, sx, sy, shake[2], box_bottom),
        s::sprite_0085d900(size, sx, sy, shake[3]),
        s::sprite_0085cd60(size, sx, sy, shake[0], m.center_x, box_top),
        s::sprite_0085dce0(size, sx, sy, shake[3]),
        s::sprite_0085e0c0(size, sx, sy, shake[4]),
        s::sprite_0085ba00(size, sx, sy, shake[1], box_top),
        s::sprite_0085e4a0(size, sx, sy, box_top),
        s::sprite_0085f9a0(size, rng, pad(0), 258.0 + sx, 218.0 + sy),
        s::sprite_0085f9a0(size, rng, pad(1), 380.0 + sx, 218.0 + sy),
        s::sprite_0085fdc0(size, rng, pad(2), 320.0 + sx, 298.0 + sy),
        s::sprite_0085f9a0(size, rng, pad(3), 258.0 + sx, 378.0 + sy),
        s::sprite_0085f9a0(size, rng, pad(4), 380.0 + sx, 378.0 + sy),
        s::sprite_0085c1c0(size, sx, sy, shake[0], m.center_x, box_top),
    ]);
    out
}

/// Le premier plan du stage 0 : les objets du bord du court et deux
/// palmiers, tournés d'un quart de tour, en parallaxe.
fn front_0(c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        box_bottom,
        shake,
        ..
    } = *c;
    vec![
        s::sprite_0083ef00(size, sx, sy, shake[3]),
        s::sprite_0083f2e0(size, sx, sy, shake[4]),
        s::sprite_0083dba0(size, sx, sy, shake[2], box_bottom, 1.0),
        s::sprite_008418f0(size, sx * 1.4 + 1100.0, sy * 1.4 + 200.0, -90.0),
        s::sprite_008418f0(size, sx * 1.6 + -520.0, sy * 1.6 + 100.0, 90.0),
    ]
}

/// Le premier plan du stage 1 : les objets du bord du court.
fn front_1(c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        box_bottom,
        shake,
        ..
    } = *c;
    vec![
        s::sprite_00844f90(size, sx, sy, shake[3]),
        s::sprite_00845370(size, sx, sy, shake[4]),
        s::sprite_00843c30(size, sx, sy, shake[2], box_bottom, 1.0),
        s::sprite_00847910(size, 100.0 + sx, 350.0 + sy, 0.0),
    ]
}

/// Le premier plan du stage 2 : les objets du bord du court.
fn front_2(c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        box_bottom,
        shake,
        ..
    } = *c;
    vec![
        s::sprite_0084aba0(size, sx, sy, shake[2], box_bottom, 1.0),
        s::sprite_0084bf00(size, sx, sy, shake[3]),
        s::sprite_0084c2e0(size, sx, sy, shake[4]),
    ]
}

/// Le premier plan du stage 3 : les objets du bord du court et les deux
/// panneaux du bas.
fn front_3(c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        box_bottom,
        shake,
        ..
    } = *c;
    vec![
        s::sprite_00851e20(size, sx, sy, shake[3]),
        s::sprite_00852200(size, sx, sy, shake[4]),
        s::sprite_00850ab0(size, sx, sy, shake[2], box_bottom, 1.0),
        s::sprite_008542e0(size, 1, 82.0 + sx, 629.0 + sy),
        s::sprite_008542e0(size, 0, 359.0 + sx, 629.0 + sy),
    ]
}

/// Le premier plan du stage 4 : les objets du bord du court.
fn front_4(c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        box_bottom,
        shake,
        ..
    } = *c;
    vec![
        s::sprite_00857ba0(size, sx, sy, shake[3]),
        s::sprite_00857f80(size, sx, sy, shake[4]),
        s::sprite_00856840(size, sx, sy, shake[2], box_bottom, 1.0),
    ]
}

/// Le premier plan du stage 5 : les objets du bord du court et deux
/// éléments symétriques en bas.
fn front_5(c: &Scene, size: Size) -> Vec<Option<GameSprite>> {
    let Scene {
        sx,
        sy,
        box_bottom,
        shake,
        ..
    } = *c;
    vec![
        s::sprite_0085d140(size, sx, sy, shake[3]),
        s::sprite_0085d520(size, sx, sy, shake[4]),
        s::sprite_0085bde0(size, sx, sy, shake[2], box_bottom, 1.0),
        s::sprite_0085f5b0(size, 0, 130.0 + sx, 380.0 + sy),
        s::sprite_0085f5b0(size, 1, 510.0 + sx, 380.0 + sy),
    ]
}

/// Un chiffre du tableau : position, puis le chiffre.
type Digit = fn(Size, f32, f32, i32) -> Option<GameSprite>;
/// Une marque de manche gagnée : le générateur du dessin, la position, le
/// compteur du stage, l'angle.
type Mark = fn(Size, &Rng, f32, f32, i32, f32) -> Option<GameSprite>;

/// Le tableau de score d'un stage : les points de chaque joueur en deux
/// chiffres, une marque animée par manche gagnée (deux au plus), le chrono
/// en trois chiffres. Le fond le dessine à sa fin, dans cet ordre ; au
/// stage 2, les marques passent au premier plan, après le reste.
struct Board {
    points: Digit,
    /// Unités puis dizaines du joueur 0, puis du joueur 1.
    point_at: [[f32; 2]; 4],
    mark: Mark,
    /// Première puis seconde manche du joueur 0, puis du joueur 1.
    mark_at: [[f32; 2]; 4],
    /// L'angle des marques de chaque joueur (360 : retournées).
    mark_angle: [f32; 2],
    marks_in_front: bool,
    clock: Digit,
    /// Centaines, dizaines, unités (en colonne au stage 3).
    clock_at: [[f32; 2]; 3],
}

const BOARDS: [Board; STAGE_SHEETS.len()] = [
    Board {
        points: |size, x, y, n| s::sprite_00840640(size, x, y, n),
        point_at: [[275.0, 67.0], [251.0, 67.0], [364.0, 67.0], [340.0, 67.0]],
        mark: |size, _, x, y, t, angle| s::sprite_00841220(size, x, y, t, angle),
        mark_at: [[207.0, 102.0], [161.0, 98.0], [433.0, 102.0], [479.0, 98.0]],
        mark_angle: [0.0, 360.0],
        marks_in_front: false,
        clock: |size, x, y, n| s::sprite_00840c30(size, x, y, n),
        clock_at: [[302.0, 83.0], [314.0, 83.0], [326.0, 83.0]],
    },
    Board {
        points: |size, x, y, n| s::sprite_008466d0(size, x, y, n),
        point_at: [[303.0, 73.0], [281.0, 73.0], [359.0, 73.0], [337.0, 73.0]],
        mark: |size, _, x, y, t, angle| s::sprite_008472b0(size, x, y, t, angle),
        mark_at: [[205.0, 94.0], [152.0, 101.0], [435.0, 94.0], [488.0, 101.0]],
        mark_angle: [0.0, 360.0],
        marks_in_front: false,
        clock: |size, x, y, n| s::sprite_00846cc0(size, x, y, n),
        clock_at: [[306.0, 103.0], [319.0, 103.0], [332.0, 103.0]],
    },
    Board {
        points: |size, x, y, n| s::sprite_0084d640(size, x, y, n),
        point_at: [[281.0, 39.0], [255.0, 39.0], [385.0, 39.0], [359.0, 39.0]],
        mark: |size, rng, x, y, _, angle| s::sprite_0084e220(size, rng, x, y, angle),
        mark_at: [[192.0, 27.0], [136.0, 46.0], [448.0, 27.0], [504.0, 46.0]],
        mark_angle: [0.0, 0.0],
        marks_in_front: true,
        clock: |size, x, y, n| s::sprite_0084dc30(size, x, y, n),
        clock_at: [[302.0, 49.0], [319.0, 49.0], [336.0, 49.0]],
    },
    Board {
        points: |size, x, y, n| s::sprite_00853560(size, x, y, n),
        point_at: [[280.0, 64.0], [256.0, 64.0], [359.0, 64.0], [335.0, 64.0]],
        mark: |size, rng, x, y, _, angle| s::sprite_00853d40(size, rng, x, y, angle),
        mark_at: [[179.0, 53.0], [171.0, 17.0], [462.0, 53.0], [470.0, 17.0]],
        mark_angle: [0.0, 360.0],
        marks_in_front: false,
        clock: |size, x, y, n| s::sprite_00853950(size, x, y, n),
        clock_at: [[305.0, 96.0], [305.0, 105.0], [305.0, 114.0]],
    },
    Board {
        points: |size, x, y, n| s::sprite_008592e0(size, x, y, n),
        point_at: [[250.0, 70.0], [231.0, 70.0], [407.0, 70.0], [388.0, 70.0]],
        mark: |size, rng, x, y, _, angle| s::sprite_00859ac0(size, rng, x, y, angle),
        mark_at: [[165.0, 53.0], [122.0, 53.0], [429.0, 53.0], [472.0, 53.0]],
        mark_angle: [0.0, 360.0],
        marks_in_front: false,
        clock: |size, x, y, n| s::sprite_008596d0(size, x, y, n),
        clock_at: [[304.0, 81.0], [320.0, 81.0], [336.0, 81.0]],
    },
    Board {
        points: |size, x, y, n| s::sprite_0085e880(size, x, y, n),
        point_at: [[302.0, 87.0], [280.0, 87.0], [361.0, 87.0], [339.0, 87.0]],
        mark: |size, rng, x, y, _, angle| s::sprite_0085f060(size, rng, x, y, angle),
        mark_at: [[216.0, 76.0], [195.0, 35.0], [424.0, 76.0], [445.0, 35.0]],
        mark_angle: [0.0, 360.0],
        marks_in_front: false,
        clock: |size, x, y, n| s::sprite_0085ec70(size, x, y, n),
        clock_at: [[298.0, 75.0], [321.0, 75.0], [344.0, 75.0]],
    },
];

impl Board {
    /// La part du tableau que dessine le fond.
    fn draw_back(&self, m: &Match, c: &Scene, size: Size) -> Vec<GameSprite> {
        let mut out = Vec::new();
        for (j, &points) in m.score.iter().enumerate() {
            for (k, digit) in [points % 10, points / 10].into_iter().enumerate() {
                let [x, y] = self.point_at[j * 2 + k];
                out.extend((self.points)(size, x + c.sx, y + c.sy, digit));
            }
        }
        if !self.marks_in_front {
            out.extend(self.marks(m, c, size));
        }
        let hundreds = m.clock / 100;
        let digits = [hundreds, (m.clock - hundreds * 100) / 10, m.clock % 10];
        for ([x, y], digit) in self.clock_at.into_iter().zip(digits) {
            out.extend((self.clock)(size, x + c.sx, y + c.sy, digit));
        }
        out
    }

    /// La part du tableau que dessine le premier plan.
    fn draw_front(&self, m: &Match, c: &Scene, size: Size) -> Vec<GameSprite> {
        if self.marks_in_front {
            self.marks(m, c, size)
        } else {
            Vec::new()
        }
    }

    fn marks(&self, m: &Match, c: &Scene, size: Size) -> Vec<GameSprite> {
        let mut out = Vec::new();
        for (j, &games) in m.games.iter().enumerate() {
            for k in 0..games.clamp(0, 2) as usize {
                let [x, y] = self.mark_at[j * 2 + k];
                let angle = self.mark_angle[j];
                out.extend((self.mark)(size, &m.rng, x + c.sx, y + c.sy, c.t, angle));
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::obstacles::Obstacle;
    use crate::engine::{jet, stage};

    fn on_stage(n: usize) -> Match {
        let mut m = Match::new(jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, n);
        m
    }

    #[test]
    fn la_zone_couvre_sa_boite() {
        let mut m = on_stage(0);
        let zone_box = [100, 200, 250, 300];
        m.obstacles = vec![Obstacle {
            hitbox: zone_box,
            ..Obstacle::launched(Kind::Zone, 0, [175.0, 250.0, 0.0], [0.0; 3])
        }];
        let sprites = zone(&m, 0, |_| [1024.0, 1024.0]);
        assert_eq!(sprites.len(), 3);
        assert_eq!(sprites[0].corners[0], [100.0, 200.0]);
        assert_eq!(sprites[0].corners[3], [250.0, 300.0]);
        assert_eq!(sprites[1].corners[0], [100.0, 180.0], "la lueur dépasse d'un cinquième");
    }

    #[test]
    fn une_marque_par_manche_gagnee() {
        let size = &|_| [2048.0, 1024.0];
        for n in 0..STAGE_SHEETS.len() {
            let mut m = on_stage(n);
            let count = |m: &Match| back(m, size).len() + front(m, size).len();
            let base = count(&m);
            m.games = [2, 1];
            assert_eq!(count(&m), base + 3);
        }
    }

    #[test]
    fn chaque_stage_a_un_fond_et_un_premier_plan() {
        let size = &|_| [2048.0, 1024.0];
        for n in 0..STAGE_SHEETS.len() {
            let m = on_stage(n);
            assert!(!back(&m, size).is_empty() && !front(&m, size).is_empty());
        }
    }

    #[test]
    fn l_image_d_un_plot_suit_sa_sorte() {
        let size = &|_| [2048.0, 1024.0];
        let mut m = on_stage(5);
        // Les mêmes tirages des deux côtés : les plots tremblent au hasard.
        let mut drawn = |variant| {
            m.obstacles[2].variant = variant;
            m.rng = crate::rng::Rng::new(7);
            back(&m, size)
        };
        let (before, after) = (drawn(0), drawn(1));
        assert_eq!(before.len(), after.len());
        let changed = before.iter().zip(&after).filter(|(a, b)| a.uv != b.uv);
        assert_eq!(changed.count(), 1);
    }
}
