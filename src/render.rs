//! Le rendu : des quadrilatères texturés, regroupés tant que la texture et le
//! mélange ne changent pas (même principe que le portage Dokuro-chan). Comme
//! l'original (Direct3D 9, sommets `XYZRHW|DIFFUSE|TEX1`), l'image est dessinée
//! au pixel près sur un écran de **640 × 480** (y vers le bas), puis agrandie
//! en 4:3 dans la fenêtre (bandes noires autour).
//!
//! Les textures sont en **alpha direct** (les BMP du jeu ont un alpha binaire :
//! le vert du color-key passé à 0, cf. [`crate::bmp`]). Deux mélanges, comme
//! les états de rendu de l'original : normal (alpha) et additif (effets).

use std::collections::HashMap;

use miniquad::*;

/// L'écran logique de l'original.
pub const SCREEN: (f32, f32) = (640.0, 480.0);

/// Les mélanges employés par le jeu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blend {
    /// Alpha normal : `src.a·src + (1−src.a)·dst`.
    Normal,
    /// Additif : `src.a·src + dst` (lueurs, effets).
    Add,
    /// Assombrissant : `dst·(1 − src)` (`SRCBLEND = ZERO`, `DESTBLEND =
    /// INVSRCCOLOR`), pour les ombres.
    Darken,
    /// Lueur : `src·src + dst` (`SRCBLEND = SRCCOLOR`, `DESTBLEND = ONE`),
    /// pour le disque dans l'état `0x5a`.
    Glow,
    /// Inverse : `(1−src.a)·src + (1−src)·dst` (`SRCBLEND = INVSRCALPHA`,
    /// `DESTBLEND = INVSRCCOLOR`), pour l'effet `0x25`.
    Inverse,
    /// Voile : `src·src + src.a·dst` (`SRCBLEND = SRCCOLOR`, `DESTBLEND =
    /// SRCALPHA`), pour l'effet `0x3f`.
    Veil,
    /// Brume : `src + src.a·dst` (`SRCBLEND = ONE`, `DESTBLEND = SRCALPHA`),
    /// pour l'effet `0x44`.
    Haze,
    /// Remplacement : `src.a·src`, l'écran dessous effacé (`SRCBLEND =
    /// SRCALPHA`, `DESTBLEND = ZERO`), pour les cartes de stage voisines de
    /// la sélection VERSUS.
    Replace,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    pos: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
}

/// Sommets par lot (au plus).
const BATCH: usize = 4096;

/// Les quatre coins (haut gauche, haut droite, bas gauche, bas droite) d'un
/// rectangle à (x, y) de taille (w, h), en pixels de l'écran (y vers le bas).
pub fn corners(x: f32, y: f32, w: f32, h: f32) -> [(f32, f32); 4] {
    [(x, y), (x + w, y), (x, y + h), (x + w, y + h)]
}

/// Un quadrilatère demandé au rendu.
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub texture: Option<TextureId>,
    pub corners: [(f32, f32); 4],
    pub uv: [(f32, f32); 4],
    pub color: [f32; 4],
    pub blend: Blend,
}

/// Le rendu : à l'écran, ou relevé quad par quad sans rien afficher (le banc
/// de `tests/original.rs`).
pub enum Renderer {
    Screen(Box<Screen>),
    Record { textures: u32, quads: Vec<Quad> },
}

/// Le rendu à l'écran.
pub struct Screen {
    ctx: Box<dyn RenderingBackend>,
    shader: ShaderId,
    pipelines: HashMap<Blend, Pipeline>,
    bindings: Bindings,
    white: TextureId,
    vertices: Vec<Vertex>,
    texture: Option<TextureId>,
    blend: Blend,
    mvp: [f32; 16],
    /// L'écran logique : sa texture, sa passe, sa taille.
    screen: TextureId,
    pass: RenderPass,
    size: (f32, f32),
    viewport: (i32, i32, i32, i32),
}

impl Renderer {
    /// Le rendu à l'écran ; la fenêtre doit exister.
    pub fn screen() -> Renderer {
        Renderer::Screen(Box::new(Screen::new()))
    }

    /// Un relevé, vide.
    pub fn record() -> Renderer {
        Renderer::Record { textures: 0, quads: Vec::new() }
    }

    /// Une image : `draw` la pose, puis elle va dans la fenêtre, à `viewport`
    /// (x, y, largeur, hauteur).
    pub fn frame(&mut self, viewport: (i32, i32, i32, i32), draw: impl FnOnce(&mut Renderer)) {
        if let Renderer::Screen(s) = self {
            s.begin(viewport);
        }
        draw(self);
        if let Renderer::Screen(s) = self {
            s.finish();
            s.commit();
        }
    }

    /// Une texture RGBA (alpha direct) ; un relevé n'en garde que le numéro.
    pub fn texture(&mut self, width: u32, height: u32, rgba: &[u8]) -> TextureId {
        match self {
            Renderer::Screen(s) => s.texture(width, height, rgba),
            Renderer::Record { textures, .. } => {
                *textures += 1;
                TextureId::from_raw_id(RawId::OpenGl(*textures))
            }
        }
    }

    /// Un quadrilatère : coins (haut gauche, haut droite, bas gauche, bas
    /// droite) en pixels, leurs coordonnées de texture (0..1), la couleur
    /// (RGBA, multiplie la texture). Sans texture : couleur unie.
    pub fn quad(
        &mut self,
        texture: Option<TextureId>,
        corners: [(f32, f32); 4],
        uv: [(f32, f32); 4],
        color: [f32; 4],
        blend: Blend,
    ) {
        match self {
            Renderer::Screen(s) => s.quad(texture, corners, uv, color, blend),
            Renderer::Record { quads, .. } => quads.push(Quad { texture, corners, uv, color, blend }),
        }
    }
}

impl Screen {
    fn new() -> Screen {
        let size = SCREEN;
        let mut ctx = window::new_rendering_backend();
        let screen = ctx.new_render_texture(TextureParams {
            width: size.0 as u32,
            height: size.1 as u32,
            format: TextureFormat::RGBA8,
            ..Default::default()
        });
        // L'image 640 × 480 est agrandie à la fenêtre avec lissage : à un
        // facteur non entier, sans lissage, les pixels auraient des tailles
        // inégales.
        ctx.texture_set_filter(screen, FilterMode::Linear, MipmapFilterMode::None);
        let pass = ctx.new_render_pass(screen, None);
        let meta = ShaderMeta {
            images: vec!["tex".to_string()],
            uniforms: UniformBlockLayout {
                uniforms: vec![UniformDesc::new("mvp", UniformType::Mat4)],
            },
        };
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: VERTEX,
                    fragment: FRAGMENT,
                },
                meta,
            )
            .expect("shader");
        let white = ctx.new_texture_from_rgba8(1, 1, &[255; 4]);
        let vertex_buffer = ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Stream,
            BufferSource::empty::<Vertex>(BATCH),
        );
        // Deux triangles par quadrilatère.
        let indices: Vec<u16> = (0..(BATCH / 4) as u16)
            .flat_map(|q| [0, 1, 2, 2, 1, 3].map(|i| q * 4 + i))
            .collect();
        let index_buffer = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&indices),
        );
        let bindings = Bindings {
            vertex_buffers: vec![vertex_buffer],
            index_buffer,
            images: vec![white],
        };
        Screen {
            ctx,
            shader,
            pipelines: HashMap::new(),
            bindings,
            white,
            vertices: Vec::with_capacity(BATCH),
            texture: None,
            blend: Blend::Normal,
            mvp: [0.0; 16],
            screen,
            pass,
            size,
            viewport: (0, 0, 1, 1),
        }
    }

    /// Une texture RGBA (alpha direct), bords bloqués, sans lissage : le jeu
    /// ne règle jamais le filtrage (`SetSamplerState`), et Direct3D 9 prend
    /// par défaut le texel le plus proche.
    fn texture(&mut self, width: u32, height: u32, rgba: &[u8]) -> TextureId {
        let id = self
            .ctx
            .new_texture_from_rgba8(width as u16, height as u16, rgba);
        self.ctx
            .texture_set_filter(id, FilterMode::Nearest, MipmapFilterMode::None);
        self.ctx
            .texture_set_wrap(id, TextureWrap::Clamp, TextureWrap::Clamp);
        id
    }

    /// Commence une image sur l'écran logique, qui occupera ensuite `viewport`
    /// (x, y, largeur, hauteur) de la fenêtre. Fond noir.
    fn begin(&mut self, viewport: (i32, i32, i32, i32)) {
        self.viewport = viewport;
        self.ctx
            .begin_pass(Some(self.pass), PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
        let (w, h) = self.size;
        self.ctx.apply_viewport(0, 0, w as i32, h as i32);
        // Ortho (0..w, 0..h) ; on NE retourne PAS ici : l'écran logique est
        // stocké tel quel dans la texture hors-écran (y=0 en bas de la texture)
        // et c'est le blit de `finish` qui le remet à l'endroit. (Retourner
        // aussi ici donnerait une image à l'envers.)
        let (sx, sy) = (2.0 / w, 2.0 / h);
        self.mvp = [
            sx, 0.0, 0.0, 0.0, 0.0, sy, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, -1.0, 0.0, 1.0,
        ];
        self.texture = None;
    }

    /// L'écran dessiné, agrandi dans la fenêtre (bandes noires autour).
    fn finish(&mut self) {
        self.flush();
        self.ctx.end_render_pass();
        self.ctx
            .begin_default_pass(PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
        let (x, y, w, h) = self.viewport;
        self.ctx.apply_viewport(x, y, w, h);
        let (sw, sh) = self.size;
        self.mvp = [
            2.0 / sw,
            0.0,
            0.0,
            0.0,
            0.0,
            -2.0 / sh,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
            -1.0,
            1.0,
            0.0,
            1.0,
        ];
        self.quad(
            Some(self.screen),
            corners(0.0, 0.0, sw, sh),
            [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
            [1.0; 4],
            Blend::Normal,
        );
        self.flush();
    }

    fn commit(&mut self) {
        self.ctx.end_render_pass();
        self.ctx.commit_frame();
    }

    /// Range un quadrilatère dans le lot en cours ([`Renderer::quad`]).
    fn quad(
        &mut self,
        texture: Option<TextureId>,
        corners: [(f32, f32); 4],
        uv: [(f32, f32); 4],
        color: [f32; 4],
        blend: Blend,
    ) {
        let texture = texture.unwrap_or(self.white);
        if self.texture != Some(texture) || self.blend != blend || self.vertices.len() + 4 > BATCH {
            self.flush();
            self.texture = Some(texture);
            self.blend = blend;
        }
        for i in 0..4 {
            self.vertices.push(Vertex {
                pos: [corners[i].0, corners[i].1],
                uv: [uv[i].0, uv[i].1],
                color,
            });
        }
    }

    fn flush(&mut self) {
        let Some(texture) = self.texture else { return };
        if self.vertices.is_empty() {
            return;
        }
        let pipeline = self.pipeline(self.blend);
        self.ctx.buffer_update(
            self.bindings.vertex_buffers[0],
            BufferSource::slice(&self.vertices),
        );
        self.bindings.images[0] = texture;
        self.ctx.apply_pipeline(&pipeline);
        self.ctx.apply_bindings(&self.bindings);
        self.ctx.apply_uniforms(UniformsSource::table(&self.mvp));
        self.ctx.draw(0, (self.vertices.len() / 4 * 6) as i32, 1);
        self.vertices.clear();
    }

    fn pipeline(&mut self, blend: Blend) -> Pipeline {
        if let Some(&p) = self.pipelines.get(&blend) {
            return p;
        }
        let src = BlendFactor::Value(BlendValue::SourceAlpha);
        let color_blend = match blend {
            Blend::Normal => BlendState::new(
                Equation::Add,
                src,
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            ),
            Blend::Add => BlendState::new(Equation::Add, src, BlendFactor::One),
            Blend::Darken => BlendState::new(
                Equation::Add,
                BlendFactor::Zero,
                BlendFactor::OneMinusValue(BlendValue::SourceColor),
            ),
            Blend::Glow => BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceColor),
                BlendFactor::One,
            ),
            Blend::Inverse => BlendState::new(
                Equation::Add,
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceColor),
            ),
            Blend::Veil => BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceColor),
                BlendFactor::Value(BlendValue::SourceAlpha),
            ),
            Blend::Haze => BlendState::new(
                Equation::Add,
                BlendFactor::One,
                BlendFactor::Value(BlendValue::SourceAlpha),
            ),
            Blend::Replace => BlendState::new(Equation::Add, src, BlendFactor::Zero),
        };
        // L'alpha de l'écran logique reste à 1 (le fond effacé), pour le blit.
        let keep_alpha = BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One);
        let params = PipelineParams {
            color_blend: Some(color_blend),
            alpha_blend: Some(keep_alpha),
            ..Default::default()
        };
        let p = self.ctx.new_pipeline(
            &[BufferLayout::default()],
            &[
                VertexAttribute::new("pos", VertexFormat::Float2),
                VertexAttribute::new("uv", VertexFormat::Float2),
                VertexAttribute::new("color", VertexFormat::Float4),
            ],
            self.shader,
            params,
        );
        self.pipelines.insert(blend, p);
        p
    }
}

const VERTEX: &str = r"#version 100
attribute vec2 pos;
attribute vec2 uv;
attribute vec4 color;
uniform mat4 mvp;
varying vec2 v_uv;
varying vec4 v_color;
void main() {
    v_uv = uv;
    v_color = color;
    gl_Position = mvp * vec4(pos, 0.0, 1.0);
}
";

const FRAGMENT: &str = r"#version 100
precision mediump float;
varying vec2 v_uv;
varying vec4 v_color;
uniform sampler2D tex;
void main() {
    gl_FragColor = texture2D(tex, v_uv) * v_color;
}
";

#[cfg(test)]
mod tests {
    use super::corners;

    #[test]
    fn coins_dans_le_bon_ordre() {
        // (x, y, w, h) -> HG, HD, BG, BD, y vers le bas.
        assert_eq!(
            corners(10.0, 20.0, 100.0, 50.0),
            [(10.0, 20.0), (110.0, 20.0), (10.0, 70.0), (110.0, 70.0)]
        );
    }
}
