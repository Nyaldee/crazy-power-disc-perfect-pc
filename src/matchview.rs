//! Le dessin du match, dans l'ordre du jeu (`FUN_00419540`, états 9 et
//! `0xF`) : le décor et le tableau de score, les ombres au sol, puis tout le
//! reste trié du plus haut à l'écran au plus bas (le tri du peintre), chaque
//! joueur étant précédé de sa traînée ; puis le premier plan, les repères
//! d'atterrissage, le panneau des jauges, et les effets dont les particules.
//! Tout est posé aux coordonnées du jeu (l'écran logique 640 × 480),
//! décalées par la secousse de l'écran, sauf l'interface.
//!
//! Sont dessinés avec les vrais sprites du jeu : le décor des stages et
//! leurs obstacles ([`crate::stage_view`]), le corps et la traînée des joueurs
//! ([`crate::body`]), les disques, leurs traînées, leurs ombres et le repère
//! d'atterrissage ([`crate::disc_frames`]), le panneau des jauges
//! ([`crate::gauge_panel`]), les effets typés ([`crate::effects_view`]), les
//! objets, la file d'affichage et les bannières ([`crate::overlays_view`]),
//! les particules et l'arbitre. Le jeu tire au hasard en dessinant (le tremblement
//! de certains états, et bien d'autres dessins) ; ces tirages se font, comme
//! dans le jeu, sur le générateur de la partie, dans l'ordre du dessin. Ce
//! que le dessin écrit dans la partie est fait par le moteur
//! ([`crate::engine::frame::drawn`]).

use crate::engine::flaws::Flaw;
use crate::body::{self, Body, BodyFrame};
use crate::data::Assets;
use crate::disc_frames::{self, DiscKind, MARKER_CYCLE};
use crate::effects_view;
use crate::engine::obstacles::Kind;
use crate::engine::{Match, TRAIL_SHIFTED, TrailPoint};
use crate::game_sprites;
use crate::gauge_panel;
use crate::gfx::{Gfx, Sprite};
use crate::overlays_view;
use crate::particles::Particle;
use crate::render::{Blend, Renderer};
use crate::rng::Rng;
use crate::sheets::Sheets;
use crate::stage_view;

/// Ce que le dessin du match garde d'une image à l'autre. Ses tirages se font
/// sur le générateur du match, que le jeu partage entre logique et dessin.
#[derive(Default)]
pub struct View {
    /// Le compteur des dessins du repère d'atterrissage (`DAT_008fe9d8`).
    marker_clock: u8,
}

impl View {
    pub fn new() -> View {
        View::default()
    }
}
/// L'ombre d'un joueur (`P_SHADOW.ghp`).
const SHADOW: &str = "P_SHADOW.ghp";
/// Les feuilles dont les coordonnées sources sont rapportées, par joueur.
const FIRST_SHEET: [u8; 2] = [0, 0x14];

/// Les disques (`DISK_01.ghp`, emplacement `0x29`).
const DISK: &str = "DISK_01.ghp";
/// Les effets, dont les particules (`EFFECT_00.ghp`, emplacement `0x5a`).
const EFFECT: &str = "EFFECT_00.ghp";

/// Ce que le tri du peintre ordonne, dans l'ordre où le jeu le parcourt.
#[derive(Clone, Copy)]
enum Drawn {
    Player(usize),
    Disc,
    Flying(usize),
    Item(usize),
    Missile(usize),
    Obstacle(usize),
}

/// Le décalage de la secousse de l'écran.
type Shake = (f32, f32);

/// Dessine le match (entre `begin` et `finish` du `Renderer`).
pub fn draw(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match, view: &mut View) {
    let shake = (m.camera[0], m.camera[2]);
    stage_view::draw_back(r, gfx, assets, m);
    let disk = gfx.sprite(r, assets, DISK).ok();

    // Les ombres, au sol sous tout le reste : les joueurs (`FUN_00403df0`),
    // le disque s'il en a une, les disques volants, les missiles, puis les
    // obstacles du boss et de la sorte 7.
    if let Ok(s) = gfx.sprite(r, assets, SHADOW) {
        for p in &m.players {
            player_shadow(r, &s, p.kind, p.x + shake.0, p.y + shake.1, p.z);
        }
        let d = &m.disc;
        if !d.no_shadow {
            let (quad, gray) = disc_frames::shadow(d.x + shake.0, d.y + shake.1, d.z, s.w, s.h);
            blit_shadow(r, &s, quad, gray);
        }
        for f in m.flying.iter().filter(|f| f.active) {
            let (quad, gray) =
                disc_frames::flying_shadow(f.x + shake.0, f.y + shake.1, f.z, f.opacity, s.w, s.h);
            blit_shadow(r, &s, quad, gray);
        }
        for it in m.missiles.iter().flatten() {
            let (quad, gray) = disc_frames::shadow(it.x + shake.0, it.y + shake.1, it.z, s.w, s.h);
            blit_shadow(r, &s, quad, gray);
        }
    }
    draw_obstacles_floor(r, gfx, assets, m, shake);
    // Les effets et les impacts au sol (`FUN_0086ae20`), puis l'ombre de chaque objet,
    // celle d'un disque.
    effects_view::draw_floor(r, gfx, assets, m, &m.rng);
    overlays_view::draw_ground(r, gfx, assets, m);
    if let Ok(s) = gfx.sprite(r, assets, SHADOW) {
        for it in m.items.iter().filter(|it| it.active) {
            let (quad, gray) = disc_frames::shadow(it.x + shake.0, it.y + shake.1, it.z, s.w, s.h);
            blit_shadow(r, &s, quad, gray);
        }
    }

    // Le tri du peintre : le plus petit `y` d'abord ; à égalité, le dernier
    // parcouru (le jeu garde le candidat dont le `y` est inférieur ou égal).
    // Les quatre disques volants y sont tous, actifs ou non : leur traînée se
    // dessine encore après eux. Les obstacles, parcourus à la fin, ne
    // l'emportent que d'un `y` strictement plus petit : à égalité, ils passent
    // après le reste, et dans leur ordre.
    let mut order = vec![
        (m.players[0].y, Drawn::Player(0)),
        (m.players[1].y, Drawn::Player(1)),
        (m.disc.y, Drawn::Disc),
    ];
    order.extend(
        m.flying
            .iter()
            .enumerate()
            .map(|(i, f)| (f.y, Drawn::Flying(i))),
    );
    order.extend(
        m.items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.active)
            .map(|(i, it)| (it.y, Drawn::Item(i))),
    );
    order.extend(
        m.missiles
            .iter()
            .enumerate()
            .filter_map(|(i, it)| Some((it.as_ref()?.y, Drawn::Missile(i)))),
    );
    // Le rang à égalité de `y` : négatif ou nul pour le reste (le dernier
    // parcouru d'abord), positif pour les obstacles (dans l'ordre).
    let mut ranked: Vec<(f32, i64, Drawn)> = order
        .into_iter()
        .enumerate()
        .map(|(i, (y, item))| (y, -(i as i64), item))
        .collect();
    let obstacles = m.obstacles.iter().enumerate();
    ranked.extend(obstacles.map(|(i, o)| (o.y, i as i64 + 1, Drawn::Obstacle(i))));
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, _, item) in ranked {
        match item {
            Drawn::Player(j) => {
                effects_view::draw_behind(r, gfx, assets, m, j, &m.rng);
                draw_trail(r, gfx, assets, m, j, shake, &m.rng);
                draw_body(r, gfx, assets, m, j, shake, &m.rng);
                effects_view::draw_front(r, gfx, assets, m, j, &m.rng);
            }
            Drawn::Disc => {
                effects_view::draw_behind_disc(r, gfx, assets, m, &m.rng);
                if let Some(s) = disk {
                    draw_disc(r, &s, m, shake);
                }
                effects_view::draw_front_disc(r, gfx, assets, m, &m.rng);
            }
            Drawn::Flying(i) => {
                if let Some(s) = disk {
                    draw_flying(r, &s, m, i, shake);
                }
            }
            Drawn::Item(i) => draw_item(r, gfx, assets, m, i, shake),
            Drawn::Missile(i) => {
                if let Some(missile) = &m.missiles[i] {
                    effects_view::draw_missile(r, gfx, assets, m, missile, &m.rng);
                }
            }
            Drawn::Obstacle(i) => stage_view::draw_obstacle(r, gfx, assets, m, i),
        }
    }

    // Le premier plan, puis l'arbitre.
    stage_view::draw_front(r, gfx, assets, m);
    if let Some(s) = disk {
        draw_markers(r, &s, m, shake, &mut view.marker_clock);
    }
    if let Ok(s) = gfx.sprite(r, assets, gauge_panel::SHEET) {
        gauge_panel::draw(r, &s, m, &m.rng);
    }
    // La file d'affichage (`FUN_0086b650`), puis `FUN_0045a230` : les
    // bannières, les effets de premier plan, les deux bancs de particules.
    overlays_view::draw_queue(r, gfx, assets, m);
    overlays_view::draw_banners(r, gfx, assets, m);
    effects_view::draw_foreground_under(r, gfx, assets, m, &m.rng);
    // La mise en scène d'un coup spécial (`FUN_00415020`) : tant que sa
    // bannière passe, le joueur est redessiné par-dessus, avec ses effets.
    for j in 0..2 {
        if m.banners[j].is_some() {
            effects_view::draw_behind(r, gfx, assets, m, j, &m.rng);
            draw_body(r, gfx, assets, m, j, shake, &m.rng);
            effects_view::draw_front(r, gfx, assets, m, j, &m.rng);
        }
    }
    effects_view::draw_foreground_over(r, gfx, assets, m, &m.rng);
    if let Ok(s) = gfx.sprite(r, assets, EFFECT) {
        for p in m.particles_a.iter() {
            draw_particle(r, &s, p, shake);
        }
    }
    effects_view::draw_drifts(r, gfx, assets, m);
}

/// Un objet du pool de 100 : une fonction par sorte (`FUN_004682e0` à
/// `FUN_00469e10`, sur `EFFECT_03.ghp`), qui reçoit la position décalée de
/// la secousse, la hauteur, le compteur, l'angle et la teinte.
fn draw_item(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    i: usize,
    shake: Shake,
) {
    let Some(sh) = Sheets::load(r, gfx, assets, &[ITEM_SHEET]) else {
        return;
    };
    let it = &m.items[i];
    let size = |slot| sh.size(slot);
    let (x, y, z, t, a) = (it.x + shake.0, it.y + shake.1, it.z, it.timer, it.angle);
    let [cr, cg, cb] = it.color;
    let sprite = match it.kind {
        0 => game_sprites::sprite_004682e0(size, x, y, z, t, a, cr, cg, cb),
        1 => game_sprites::sprite_00468850(size, x, y, z, t, a, cr, cg, cb),
        2 => game_sprites::sprite_00468dc0(size, x, y, z, t, a, cr, cg, cb),
        3 => game_sprites::sprite_00469330(size, x, y, z, t, a, cr, cg, cb),
        4 => game_sprites::sprite_004698a0(size, x, y, z, t, a, cr, cg, cb),
        5 => game_sprites::sprite_00469e10(size, x, y, z, t, a, cr, cg, cb),
        _ => None,
    };
    sh.draw(r, &sprite.into_iter().collect::<Vec<_>>());
}

/// La feuille des objets (`EFFECT_03.ghp`).
const ITEM_SHEET: u8 = 0x5d;

/// Une particule (`FUN_00478820`) : un point de 3 de `EFFECT_00.ghp`, grandi
/// avec la hauteur, en lueur, de sa couleur.
fn draw_particle(r: &mut Renderer, s: &Sprite, p: &Particle, shake: Shake) {
    let (x, y, z) = (p.x + shake.0, p.y + shake.1, p.z);
    let left = z / 80.0 + (x - 1.5);
    let top = z / 80.0 + (y - 1.5) + z;
    let (right, bottom) = ((left + 3.0) - z / 40.0, (top + 3.0) - z / 40.0);
    let color = [p.color[0], p.color[1], p.color[2], 1.0];
    s.blit(
        r,
        [1000.0, 0.0, 1004.0, 4.0],
        [left, top, right - left, bottom - top],
        color,
        Blend::Glow,
    );
}

/// Une ombre de disque : toute la texture, assombrissante.
fn blit_shadow(r: &mut Renderer, s: &Sprite, quad: [f32; 4], gray: f32) {
    let [left, top, right, bottom] = quad;
    s.blit(
        r,
        [0.0, 0.0, s.w, s.h],
        [left, top, right - left, bottom - top],
        [gray, gray, gray, 1.0],
        Blend::Darken,
    );
}

/// Une image de `DISK_01.ghp`.
fn blit_disc(
    r: &mut Renderer,
    s: &Sprite,
    quad: [f32; 4],
    src: [f32; 4],
    color: [f32; 4],
    blend: Blend,
) {
    let [left, top, right, bottom] = quad;
    s.blit(
        r,
        src,
        [left, top, right - left, bottom - top],
        color,
        blend,
    );
}

/// Une entrée de traînée (`FUN_00426000`) : l'image du disque grandie de 3
/// de chaque côté, rouge translucide additive, d'autant plus pâle que
/// `fade` est grand.
fn draw_trail_entry(r: &mut Renderer, s: &Sprite, e: &TrailPoint, shake: Shake, fade: f32) {
    if e.y == -1000.0 {
        return;
    }
    let Some(f) = disc_frames::frame(
        DiscKind::Trail,
        e.x + shake.0,
        e.y + shake.1,
        e.z,
        e.state,
        e.settle_timer,
    ) else {
        return;
    };
    let [left, top, right, bottom] = f.quad;
    let quad = [left - 3.0, top - 3.0, right + 3.0, bottom + 3.0];
    blit_disc(r, s, quad, f.src, [1.0, 0.3, 0.3, 1.0 - fade], Blend::Add);
}

/// Le disque principal à son tour : sa traînée (`longueur` entrées, une sur
/// `pas`, de la plus récente moins un pas à la plus ancienne, pâlissant avec
/// l'âge), puis le disque (`FUN_00423ab0`), en lueur dans l'état `0x5a`.
/// Les effets de la scène l'entourent ([`effects_view`]).
fn draw_disc(r: &mut Renderer, s: &Sprite, m: &Match, shake: Shake) {
    let (length, step) = (m.disc_trail_length, m.disc_trail_step);
    // Le jeu boucle sans fin sur un pas nul ; la partie n'en pose jamais
    // avant le premier dessin.
    if 0 < step {
        let mut i = length - step;
        while 0 <= i {
            let fade = (1.0 / length as f32) * i as f32;
            draw_trail_entry(r, s, &m.disc_trail[i as usize], shake, fade);
            i -= step;
        }
    }
    let d = &m.disc;
    if let Some(f) = disc_frames::frame(
        DiscKind::Main,
        d.x + shake.0,
        d.y + shake.1,
        d.z,
        d.state,
        d.settle_timer,
    ) {
        let blend = if d.state == 0x5a {
            Blend::Glow
        } else {
            Blend::Normal
        };
        blit_disc(r, s, f.quad, f.src, [1.0; 4], blend);
    }
}

/// Le disque volant `i` à son tour : sa traînée (une entrée sur deux de ses
/// 20, de la plus ancienne à la plus récente, plus pâle qu'il est
/// transparent), puis lui-même s'il est actif (`FUN_00428ea0`), estompé de
/// son opacité.
fn draw_flying(r: &mut Renderer, s: &Sprite, m: &Match, i: usize, shake: Shake) {
    let f = &m.flying[i];
    let base = TRAIL_SHIFTED + i * crate::engine::flying::TRAIL_PER_DISC;
    for age in (1..crate::engine::flying::TRAIL_PER_DISC).rev().step_by(2) {
        let fade = (age as f32 * 0.05 + (1.0 - f.opacity)).min(1.0);
        draw_trail_entry(r, s, &m.disc_trail[base + age], shake, fade);
    }
    if !f.active {
        return;
    }
    if let Some(frame) = disc_frames::frame(
        DiscKind::Flying,
        f.x + shake.0,
        f.y + shake.1,
        f.z,
        f.state,
        f.timer,
    ) {
        let a = if frame.opaque { 1.0 } else { f.opacity };
        let tint = 1.0 - (1.0 - a);
        blit_disc(
            r,
            s,
            frame.quad,
            frame.src,
            [1.0, tint, tint, a],
            Blend::Normal,
        );
    }
}

/// Les repères d'atterrissage, après le tri du peintre : celui du disque
/// lancé, sous lui pendant la parade et les rebonds de super, sinon au point
/// prévu par le moteur ; puis ceux des disques volants qui en portent un.
fn draw_markers(r: &mut Renderer, s: &Sprite, m: &Match, shake: Shake, clock: &mut u8) {
    let mut mark = |r: &mut Renderer, x: f32, y: f32, z: f32| {
        let (quad, src, color) = disc_frames::marker(x + shake.0, y + shake.1, z, *clock);
        blit_disc(r, s, quad, src, color, Blend::Normal);
        *clock = (*clock + 1) % MARKER_CYCLE;
    };
    let d = &m.disc;
    if d.landing_marker != 0 {
        if matches!(d.state, 0x32 | 0x8f | 0x90) {
            mark(r, d.x, d.y, d.z);
        } else {
            let [x, y, z] = m.ai_target;
            mark(r, x, y, z);
        }
    }
    for f in m.flying.iter().filter(|f| f.landing_marker) {
        mark(r, f.x, f.y, f.z);
    }
}

/// Ce que les obstacles posent au sol, dans leur ordre : l'ombre d'un disque
/// sous une bombe ou une boule de feu, celle de la sorte 0 sous un rayon, et la
/// zone de la sorte 7.
fn draw_obstacles_floor(r: &mut Renderer, gfx: &mut Gfx, assets: &mut Assets, m: &Match, shake: (f32, f32)) {
    for (i, o) in m.obstacles.iter().enumerate() {
        let (x, y) = (o.x + shake.0, o.y + shake.1);
        match o.kind {
            Kind::Zone => stage_view::draw_zone(r, gfx, assets, m, i),
            Kind::Bomb | Kind::FireBall | Kind::Beam => {
                if let Ok(s) = gfx.sprite(r, assets, SHADOW) {
                    if o.kind == Kind::Beam {
                        player_shadow(r, &s, 0, x, y, o.z);
                    } else {
                        let (quad, gray) = disc_frames::shadow(x, y, o.z, s.w, s.h);
                        blit_shadow(r, &s, quad, gray);
                    }
                }
            }
            _ => {}
        }
    }
}

/// L'ombre d'un joueur : la texture entière, centrée sous lui et décalée de
/// la moitié de sa hauteur (plus grande pour la sorte 9), d'autant plus
/// claire qu'il est haut.
fn player_shadow(r: &mut Renderer, s: &Sprite, kind: i32, x: f32, y: f32, z: f32) {
    let (w, h) = (s.w, s.h);
    let (mut left, mut top) = (
        (z / 2.0 + x) - (w as u32 >> 1) as f32,
        (y - z / 2.0) - (h as u32 >> 1) as f32,
    );
    let (mut right, mut bottom) = (w + left, h + top);
    if kind == 9 {
        left -= 30.0;
        top -= 30.0;
        right = w + left + 60.0;
        bottom = h + top + 60.0;
    }
    let gray = (z / 30.0) * 0.1 + 0.8;
    s.blit(
        r,
        [0.0, 0.0, w, h],
        [left, top, right - left, bottom - top],
        [gray, gray, gray, 1.0],
        Blend::Darken,
    );
}

/// Une image du joueur `j`, sur la feuille de son emplacement. Une image du
/// joueur 1 qui désigne un emplacement du joueur 0 prend la même feuille chez
/// lui, sauf avec l'erreur du jeu ([`Flaw::SuperSheet`]).
fn blit_frame(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    j: usize,
    frame: &BodyFrame,
    blend: Blend,
) {
    let own = FIRST_SHEET[j] <= frame.sheet;
    let (owner, sheet) = match own {
        true => (j, frame.sheet),
        false if m.has(Flaw::SuperSheet) => (0, frame.sheet),
        false => (j, frame.sheet + FIRST_SHEET[j]),
    };
    let Some(name) = body::of(m.players[owner].kind).and_then(|body| (body.sheet)(sheet)) else {
        return;
    };
    let Ok(s) = gfx.sprite(r, assets, name) else {
        return;
    };
    let [u0, v0, u1, v1] = frame.uv;
    let src = [u0 * s.w, v0 * s.h, u1 * s.w, v1 * s.h];
    let [left, top, right, bottom] = frame.quad;
    s.blit(
        r,
        src,
        [left, top, right - left, bottom - top],
        frame.color,
        blend,
    );
}

/// La taille de la première feuille du joueur `j`.
fn first_sheet(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    body: &Body,
    j: usize,
) -> Option<[f32; 2]> {
    let s = gfx.sprite(r, assets, (body.sheet)(FIRST_SHEET[j])?).ok()?;
    Some([s.w, s.h])
}

/// Le corps du joueur `j` (`FUN_00413bf0`).
fn draw_body(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    j: usize,
    shake: (f32, f32),
    rng: &Rng,
) {
    let p = &m.players[j];
    let Some(body) = body::of(p.kind) else {
        return;
    };
    let Some(size) = first_sheet(r, gfx, assets, body, j) else {
        return;
    };
    if let Some(frame) = (body.draw[j])(
        p.x + shake.0,
        p.y + shake.1,
        p.z,
        p.substate,
        p.state,
        rng,
        size,
    ) {
        blit_frame(r, gfx, assets, m, j, &frame, Blend::Normal);
    }
}

/// La traînée du joueur `j` (`FUN_00415cc0`) : `longueur × pas` entrées, une
/// sur `pas`, de la plus ancienne (effacée) à la plus récente, en additif.
fn draw_trail(
    r: &mut Renderer,
    gfx: &mut Gfx,
    assets: &mut Assets,
    m: &Match,
    j: usize,
    shake: (f32, f32),
    rng: &Rng,
) {
    let Some(body) = body::of(m.players[j].kind) else {
        return;
    };
    let Some(size) = first_sheet(r, gfx, assets, body, j) else {
        return;
    };
    let (length, step) = (m.trail_length[j] * m.trail_step[j], m.trail_step[j]);
    if length <= 0 || step <= 0 {
        return;
    }
    let mut i = length;
    while 0 < i {
        let Some(e) = m.player_trail[j].get(i as usize) else {
            break;
        };
        if e.y != -1000.0 {
            let age = (1.0 / length as f32) * i as f32;
            let image = |side: usize, rng: &Rng| (body.trail[side])(e.x + shake.0, e.y + shake.1, e.z, e.settle_timer, e.state, age, rng, size);
            if let Some(mut frame) = image(j, rng) {
                // La sorte 7 en joueur 1 prend la teinte qu'elle a en joueur 0.
                if (m.players[j].kind, j) == (7, 1)
                    && !m.has(Flaw::OpaqueTrail)
                    && let Some(blue) = image(0, &rng.clone())
                {
                    frame.color = blue.color;
                }
                blit_frame(r, gfx, assets, m, j, &frame, Blend::Add);
            }
        }
        i -= step;
    }
}
