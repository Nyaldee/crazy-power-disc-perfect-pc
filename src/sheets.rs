//! Les feuilles qu'emploient les sprites transcrits ([`crate::game_sprites`]),
//! chargées pour une image, et le dessin de ces sprites.

use std::collections::HashMap;

use crate::data::Assets;
use crate::game_sprites::{self, GameSprite};
use crate::gfx::{Gfx, Sprite};
use crate::render::Renderer;

/// Des feuilles chargées, par emplacement.
pub struct Sheets(HashMap<u8, Sprite>);

impl Sheets {
    /// Charge les feuilles des emplacements `slots` ; `None` si l'une manque.
    pub fn load(
        r: &mut Renderer,
        gfx: &mut Gfx,
        assets: &mut Assets,
        slots: &[u8],
    ) -> Option<Sheets> {
        Sheets::load_with(r, gfx, assets, slots, &[])
    }

    /// Comme [`Sheets::load`], avec en plus des emplacements dont le fichier
    /// dépend de la partie (`(emplacement, fichier)` : la feuille du stage).
    pub fn load_with(
        r: &mut Renderer,
        gfx: &mut Gfx,
        assets: &mut Assets,
        slots: &[u8],
        files: &[(u8, &str)],
    ) -> Option<Sheets> {
        let fixed = slots
            .iter()
            .map(|&slot| Some((slot, game_sprites::sheet(slot)?)));
        let mut map = HashMap::new();
        for entry in fixed.chain(files.iter().copied().map(Some)) {
            let (slot, file) = entry?;
            map.insert(slot, gfx.sprite(r, assets, file).ok()?);
        }
        Some(Sheets(map))
    }

    /// La taille d'une feuille chargée.
    pub fn size(&self, slot: u8) -> [f32; 2] {
        self.0.get(&slot).map_or([1.0; 2], |s| [s.w, s.h])
    }

    /// Pose des sprites, dans l'ordre.
    pub fn draw(&self, r: &mut Renderer, sprites: &[GameSprite]) {
        for sp in sprites {
            if let Some(sheet) = self.0.get(&sp.slot) {
                r.quad(
                    Some(sheet.tex),
                    sp.corners.map(|[x, y]| (x, y)),
                    sp.uv.map(|[u, v]| (u, v)),
                    sp.color,
                    sp.blend,
                );
            }
        }
    }
}
