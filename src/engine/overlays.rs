//! La file d'affichage du match (`+0x15634`) : les inscriptions et les
//! éclats posés au-dessus du jeu (points marqués, « READY », « GO », fin de
//! manche, impacts…), et les bannières des coups spéciaux.
//!
//! `FUN_00892c00` émet un élément d'une catégorie (`0x65` à `0x7a`) au premier
//! emplacement libre de sa réserve, chacune à son décalage, petite (une à six
//! places, vingt pour les points) ; `0x79` partage la réserve de `0x65`, son
//! compteur partant de 1. Un emplacement range l'angle (`+4`), la position
//! (`+8..+0x10`, la hauteur servant souvent de variante), le compteur
//! (`+0x14`) et trois valeurs d'émission (`+0x18..+0x20`).
//!
//! Au début de chaque image de match, avant le test de l'arrêt sur image,
//! `FUN_008940c0` fait vivre chaque catégorie : le compteur avance, l'élément
//! disparaît passé sa durée, puis il bouge. Ces vies ne sont pas que
//! visuelles : les points joués sonnent à leur première image, deux
//! inscriptions de fin de manche lancent un éclair (et un son), et quatre
//! catégories tirent au hasard sur le générateur de la partie, chaque image.
//!
//! Les bannières des coups spéciaux (deux places, une par joueur, à
//! `+0x15ea4`) sont écrites directement par les coups ; `FUN_00478570` les
//! fait vivre, juste après, avec leurs éclairs (`+0x15eec`) : pendant trente
//! et une images la bannière sème des particules autour du joueur, et à des
//! images fixes elle pose éclairs et effets de premier plan. Elle aussi tire
//! sur le générateur de la partie.

use crate::engine::effects::{Effect, FOREGROUND};
use crate::engine::{Match, math};

/// Un élément de la file, d'une bannière ou d'un éclair de bannière.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Overlay {
    /// `+4` : l'angle, en degrés.
    pub angle: f32,
    pub x: f32,
    pub y: f32,
    /// `+0x10` : la hauteur, qui sert le plus souvent de variante.
    pub z: f32,
    /// `+0x14` : le compteur.
    pub timer: i32,
    /// `+0x18..+0x20` : trois valeurs d'émission ; les points s'y servent de
    /// la première comme sens de glisse, l'éclair d'une bannière comme teinte.
    pub params: [f32; 3],
}

/// Ce qu'un élément fait de lui-même à chaque image, après avoir vieilli.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    Still,
    /// Les points : l'angle descend de 30 vers 0 (sans s'y arrêter s'il le
    /// saute), et l'élément glisse de 0,5 à gauche si sa première valeur vaut
    /// 1, à droite si elle vaut 0.
    Score,
    /// Monte (`fast` négatif) ou descend de `fast` pendant 7 images, puis de
    /// `slow`.
    Rise {
        fast: f32,
        slow: f32,
    },
    /// L'angle descend de 30 vers 0 ; arrivé à 0, l'élément remonte de 0,1
    /// par image, sinon de 30.
    Sink,
    /// L'angle tiré au hasard dans `[−5, 4]`, chaque image.
    Shiver,
    /// L'angle descend de 30 vers 0.
    Unwind,
    /// Traverse l'écran : 20 par axe pendant 11 images, `slow` jusqu'à 200,
    /// puis 20 ; la variante (la hauteur) choisit le sens de chaque axe parmi
    /// `ways` (une variante hors de la liste ne bouge pas).
    Fly {
        slow: f32,
        ways: &'static [(f32, f32)],
    },
    /// File de 100 par image le long de son angle.
    Shoot,
    /// Passé 9 images, l'angle tiré au hasard dans `[−15, 14]`.
    Spark,
    /// L'angle tiré au hasard dans `[−10, 9]`, chaque image.
    Flicker,
    /// L'angle bouge au hasard de `[−10, 9]`, chaque image.
    Wobble,
}

/// Ce qu'une catégorie fait de particulier en vieillissant.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    None,
    /// À sa première image, les points sonnent selon la variante (0, 1 ou
    /// 2 : les sons `0x2f`, `0x30`, `0x31`).
    ScoreSound,
    /// À l'image `at`, un éclair de premier plan au centre de l'écran, de
    /// teinte `tint`, avec le son `sound` s'il y en a un.
    Flash {
        at: i32,
        tint: [f32; 3],
        sound: Option<u32>,
    },
}

/// Une catégorie : son numéro, la taille de sa réserve, sa durée (`None` : elle ne
/// disparaît jamais d'elle-même), son événement et son mouvement.
struct Category {
    kind: i32,
    len: usize,
    life: Option<i32>,
    event: Event,
    motion: Motion,
}

/// Les sens de traversée des inscriptions de fin de manche, par variante.
const DIAGONALS: [(f32, f32); 4] = [(1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (-1.0, 1.0)];
const CROSSED: [(f32, f32); 4] = [(1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0)];

/// Le centre de l'écran, où tombent les éclairs de fin de manche.
const CENTER: (f32, f32) = (320.0, 240.0);

/// Les catégories, dans l'ordre de leurs réserves (et de leur vie) : 0x65
/// `+0x15634`, 0x66 `+0x15904`, 0x67 `+0x15928`, 0x68 `+0x1594c`, 0x69
/// `+0x15970`, 0x6a `+0x15994`, 0x6b `+0x159b8`, 0x6c `+0x159dc`, 0x6d
/// `+0x15a00`, 0x6e `+0x15a24`, 0x6f `+0x15a48`, 0x70 `+0x15a90`, 0x71
/// `+0x15ad8`, 0x72 `+0x15afc`, 0x73 `+0x15b20`, 0x74 `+0x15b8c`, 0x75
/// `+0x15c64`, 0x76 `+0x15c88`, 0x77 `+0x15cac`, 0x78 `+0x15d84`, 0x7a
/// `+0x15e5c`.
const CATEGORIES: [Category; 21] = [
    Category {
        kind: 0x65,
        len: 20,
        life: Some(0x50),
        event: Event::ScoreSound,
        motion: Motion::Score,
    },
    Category {
        kind: 0x66,
        len: 1,
        life: Some(0x3c),
        event: Event::None,
        motion: Motion::Rise {
            fast: -45.0,
            slow: -0.5,
        },
    },
    Category {
        kind: 0x67,
        len: 1,
        life: Some(0x3c),
        event: Event::None,
        motion: Motion::Rise {
            fast: 45.0,
            slow: 0.5,
        },
    },
    Category {
        kind: 0x68,
        len: 1,
        life: Some(0x3c),
        event: Event::None,
        motion: Motion::Rise {
            fast: 45.0,
            slow: 0.5,
        },
    },
    Category {
        kind: 0x69,
        len: 1,
        life: Some(0x3c),
        event: Event::None,
        motion: Motion::Still,
    },
    Category {
        kind: 0x6a,
        len: 1,
        life: Some(0x3c),
        event: Event::None,
        motion: Motion::Still,
    },
    Category {
        kind: 0x6b,
        len: 1,
        life: Some(100),
        event: Event::Flash {
            at: 12,
            tint: [1.0, 1.0, 1.0],
            sound: None,
        },
        motion: Motion::Sink,
    },
    Category {
        kind: 0x6c,
        len: 1,
        life: Some(100),
        event: Event::None,
        motion: Motion::Still,
    },
    Category {
        kind: 0x6d,
        len: 1,
        life: Some(100),
        event: Event::None,
        motion: Motion::Shiver,
    },
    Category {
        kind: 0x6e,
        len: 1,
        life: Some(0x96),
        event: Event::Flash {
            at: 14,
            tint: [1.0, 1.0, 0.4],
            sound: Some(0x11),
        },
        motion: Motion::Unwind,
    },
    Category {
        kind: 0x6f,
        len: 2,
        life: Some(300),
        event: Event::None,
        motion: Motion::Fly {
            slow: 0.25,
            ways: &DIAGONALS,
        },
    },
    Category {
        kind: 0x70,
        len: 2,
        life: Some(300),
        event: Event::None,
        motion: Motion::Fly {
            slow: 0.15,
            ways: &DIAGONALS,
        },
    },
    Category {
        kind: 0x71,
        len: 1,
        life: Some(300),
        event: Event::None,
        motion: Motion::Fly {
            slow: 0.2,
            ways: &[(1.0, -1.0), (-1.0, -1.0)],
        },
    },
    Category {
        kind: 0x72,
        len: 1,
        life: Some(300),
        event: Event::None,
        motion: Motion::Fly {
            slow: 0.2,
            ways: &[(1.0, 1.0), (-1.0, 1.0)],
        },
    },
    Category {
        kind: 0x73,
        len: 3,
        life: Some(300),
        event: Event::None,
        motion: Motion::Fly {
            slow: 0.1,
            ways: &CROSSED,
        },
    },
    Category {
        kind: 0x74,
        len: 6,
        life: Some(0x3c),
        event: Event::None,
        motion: Motion::Shoot,
    },
    Category {
        kind: 0x75,
        len: 1,
        life: None,
        event: Event::None,
        motion: Motion::Still,
    },
    Category {
        kind: 0x76,
        len: 1,
        life: Some(0x5a),
        event: Event::None,
        motion: Motion::Still,
    },
    Category {
        kind: 0x77,
        len: 6,
        life: Some(0x14),
        event: Event::None,
        motion: Motion::Spark,
    },
    Category {
        kind: 0x78,
        len: 6,
        life: Some(0x14),
        event: Event::None,
        motion: Motion::Flicker,
    },
    Category {
        kind: 0x7a,
        len: 2,
        life: Some(0x14),
        event: Event::None,
        motion: Motion::Wobble,
    },
];

/// Les points d'un but aérien, qui partagent la réserve des points (`0x65`).
const SCORE_AGAIN: i32 = 0x79;

fn category(kind: i32) -> usize {
    let kind = if kind == SCORE_AGAIN { 0x65 } else { kind };
    CATEGORIES
        .iter()
        .position(|c| c.kind == kind)
        .unwrap_or_else(|| panic!("catégorie {kind:#x} de la file inconnue"))
}

/// Les réserves de la file.
#[derive(Clone, Debug, PartialEq)]
pub struct Queue {
    pools: Vec<Vec<Option<Overlay>>>,
}

impl Default for Queue {
    fn default() -> Queue {
        Queue::new()
    }
}

impl Queue {
    pub fn new() -> Queue {
        Queue {
            pools: CATEGORIES.iter().map(|c| vec![None; c.len]).collect(),
        }
    }

    /// Les emplacements de la catégorie `kind`.
    pub fn slots(&self, kind: i32) -> &[Option<Overlay>] {
        &self.pools[category(kind)]
    }

    /// `FUN_00892c00` : un élément de la catégorie `kind`, au premier
    /// emplacement libre de sa réserve ; rien si elle est pleine.
    pub fn push(&mut self, kind: i32, x: f32, y: f32, z: f32, angle: f32, params: [f32; 3]) {
        let timer = i32::from(kind == SCORE_AGAIN);
        if let Some(slot) = self.pools[category(kind)].iter_mut().find(|s| s.is_none()) {
            *slot = Some(Overlay {
                angle,
                x,
                y,
                z,
                timer,
                params,
            });
        }
    }
}

/// `FUN_008940c0` (sans les halos au sol qu'il fait aussi vivre : voir
/// `effects::Effects::age_foreground`) : une image de vie de la file, catégorie après
/// catégorie, dans l'ordre des réserves.
pub fn age_queue(m: &mut Match) {
    for (c, spec) in CATEGORIES.iter().enumerate() {
        for i in 0..spec.len {
            let Some(mut o) = m.queue.pools[c][i] else {
                continue;
            };
            event(m, spec.event, &o);
            o.timer += 1;
            let alive = spec.life.is_none_or(|limit| o.timer <= limit);
            step(m, &mut o, spec.motion);
            m.queue.pools[c][i] = alive.then_some(o);
        }
    }
}

/// L'événement d'une catégorie, avant que le compteur n'avance.
fn event(m: &mut Match, event: Event, o: &Overlay) {
    match event {
        Event::None => {}
        Event::ScoreSound => {
            if o.timer == 0 {
                match o.z as i32 {
                    0 => m.sounds.push(0x2f),
                    1 => m.sounds.push(0x30),
                    2 => m.sounds.push(0x31),
                    _ => {}
                }
            }
        }
        Event::Flash { at, tint, sound } => {
            if o.timer == at {
                if let Some(sound) = sound {
                    m.sounds.push(sound);
                }
                let flash = Effect {
                    angle: 80.0,
                    x: CENTER.0,
                    y: CENTER.1,
                    color: tint,
                    ..Effect::default()
                };
                m.fx.emit(0x15, FOREGROUND, flash);
            }
        }
    }
}

/// Un tirage `rand() % n` du générateur de la partie, en flottant.
fn draw(m: &mut Match, n: i32) -> f32 {
    m.rand_mod(n) as f32
}

/// Le mouvement d'une image.
fn step(m: &mut Match, o: &mut Overlay, motion: Motion) {
    match motion {
        Motion::Still => {}
        Motion::Score => {
            if o.angle != 0.0 {
                o.angle -= 30.0;
            }
            if o.params[0] == 1.0 {
                o.x -= 0.5;
            } else if o.params[0] == 0.0 {
                o.x += 0.5;
            }
        }
        Motion::Rise { fast, slow } => o.y += if o.timer < 7 { fast } else { slow },
        Motion::Sink => {
            if o.angle == 0.0 {
                o.y -= 0.1;
            } else {
                o.angle -= 30.0;
                o.y -= 30.0;
            }
        }
        Motion::Shiver => o.angle = draw(m, 10) - 5.0,
        Motion::Unwind => {
            if o.angle != 0.0 {
                o.angle -= 30.0;
            }
        }
        Motion::Fly { slow, ways } => {
            if let Some(&(sx, sy)) = usize::try_from(o.z as i32).ok().and_then(|v| ways.get(v)) {
                let pace = if o.timer < 0xb || 0xc9 <= o.timer {
                    20.0
                } else {
                    slow
                };
                o.x += sx * pace;
                o.y += sy * pace;
            }
        }
        Motion::Shoot => {
            let rad = math::DEG2RAD * o.angle;
            o.x = (math::cos(rad) * 100.0 + f64::from(o.x)) as f32;
            o.y = (math::sin(rad) * 100.0 + f64::from(o.y)) as f32;
        }
        Motion::Spark => {
            if 9 < o.timer {
                o.angle = draw(m, 0x1e) - 15.0;
            }
        }
        Motion::Flicker => o.angle = draw(m, 0x14) - 10.0,
        Motion::Wobble => o.angle += draw(m, 0x14) - 10.0,
    }
}

/// Le point d'entrée de la bannière de chaque sorte, du côté du joueur 1 ;
/// celle du joueur 0 entre à l'opposé, à `640 − x`.
const BANNER_START: [[f32; 2]; 9] = [
    [760.0, 330.0],
    [760.0, 330.0],
    [760.0, 330.0],
    [760.0, 330.0],
    [700.0, 30.0],
    [790.0, -20.0],
    [740.0, 30.0],
    [790.0, 0.0],
    [690.0, -20.0],
];

/// La bannière du coup spécial du joueur `j` : les coups `0x8c` et `0x96`
/// l'écrivent directement, compteur à 0 ; elle entre de son côté de l'écran.
pub fn banner(m: &mut Match, j: usize) {
    let [x, y] = BANNER_START[m.players[j].kind as usize - 1];
    m.banners[j] = Some(Overlay {
        x: if j == 0 { 640.0 - x } else { x },
        y,
        ..Overlay::default()
    });
}

/// La durée d'un éclair de bannière, qui décompte.
const BANNER_FLASH: i32 = 0x3c;

/// La première partie de `FUN_00478570` : les éclairs de bannière
/// (`FUN_00466b00` : ils décomptent et s'éteignent sous 1), puis les
/// bannières (`FUN_00465ea0`, puis `FUN_004669a0` ou `FUN_00466a50` qui les
/// font glisser).
pub fn age_banners(m: &mut Match) {
    for slot in &mut m.banner_flashes {
        if let Some(f) = slot {
            f.timer -= 1;
            if f.timer < 1 {
                *slot = None;
            }
        }
    }
    for j in 0..2 {
        let Some(mut b) = m.banners[j] else { continue };
        banner_life(m, j, b.timer);
        b.timer += 1;
        let alive = b.timer <= 0x31;
        let pace = if 6 <= b.timer && b.timer < 0x29 {
            0.5
        } else {
            50.0
        };
        b.x += if j == 0 { pace } else { -pace };
        m.banners[j] = alive.then_some(b);
    }
}

/// `FUN_00465ea0` : ce que sème la bannière du joueur `j` à son image `t`.
fn banner_life(m: &mut Match, j: usize, t: i32) {
    let p = &m.players[j];
    let (px, py, pz) = (p.x, p.y, p.z);
    if t < 0x1f {
        for _ in 0..6 {
            let angle = draw(m, 0x168);
            let speed = draw(m, 0x28) + 2.0;
            m.fx_emit_b(px, py - 40.0, pz, [1.0, 0.2, 0.05], speed, angle);
        }
    }
    let at = |angle: f32, timer: i32, color: [f32; 3]| Effect {
        angle,
        x: px,
        y: py - 40.0,
        z: pz,
        timer,
        color,
        ..Effect::default()
    };
    if t == 1 {
        for _ in 0..100 {
            let angle = draw(m, 0x168);
            let speed = draw(m, 0x1e) + 2.0;
            m.fx_emit_b(px, py, pz, [0.1, 0.5, 1.0], speed, angle);
        }
        if let Some(slot) = m.banner_flashes.iter_mut().find(|s| s.is_none()) {
            let angle = 1.0 / BANNER_FLASH as f32;
            *slot = Some(Overlay {
                angle,
                timer: BANNER_FLASH,
                params: [1.0; 3],
                ..Overlay::default()
            });
        }
        m.fx.emit(0x17, FOREGROUND, at(20.0, 0x14, [0.1, 0.3, 1.0]));
        for i in 0..3 {
            m.fx.emit(0x18, FOREGROUND, at(i as f32 * 120.0, 0, [0.4, 1.0, 0.4]));
        }
        for i in 0..6 {
            m.fx.emit(0x19, FOREGROUND, at(i as f32 * 60.0, 0, [0.3, 0.3, 1.0]));
        }
    }
    match t {
        0x12 => {
            m.fx.emit(0x1b, FOREGROUND, at(0.0, 0, [0.4, 0.4, 0.8]));
            m.fx.emit(0x15, FOREGROUND, at(30.0, 0, [0.4, 0.6, 1.0]));
        }
        0x14 => m.fx.emit(0x1b, FOREGROUND, at(0.0, 0, [0.2, 0.2, 0.6])),
        0x16 => m.fx.emit(0x1b, FOREGROUND, at(0.0, 0, [0.1, 0.1, 0.4])),
        _ => {}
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
    fn chaque_categorie_a_sa_reserve() {
        let mut q = Queue::new();
        for _ in 0..3 {
            q.push(0x6f, 0.0, 0.0, 0.0, 0.0, [0.0; 3]);
        }
        q.push(0x79, 1.0, 0.0, 0.0, 0.0, [1.0; 3]);
        assert_eq!(
            q.slots(0x6f).iter().flatten().count(),
            2,
            "deux places pour 0x6f"
        );
        assert_eq!(
            q.slots(0x65)[0].map(|o| o.timer),
            Some(1),
            "0x79 part de 1 dans la réserve des points"
        );
    }

    #[test]
    fn les_points_sonnent_a_leur_premiere_image() {
        let mut m = arena();
        m.queue.push(0x65, 580.0, 300.0, 2.0, 360.0, [1.0; 3]);
        age_queue(&mut m);
        let o = m.queue.slots(0x65)[0].unwrap();
        assert_eq!((o.x, o.angle, o.timer), (579.5, 330.0, 1));
        assert_eq!(m.sounds.flush(), vec![0x31]);
        age_queue(&mut m);
        assert!(m.sounds.flush().is_empty(), "une seule fois");
    }

    #[test]
    fn une_categorie_qui_tire_avance_le_generateur() {
        let mut m = arena();
        let mut twin = arena();
        m.queue.push(0x78, 0.0, 0.0, 0.0, 0.0, [0.0; 3]);
        age_queue(&mut m);
        twin.rand_mod(0x14);
        assert_eq!(m.rand_mod(1000), twin.rand_mod(1000));
    }

    #[test]
    fn la_banniere_seme_puis_s_en_va() {
        let mut m = arena();
        banner(&mut m, 0);
        let mut twin = arena();
        age_banners(&mut m);
        for _ in 0..12 {
            twin.rand_mod(2);
        }
        assert_eq!(
            m.rand_mod(1000),
            twin.rand_mod(1000),
            "douze tirages à l'image 0"
        );
        age_banners(&mut m);
        assert!(
            m.banner_flashes[0].is_some() && m.fx.used(0xce5c, 24),
            "l'éclair et l'effet 0x17 à l'image 1"
        );
        for _ in 0..0x30 {
            age_banners(&mut m);
        }
        assert!(m.banners[0].is_none());
    }
}
