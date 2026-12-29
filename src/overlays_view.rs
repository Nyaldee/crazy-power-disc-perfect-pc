//! Le dessin de la file d'affichage ([`crate::engine::overlays`]) et des
//! bannières des coups spéciaux, à trois moments de l'image :
//!
//! - les impacts au sol (`FUN_0086ae20`, catégories `0x78`, `0x77`, `0x7a`),
//!   juste après les ombres, décalés de la secousse ;
//! - la file (`FUN_0086b650`), après le panneau des jauges, sans secousse :
//!   vingt et une passes dans un ordre fixe, dont certaines ne prennent
//!   qu'une place de leur réserve (la troisième place de `0x73` n'est jamais
//!   dessinée) ;
//! - au début des effets de premier plan (`FUN_0045a230`), les éclairs de
//!   bannière puis la bannière de chaque joueur, l'image de son personnage
//!   (`FUN_00414750`, selon sa sorte), sans secousse.
//!
//! Chaque élément est un sprite transcrit ([`crate::game_sprites`]) qui
//! reçoit sa position, sa hauteur (souvent une variante), son compteur et son
//! angle, selon ce que sa fonction lit.

use crate::body;
use crate::data::Assets;
use crate::engine::Match;
use crate::engine::overlays::Overlay;
use crate::game_sprites::{self as s, GameSprite};
use crate::gfx::Gfx;
use crate::render::Renderer;
use crate::sheets::Sheets;

/// Les feuilles de la file et des bannières : `SYSTEM_00.ghp` et les
/// effets ; celles des bannières (`0x0f` pour le joueur 0, `0x23` pour le
/// joueur 1) sont celles de la sorte de chacun.
const SLOTS: [u8; 4] = [0x3c, 0x5a, 0x5b, 0x5c];

/// L'emplacement de la feuille de bannière de chaque joueur.
const BANNER_SHEET: [u8; 2] = [0x0f, 0x23];

/// Dessine les impacts au sol.
pub fn draw_ground(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match) {
    draw(r, gfx, assets, m, |size| ground(m, size));
}

/// Dessine la file d'affichage.
pub fn draw_queue(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match) {
    draw(r, gfx, assets, m, |size| queue(m, size));
}

/// Dessine les éclairs de bannière et les bannières.
pub fn draw_banners(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match) {
    draw(r, gfx, assets, m, |size| banners(m, size));
}

fn draw(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    sprites: impl FnOnce(&dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite>,
) {
    let banners: Vec<_> = (0..2)
        .filter_map(|j| {
            let slot = BANNER_SHEET[j];
            Some((slot, (body::of(m.players[j].kind)?.sheet)(slot)?))
        })
        .collect();
    if let Some(sh) = Sheets::load_with(r, gfx, assets, &SLOTS, &banners) {
        let list = sprites(&|slot| sh.size(slot));
        sh.draw(r, &list);
    }
}

/// Pose, pour chaque élément vivant de `slots`, le sprite que rend `sprite`.
fn each(
    out: &mut Vec<GameSprite>,
    slots: &[Option<Overlay>],
    sprite: impl Fn(&Overlay) -> Option<GameSprite>,
) {
    out.extend(slots.iter().flatten().filter_map(sprite));
}

/// Les impacts au sol, décalés de la secousse.
pub fn ground(m: &Match, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    let [sx, sy] = [m.camera[0], m.camera[2]];
    let q = &m.queue;
    let mut out = Vec::new();
    each(&mut out, q.slots(0x78), |o| {
        s::sprite_008765b0(size, o.x + sx, o.y + sy, o.timer, o.angle)
    });
    each(&mut out, q.slots(0x77), |o| {
        s::sprite_00876020(size, o.x + sx, o.y + sy, o.timer, o.angle)
    });
    each(&mut out, q.slots(0x7a), |o| {
        s::sprite_00876b50(size, o.x + sx, o.y + sy, o.z, o.timer, o.angle)
    });
    out
}

/// La file, passe après passe.
pub fn queue(m: &Match, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    let q = &m.queue;
    let one = |kind: i32, i: usize| &q.slots(kind)[i..=i];
    let mut out = Vec::new();
    each(&mut out, q.slots(0x74), |o| {
        s::sprite_00874c50(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x75), |o| {
        s::sprite_00875160(size, o.x, o.y, o.z, o.angle)
    });
    each(&mut out, one(0x73, 1), |o| {
        s::sprite_008746e0(size, o.x, o.y, o.z, o.angle)
    });
    each(&mut out, one(0x70, 1), |o| {
        s::sprite_008737b0(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x72), |o| {
        s::sprite_008741d0(size, o.x, o.y, o.angle)
    });
    each(&mut out, one(0x6f, 1), |o| {
        s::sprite_008732a0(size, o.x, o.y, o.angle)
    });
    each(&mut out, one(0x6f, 0), |o| {
        s::sprite_008732a0(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x71), |o| {
        s::sprite_00873cc0(size, o.x, o.y, o.angle)
    });
    each(&mut out, one(0x70, 0), |o| {
        s::sprite_008737b0(size, o.x, o.y, o.angle)
    });
    each(&mut out, one(0x73, 0), |o| {
        s::sprite_008746e0(size, o.x, o.y, o.z, o.angle)
    });
    each(&mut out, q.slots(0x6c), |o| {
        s::sprite_008722b0(size, o.x, o.y, o.timer, o.angle)
    });
    each(&mut out, q.slots(0x65), |o| {
        s::sprite_0086fd70(size, o.x, o.y, o.z, o.angle)
    });
    each(&mut out, q.slots(0x66), |o| {
        s::sprite_00870340(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x67), |o| {
        s::sprite_00870850(size, o.x, o.y, o.z, o.angle)
    });
    each(&mut out, q.slots(0x68), |o| {
        s::sprite_00870db0(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x69), |o| {
        s::sprite_008712c0(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x6a), |o| {
        s::sprite_008717d0(size, o.x, o.y, o.timer, o.angle)
    });
    each(&mut out, q.slots(0x6b), |o| {
        s::sprite_00871d80(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x6d), |o| {
        s::sprite_00872840(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x6e), |o| {
        s::sprite_00872d70(size, o.x, o.y, o.angle)
    });
    each(&mut out, q.slots(0x76), |o| {
        s::sprite_00875a90(size, o.x, o.y, o.timer, o.angle)
    });
    out
}

/// Les éclairs de bannière, puis la bannière de chaque joueur.
pub fn banners(m: &Match, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    let mut out = Vec::new();
    each(&mut out, &m.banner_flashes, |f| {
        let [r, g, b] = f.params;
        s::sprite_004956b0(size, f.timer, f.angle, r, g, b)
    });
    for (j, banner) in m.banners.iter().enumerate() {
        let Some(o) = banner else { continue };
        out.extend(banner_of(m.players[j].kind, j, size, o));
    }
    out
}

/// La bannière du joueur `j` d'une sorte (1 à 9).
fn banner_of(
    kind: i32,
    j: usize,
    size: &dyn Fn(u8) -> [f32; 2],
    o: &Overlay,
) -> Option<GameSprite> {
    let sprite = match (kind, j) {
        (1, 0) => s::sprite_00524560,
        (1, _) => s::sprite_0052efe0,
        (2, 0) => s::sprite_004a76c0,
        (2, _) => s::sprite_004b28b0,
        (3, 0) => s::sprite_00585fa0,
        (3, _) => s::sprite_0058f8b0,
        (4, 0) => s::sprite_005e5b10,
        (4, _) => s::sprite_005ef790,
        (5, 0) => s::sprite_006468f0,
        (5, _) => s::sprite_0064d7a0,
        (6, 0) => s::sprite_0069d9a0,
        (6, _) => s::sprite_006a77d0,
        (7, 0) => s::sprite_0070bce0,
        (7, _) => s::sprite_00715d40,
        (8, 0) => s::sprite_0076cae0,
        (8, _) => s::sprite_00777070,
        (9, 0) => s::sprite_007cd0c0,
        (9, _) => s::sprite_007d6ed0,
        _ => return None,
    };
    sprite(size, o.x, o.y, o.z, o.timer, o.angle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{jet, overlays, stage};

    fn arena() -> Match {
        let mut m = Match::new(jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        m
    }

    #[test]
    fn la_troisieme_place_de_0x73_n_est_pas_dessinee() {
        let mut m = arena();
        let size = |_| [1024.0, 1024.0];
        for _ in 0..3 {
            m.overlay(0x73, 100.0, 100.0, 0.0, 0.0, [0.0; 3]);
        }
        assert_eq!(queue(&m, &size).len(), 2);
    }

    #[test]
    fn la_banniere_de_jet_et_son_eclair() {
        let mut m = arena();
        let size = |_| [1024.0, 1024.0];
        overlays::banner(&mut m, 1);
        overlays::age_banners(&mut m);
        overlays::age_banners(&mut m);
        let sprites = banners(&m, &size);
        assert_eq!(sprites.len(), 2, "l'éclair puis la bannière");
        assert_eq!(sprites[1].slot, 0x23, "la bannière du joueur 1");
    }
}
