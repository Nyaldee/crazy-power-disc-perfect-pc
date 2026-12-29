//! Les écrans entre le menu et le match : la sélection des combattants
//! (ARCADE, état 4) ou des combattants et du stage (VERSUS, état 0xC), l'intro
//! du match (« STAGE n », état 6) et l'écran VS (états 7 et 0xD), avec les
//! disques décoratifs qui les traversent, et le tirage d'ARCADE de l'état 5
//! (`FUN_0041ee00`).
//!
//! Le dessin compose les sprites transcrits ([`crate::game_sprites`]) dans
//! l'ordre de `FUN_00419540`. Comme tout le jeu, la logique et le dessin de
//! ces écrans tirent sur le `rand()` du jeu.

use crate::game_sprites::{self as s, GameSprite};
use crate::rng::Rng;

/// Les feuilles de ces écrans : `SYSTEM_00` à `SYSTEM_02`, `kyaraselect`,
/// `kyaraselect1`.
pub const SLOTS: [u8; 5] = [0x3c, 0x3d, 0x3e, 0x3f, 0x40];

/// La position du curseur sur l'anneau, pour la sorte 1 à 9.
pub const RING: [(f32, f32); 9] = [
    (48.0, 444.5),
    (116.0, 428.5),
    (184.0, 420.5),
    (524.0, 428.5),
    (591.0, 444.5),
    (456.0, 420.5),
    (252.0, 416.5),
    (388.0, 416.5),
    (320.0, 414.5),
];

/// Un disque décoratif (`+0x2ca0`, éléments de `0x34` octets) : sa sorte, sa
/// position et sa vitesse.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DecorDisc {
    kind: i32,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

/// Les disques décoratifs, dans l'ordre où ils sont lancés.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decor {
    discs: Vec<DecorDisc>,
}

impl Decor {
    /// `FUN_0088bba0` sur toute la liste : chaque disque avance, et s'efface en
    /// sortant de `[−500, 1000]`. La liste est parcourue par index pendant
    /// qu'elle s'efface : le disque qui suit un disque effacé saute son image.
    pub fn update(&mut self) {
        let mut i = 0;
        while i < self.discs.len() {
            let d = &mut self.discs[i];
            d.x += d.vx;
            d.y += d.vy;
            let inside = |v: f32| (-500.0..=1000.0).contains(&v);
            if !(inside(d.x) && inside(d.y)) {
                self.discs.remove(i);
            }
            i += 1;
        }
    }

    /// Lance un disque depuis un bord, au hasard : vers la droite depuis
    /// `x = −200` ou vers la gauche depuis `x = 840`, à une vitesse de
    /// `base + rand() % spread`, à une hauteur et d'une sorte tirées.
    pub fn launch(&mut self, rng: &Rng, base: f32, spread: u16) {
        let rightward = rng.below(2) == 0;
        let speed = rng.below(spread) as f32 + base;
        let (x, vx) = if rightward {
            (-200.0, speed)
        } else {
            (840.0, -speed)
        };
        let y = rng.below(0x1e0) as f32;
        let kind = i32::from(rng.below(2));
        self.discs.push(DecorDisc {
            kind,
            x,
            y,
            vx,
            vy: 0.0,
        });
    }

    /// Vide la liste (`FUN_00421090`, à la fin de l'écran VS).
    pub fn clear(&mut self) {
        self.discs.clear();
    }

    /// Les sprites des disques (`FUN_008809b0`).
    fn sprites(&self, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
        self.discs
            .iter()
            .filter_map(|d| s::sprite_008809b0(size, d.x, d.y, d.kind))
            .collect()
    }
}

/// Le parcours d'ARCADE : les adversaires déjà affrontés (`App +0xf5` à
/// `+0xfc`) et le nombre de matchs gagnés (`App +0xf0`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arcade {
    pub fought: [bool; 8],
    pub beaten: i32,
}

/// Le boss, adversaire du sixième match.
const BOSS: i32 = 9;

/// Le niveau de l'ordinateur, selon la difficulté (le choix du sous-menu
/// ARCADE) et le nombre de matchs gagnés : plus il est petit, plus
/// l'ordinateur agit vite et souvent.
const CPU_LEVELS: [[i32; 6]; 3] = [
    [0x12, 0x11, 0x11, 0x10, 0xf, 0xf],
    [0xf, 0xe, 0xd, 0xc, 0xb, 10],
    [0xb, 9, 8, 7, 6, 6],
];

/// Ce que tire `FUN_0041ee00` pour le prochain match d'ARCADE.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcadeDraw {
    /// La sorte de l'adversaire (1 à 8, le boss 9).
    pub opponent: i32,
    /// Le stage (0 à 5).
    pub stage: usize,
    pub cpu_level: i32,
}

impl Arcade {
    /// `FUN_0041ee00` : l'adversaire, tiré parmi les huit sortes pas encore
    /// affrontées (le boss au sixième match), le niveau de l'ordinateur, puis
    /// le stage.
    pub fn draw(&mut self, rng: &Rng, difficulty: usize) -> ArcadeDraw {
        let beaten = self.beaten.clamp(0, 5) as usize;
        let mut opponent = BOSS;
        if beaten < 5 {
            loop {
                let pick = usize::from(rng.below(8));
                if !self.fought[pick] {
                    self.fought[pick] = true;
                    opponent = pick as i32 + 1;
                    break;
                }
            }
        }
        let cpu_level = CPU_LEVELS[difficulty][beaten];
        let stage = usize::from(rng.below(6));
        ArcadeDraw {
            opponent,
            stage,
            cpu_level,
        }
    }
}

/// Une fonction qui compose un écran.
pub type Compose = fn(&ScreenView, &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite>;

/// Ce que lit le dessin de ces écrans.
pub struct ScreenView<'a> {
    /// Le compteur de l'écran (`App +0x100`).
    pub timer: i32,
    /// Les compteurs de l'animation de chaque combattant (`App +0x104`,
    /// `+0x108`), remis à 0 quand le curseur change.
    pub counters: [i32; 2],
    /// Les sortes des deux combattants (1 à 9).
    pub fighters: [i32; 2],
    /// Le choix de chaque joueur validé.
    pub validated: [bool; 2],
    /// La neuvième sorte débloquée.
    pub char9_unlocked: bool,
    /// Le stage (0 à 5, ou 6 « au hasard » à la sélection VERSUS).
    pub stage: usize,
    /// À la sélection VERSUS, le stage confirmé.
    pub stage_confirmed: bool,
    pub beaten: i32,
    pub decor: &'a Decor,
    pub rng: &'a Rng,
}

/// Les cadres latéraux, glissant pendant les 20 premières images : leur
/// position, d'après le compteur.
fn side_frames(timer: i32) -> ([f32; 4], [f32; 2]) {
    let t = timer as f32;
    if timer < 0x14 {
        (
            [t - 13.0, t + 3.0, 654.0 - t, 638.0 - t],
            [t - 5.0, 646.0 - t],
        )
    } else {
        ([6.0, 22.0, 634.0, 618.0], [14.0, 626.0])
    }
}

/// L'art d'un combattant du côté du joueur 0, par sorte.
fn art_left(kind: i32, size: &dyn Fn(u8) -> [f32; 2], x: f32, counter: i32) -> Option<GameSprite> {
    match kind {
        1 => s::sprite_0087aff0(size, x, counter),
        2 => s::sprite_0087b870(size, x, counter),
        3 => s::sprite_0087c0f0(size, x, counter),
        4 => s::sprite_0087c970(size, x, counter),
        5 => s::sprite_0087d1f0(size, x, counter),
        6 => s::sprite_0087da70(size, x, counter),
        7 => s::sprite_0087e2f0(size, x, counter),
        8 => s::sprite_0087eb30(size, x, counter),
        _ => s::sprite_0087f370(size, x, counter),
    }
}

/// L'art d'un combattant du côté du joueur 1, par sorte.
fn art_right(kind: i32, size: &dyn Fn(u8) -> [f32; 2], x: f32, counter: i32) -> Option<GameSprite> {
    match kind {
        1 => s::sprite_0087b430(size, x, counter),
        2 => s::sprite_0087bcb0(size, x, counter),
        3 => s::sprite_0087c530(size, x, counter),
        4 => s::sprite_0087cdb0(size, x, counter),
        5 => s::sprite_0087d630(size, x, counter),
        6 => s::sprite_0087deb0(size, x, counter),
        7 => s::sprite_0087e710(size, x, counter),
        8 => s::sprite_0087ef50(size, x, counter),
        _ => s::sprite_0087f790(size, x, counter),
    }
}

/// Par sorte, aux sélections : la position de l'art de chaque côté (celui du
/// joueur 1 n'est qu'en VERSUS), et celle du nom.
const SELECT_ART_X: [[f32; 9]; 2] = [
    [
        130.0, 160.0, 100.0, 115.0, 140.0, 130.0, 150.0, 150.0, 150.0,
    ],
    [
        510.0, 480.0, 530.0, 525.0, 500.0, 510.0, 490.0, 490.0, 490.0,
    ],
];
const SELECT_NAME_X: [[f32; 9]; 2] = [
    [105.0, 110.0, 94.0, 109.0, 118.5, 91.0, 105.5, 94.0, 134.5],
    [
        535.0, 530.0, 546.0, 531.0, 522.5, 549.0, 534.5, 546.0, 505.5,
    ],
];
/// La position de l'emblème de chaque joueur, aux sélections.
const SELECT_EMBLEM_X: [f32; 2] = [90.0, 550.0];
/// Par sorte, à l'écran VS : la position de l'art de chaque côté, et celle du
/// nom.
const VS_ART_X: [[f32; 9]; 2] = [
    [
        150.0, 180.0, 120.0, 135.0, 160.0, 150.0, 170.0, 170.0, 170.0,
    ],
    [
        490.0, 460.0, 510.0, 505.0, 480.0, 490.0, 470.0, 470.0, 470.0,
    ],
];
const VS_NAME_X: [[f32; 9]; 2] = [
    [105.0, 110.0, 94.0, 109.0, 118.5, 91.0, 105.0, 94.0, 134.0],
    [
        535.0, 530.0, 546.0, 531.0, 522.0, 549.0, 534.0, 546.0, 505.0,
    ],
];

fn index(kind: i32) -> usize {
    (kind.clamp(1, 9) - 1) as usize
}

/// La sélection des combattants d'ARCADE (état 4).
pub fn select(v: &ScreenView, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    selection(v, size, false)
}

/// La sélection VERSUS (état 0xC) : celle d'ARCADE pour les deux joueurs,
/// et, dès qu'un combattant est validé, le choix du stage.
pub fn versus_select(v: &ScreenView, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    selection(v, size, true)
}

/// Les deux sélections : le fond, les disques, les cadres, l'art de chaque
/// combattant, l'anneau, puis pour chaque joueur son curseur (passé la 20ᵉ
/// image), son emblème et son nom.
fn selection(v: &ScreenView, size: &dyn Fn(u8) -> [f32; 2], versus: bool) -> Vec<GameSprite> {
    let players = if versus { 0..2 } else { 0..1 };
    let mut out = Vec::new();
    out.extend(s::sprite_00879300(size));
    out.extend(s::sprite_0087a960(size, v.timer));
    out.extend(v.decor.sprites(size));
    frames(&mut out, v.timer, size, false);
    for j in players.clone() {
        let (k, counter) = (v.fighters[j], v.counters[j]);
        let x = SELECT_ART_X[j][index(k)];
        out.extend(if j == 0 {
            art_left(k, size, x, counter)
        } else {
            art_right(k, size, x, counter)
        });
    }
    out.extend(s::sprite_00879cf0(size, v.timer));
    if !v.char9_unlocked {
        out.extend(s::sprite_00882060(size, v.timer));
    }
    if 0x13 < v.timer {
        for j in players.clone() {
            let (x, y) = RING[index(v.fighters[j])];
            out.extend(s::sprite_008796d0(
                size,
                x,
                y,
                v.timer,
                j as i32,
                i32::from(v.validated[j]),
            ));
        }
    }
    for j in players {
        let (k, counter) = (v.fighters[j], v.counters[j]);
        out.extend(s::sprite_0087fbb0(
            size,
            SELECT_EMBLEM_X[j],
            60.0,
            counter,
            k,
        ));
        out.extend(s::sprite_00880030(
            size,
            SELECT_NAME_X[j][index(k)],
            390.0,
            counter,
            k,
        ));
    }
    if versus && v.validated.contains(&true) {
        stage_picker(&mut out, v, size);
    }
    out
}

/// Le choix du stage de la sélection VERSUS : son cadre, la carte du stage
/// entre celles de ses voisins (atténuées, le défilement bouclant), son nom
/// et, tant qu'il n'est pas confirmé, un éclat qui pulse.
fn stage_picker(out: &mut Vec<GameSprite>, v: &ScreenView, size: &dyn Fn(u8) -> [f32; 2]) {
    let stage = v.stage as i32;
    out.extend(s::sprite_008817e0(size));
    out.extend(s::sprite_00880dc0(size, 320.0, 200.0, stage - 1, 1));
    out.extend(s::sprite_00880dc0(size, 320.0, 300.0, stage + 1, 1));
    out.extend(s::sprite_00880dc0(size, 320.0, 250.0, stage, 0));
    out.extend(s::sprite_00881bb0(size, stage));
    if !v.stage_confirmed {
        out.extend(s::sprite_00881350(size, v.timer));
    }
}

/// Les cadres latéraux : ceux de la sélection et de l'intro, ou ceux de
/// l'écran VS.
fn frames(out: &mut Vec<GameSprite>, timer: i32, size: &dyn Fn(u8) -> [f32; 2], versus: bool) {
    let (bars, caps) = side_frames(timer);
    for (x, side) in bars.into_iter().zip([0, 1, 1, 0]) {
        out.extend(if versus {
            s::sprite_008835d0(size, x, timer, side)
        } else {
            s::sprite_0087a100(size, x, timer, side)
        });
    }
    for (x, side) in caps.into_iter().zip([1, 0]) {
        out.extend(s::sprite_0087a510(size, x, timer, side));
    }
}

/// L'intro du match (état 6) : le stage et son nom, le rang du match.
pub fn intro(v: &ScreenView, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    let mut out = Vec::new();
    out.extend(s::sprite_00884640(size));
    out.extend(v.decor.sprites(size));
    frames(&mut out, v.timer, size, false);
    let stage = v.stage as i32;
    out.extend(s::sprite_00880dc0(size, 320.0, 250.0, stage, 0));
    out.extend(s::sprite_00881bb0(size, stage));
    out.extend(s::sprite_00884a10(
        size, v.rng, 320.0, 183.0, v.beaten, v.timer,
    ));
    out.extend(s::sprite_00885140(size, 320.0, 380.0, v.timer));
    out
}

/// L'écran VS (état 7) : les deux combattants entrent en tremblant pendant
/// 31 images, traversés de deux traits, puis l'écran s'efface passé 120.
pub fn versus(v: &ScreenView, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    let mut out = Vec::new();
    out.extend(s::sprite_00882470(size));
    out.extend(s::sprite_0087a960(size, v.timer));
    out.extend(v.decor.sprites(size));
    frames(&mut out, v.timer, size, true);
    let rng = v.rng;
    let mut shake = [0.0; 2];
    if v.timer < 0x1f {
        for y in [35.0, -35.0] {
            let x = rng.below(400) as f32 - 200.0;
            out.extend(s::sprite_00883060(size, rng, x, y));
        }
        for d in &mut shake {
            *d = rng.below(0x3c) as f32 - 30.0;
        }
    }
    let [k0, k1] = v.fighters;
    out.extend(art_left(
        k0,
        size,
        VS_ART_X[0][index(k0)] + shake[0],
        v.counters[0],
    ));
    out.extend(s::sprite_00880030(
        size,
        VS_NAME_X[0][index(k0)],
        380.0,
        v.counters[0],
        k0,
    ));
    out.extend(art_right(
        k1,
        size,
        VS_ART_X[1][index(k1)] + shake[1],
        v.counters[1],
    ));
    out.extend(s::sprite_00880030(
        size,
        VS_NAME_X[1][index(k1)],
        380.0,
        v.counters[0],
        k1,
    ));
    out.extend(s::sprite_00882840(size, rng));
    out.extend(s::sprite_00882c90(size));
    if 0x77 < v.timer {
        for side in [0, 1] {
            out.extend(s::sprite_008839e0(size, v.timer - 0x78, side));
        }
    }
    out
}

/// La pause du match (« POSE ») : son voile, son menu, et l'option
/// surlignée (0 CONTINUE, 1 RETRY, 2 RETURN TO TITLE).
pub fn pause(choice: i32, size: &dyn Fn(u8) -> [f32; 2], rng: &Rng) -> Vec<GameSprite> {
    let mut out = Vec::new();
    out.extend(s::sprite_00878240(size));
    out.extend(s::sprite_00878610(size));
    out.extend(s::sprite_008841d0(size, rng, choice));
    out
}

/// L'écran d'après défaite, le même menu sans titre, où seules RETRY (1) et
/// RETURN TO TITLE (2) se choisissent.
pub fn continue_screen(choice: i32, size: &dyn Fn(u8) -> [f32; 2], rng: &Rng) -> Vec<GameSprite> {
    let mut out = Vec::new();
    out.extend(s::sprite_00883e00(size));
    out.extend(s::sprite_008841d0(size, rng, choice));
    out
}

/// Le générique de fin (état `0xB`) : à des images fixes (`FUN_008916d0`),
/// une ligne entre au milieu de l'écran, à la hauteur donnée ; sa sorte
/// choisit son image (`FUN_00885e90`).
const CREDITS: [(i32, i32, f32); 67] = [
    (2, 0x37, 240.0),
    (800, 0x0, 480.0),
    (1000, 0x1, 480.0),
    (1050, 0x23, 480.0),
    (1150, 0x2, 480.0),
    (1200, 0x24, 480.0),
    (1300, 0x3, 480.0),
    (1350, 0x25, 480.0),
    (1450, 0x4, 480.0),
    (1500, 0x26, 480.0),
    (1600, 0x5, 480.0),
    (1650, 0x24, 480.0),
    (1750, 0x6, 480.0),
    (1800, 0x25, 480.0),
    (1900, 0x7, 480.0),
    (1950, 0x28, 480.0),
    (2050, 0x8, 480.0),
    (2100, 0x29, 480.0),
    (2200, 0x9, 480.0),
    (2250, 0x2a, 480.0),
    (2350, 0xa, 480.0),
    (2400, 0x2b, 480.0),
    (2600, 0xb, 480.0),
    (2750, 0x2c, 480.0),
    (2820, 0xc, 480.0),
    (2870, 0xd, 480.0),
    (2920, 0xe, 480.0),
    (3020, 0x2d, 480.0),
    (3090, 0xf, 480.0),
    (3190, 0x2e, 480.0),
    (3260, 0x10, 480.0),
    (3360, 0x2f, 480.0),
    (3430, 0x11, 480.0),
    (3530, 0x30, 480.0),
    (3600, 0x12, 480.0),
    (3700, 0x31, 480.0),
    (3770, 0x13, 480.0),
    (3870, 0x32, 480.0),
    (3940, 0x14, 480.0),
    (4040, 0x33, 480.0),
    (4110, 0x15, 480.0),
    (4210, 0x34, 480.0),
    (4280, 0x16, 480.0),
    (4500, 0x17, 480.0),
    (4600, 0x25, 480.0),
    (4650, 0x35, 480.0),
    (4850, 0x18, 480.0),
    (4950, 0x36, 480.0),
    (5150, 0x19, 480.0),
    (5250, 0x36, 480.0),
    (5450, 0x1a, 480.0),
    (5550, 0x36, 480.0),
    (5750, 0x1b, 480.0),
    (5850, 0x36, 480.0),
    (6050, 0x1c, 480.0),
    (6150, 0x36, 480.0),
    (6350, 0x1d, 480.0),
    (6450, 0x36, 480.0),
    (6650, 0x1e, 480.0),
    (6750, 0x36, 480.0),
    (6950, 0x1f, 480.0),
    (7050, 0x36, 480.0),
    (7250, 0x20, 480.0),
    (7350, 0x36, 480.0),
    (7680, 0x21, 480.0),
    (7681, 0x38, 560.0),
    (8700, 0x22, 240.0),
];

/// La ligne du titre, qui attend 690 images avant de défiler ; les deux
/// dernières lignes qui s'arrêtent à 600 images et s'effacent passé 1000 ;
/// la toute dernière, qui reste.
const CREDIT_TITLE: i32 = 0x37;
const CREDIT_HOLDS: [i32; 2] = [0x21, 0x38];
const CREDIT_LAST: i32 = 0x22;

/// Une ligne du générique (`Match +0x21a8c`, éléments de `0x14` octets) : sa
/// sorte, sa position, son compteur.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CreditLine {
    kind: i32,
    x: f32,
    y: f32,
    timer: i32,
}

/// Les lignes du générique, dans l'ordre où elles entrent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Credits {
    lines: Vec<CreditLine>,
}

impl Credits {
    /// Une image du générique, la `frame`-ième : la ligne prévue entre
    /// (`FUN_008916d0`), puis chaque ligne vit (`FUN_00891fb0`). Elle monte de
    /// 0,5 par image et s'efface passé le haut de l'écran, sauf le titre, qui
    /// attend d'abord, les deux lignes qui s'arrêtent puis s'effacent, et la
    /// dernière.
    ///
    /// Le jeu parcourt la liste par index jusqu'à sa taille d'avant les
    /// effacements : la ligne qui suit une ligne effacée saute son image (et
    /// la suivante aussi pour les lignes qui s'arrêtent), et les places
    /// au-delà de la fin, des copies périmées qu'aucun dessin ne lit et que la
    /// ligne suivante écrase, sont sautées ici.
    pub fn update(&mut self, frame: i32) {
        if let Some(&(_, kind, y)) = CREDITS.iter().find(|c| c.0 == frame) {
            self.lines.push(CreditLine {
                kind,
                x: 320.0,
                y,
                timer: 0,
            });
        }
        let count = self.lines.len();
        let mut i = 0;
        while i < count {
            if i < self.lines.len() {
                let line = &mut self.lines[i];
                line.timer += 1;
                let waiting = line.kind == CREDIT_TITLE && line.timer <= 0x2b1;
                if waiting {
                } else if CREDIT_HOLDS.contains(&line.kind) && 600 < line.timer {
                    if 1000 < line.timer {
                        self.lines.remove(i);
                        i += 1;
                    }
                } else if line.kind != CREDIT_LAST {
                    if 0.0 <= line.y {
                        line.y -= 0.5;
                    } else {
                        self.lines.remove(i);
                    }
                }
            }
            i += 1;
        }
    }

    /// Vide la liste (`FUN_00421110`, en quittant la fin).
    pub fn clear(&mut self) {
        self.lines.clear();
    }
}

/// La fin : le fond, les lignes du générique, le premier plan, puis les
/// volets qui s'ouvrent passé l'image 120 et disparaissent à 300.
pub fn ending(timer: i32, credits: &Credits, size: &dyn Fn(u8) -> [f32; 2]) -> Vec<GameSprite> {
    let mut out = Vec::new();
    out.extend(s::sprite_00885a90(size, 0));
    out.extend(
        credits
            .lines
            .iter()
            .filter_map(|l| s::sprite_00885e90(size, l.kind, l.x, l.y)),
    );
    out.extend(s::sprite_00885a90(size, 1));
    if timer < 0x12d {
        let opening = if timer < 0x79 { 0 } else { timer - 0x78 };
        for side in [0, 1] {
            out.extend(s::sprite_00885670(size, opening, side));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_disque_lance_traverse_puis_s_efface() {
        let mut decor = Decor::default();
        let rng = Rng::at_launch();
        decor.launch(&rng, 10.0, 0x28);
        let d = decor.discs[0];
        assert!(d.x == -200.0 || d.x == 840.0);
        for _ in 0..200 {
            decor.update();
        }
        assert!(decor.discs.is_empty());
    }

    #[test]
    fn le_disque_qui_suit_un_disque_efface_saute_son_image() {
        let mut decor = Decor::default();
        decor.discs.push(DecorDisc {
            kind: 0,
            x: 999.0,
            y: 0.0,
            vx: 5.0,
            vy: 0.0,
        });
        decor.discs.push(DecorDisc {
            kind: 0,
            x: 0.0,
            y: 0.0,
            vx: 5.0,
            vy: 0.0,
        });
        decor.update();
        assert_eq!(decor.discs.len(), 1);
        assert_eq!(decor.discs[0].x, 0.0, "le second n'a pas bougé");
    }

    #[test]
    fn le_generique_defile_puis_s_efface() {
        let mut credits = Credits::default();
        for frame in 1..=800 {
            credits.update(frame);
        }
        // Entré à l'image 2, le titre attend jusqu'à son compteur 689, puis monte de 0,5 par image de 691 à 800 : 110 pas.
        assert_eq!(
            credits.lines[0].y,
            240.0 - 0.5 * 110.0,
            "le titre a attendu 690 images"
        );
        assert_eq!(
            (credits.lines[1].kind, credits.lines[1].y),
            (0, 479.5),
            "la première ligne, entrée à cette image, y monte déjà d'un pas"
        );
        for frame in 801..=0x23f0 {
            credits.update(frame);
        }
        assert_eq!(
            credits.lines.iter().map(|l| l.kind).collect::<Vec<_>>(),
            [CREDIT_LAST],
            "seule reste la dernière"
        );
    }

    #[test]
    fn le_tirage_d_arcade_epuise_les_adversaires() {
        let mut arcade = Arcade::default();
        let rng = Rng::at_launch();
        let mut seen = Vec::new();
        for _ in 0..5 {
            let d = arcade.draw(&rng, 1);
            assert!(!seen.contains(&d.opponent));
            seen.push(d.opponent);
            arcade.beaten += 1;
        }
        assert_eq!(arcade.draw(&rng, 1).opponent, BOSS);
    }

    #[test]
    fn le_choix_du_stage_parait_au_premier_combattant_valide() {
        let (decor, rng) = (Decor::default(), Rng::at_launch());
        let view = |validated, stage_confirmed| ScreenView {
            timer: 60,
            counters: [0; 2],
            fighters: [1, 5],
            validated,
            char9_unlocked: false,
            stage: 0,
            stage_confirmed,
            beaten: 0,
            decor: &decor,
            rng: &rng,
        };
        let size = |_| [2048.0, 1024.0];
        let count = |validated, confirmed| versus_select(&view(validated, confirmed), &size).len();
        let base = count([false; 2], false);
        assert_eq!(
            count([true, false], false),
            base + 6,
            "cadre, trois cartes, nom, éclat"
        );
        assert_eq!(
            count([false, true], true),
            base + 5,
            "confirmé : plus d'éclat"
        );
        assert_eq!(
            select(&view([true, false], false), &size).len(),
            base - 4,
            "ARCADE : un seul joueur, sans stage"
        );
    }
}
