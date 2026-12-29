//! Les images du jeu chargées en textures, mises en cache par nom de fichier
//! `.ghp`. Fait le pont entre [`crate::data`] (lecture + décodage BMP) et
//! [`crate::render`] (texture GPU).

use std::collections::HashMap;
use std::io;

use miniquad::TextureId;

use crate::data::Assets;
use crate::render::{Blend, Renderer, corners};

/// Une image prête à dessiner : sa texture et sa taille en pixels.
#[derive(Clone, Copy)]
pub struct Sprite {
    pub tex: TextureId,
    pub w: f32,
    pub h: f32,
}

impl Sprite {
    /// Dessine un sous-rectangle `src` (pixels : x0, y0, x1, y1) de l'image
    /// dans le rectangle écran `dst` (pixels : x, y, largeur, hauteur), teinté
    /// par `color`. Les coordonnées de texture sont `src` rapporté à la taille
    /// de l'image, comme le fait l'original (UV = pixel / taille de texture).
    pub fn blit(
        &self,
        r: &mut Renderer,
        src: [f32; 4],
        dst: [f32; 4],
        color: [f32; 4],
        blend: Blend,
    ) {
        let [sx0, sy0, sx1, sy1] = src;
        let uv = [
            (sx0 / self.w, sy0 / self.h),
            (sx1 / self.w, sy0 / self.h),
            (sx0 / self.w, sy1 / self.h),
            (sx1 / self.w, sy1 / self.h),
        ];
        r.quad(
            Some(self.tex),
            corners(dst[0], dst[1], dst[2], dst[3]),
            uv,
            color,
            blend,
        );
    }

    /// Comme [`Sprite::blit`], mais avec quatre coins écran **libres** (haut
    /// gauche, haut droite, bas gauche, bas droite) — pour un quad tourné,
    /// p.ex. le curseur de sélection qui pivote.
    pub fn blit_quad(
        &self,
        r: &mut Renderer,
        corners: [(f32, f32); 4],
        src: [f32; 4],
        color: [f32; 4],
        blend: Blend,
    ) {
        let [sx0, sy0, sx1, sy1] = src;
        let uv = [
            (sx0 / self.w, sy0 / self.h),
            (sx1 / self.w, sy0 / self.h),
            (sx0 / self.w, sy1 / self.h),
            (sx1 / self.w, sy1 / self.h),
        ];
        r.quad(Some(self.tex), corners, uv, color, blend);
    }
}

/// Cache des images chargées.
#[derive(Default)]
pub struct Gfx {
    cache: HashMap<String, Sprite>,
}

impl Gfx {
    pub fn new() -> Gfx {
        Gfx::default()
    }

    /// Charge (ou retrouve) une image `.ghp` en texture.
    pub fn sprite(
        &mut self,
        renderer: &mut Renderer,
        assets: &mut Assets,
        name: &str,
    ) -> io::Result<Sprite> {
        if let Some(&s) = self.cache.get(name) {
            return Ok(s);
        }
        let img = assets.image(name)?;
        let tex = renderer.texture(img.width, img.height, &img.rgba);
        let sprite = Sprite {
            tex,
            w: img.width as f32,
            h: img.height as f32,
        };
        self.cache.insert(name.to_string(), sprite);
        Ok(sprite)
    }

    /// Le fichier d'une texture chargée ici.
    pub fn name(&self, texture: TextureId) -> Option<&str> {
        self.cache.iter().find(|(_, s)| s.tex == texture).map(|(name, _)| name.as_str())
    }
}
