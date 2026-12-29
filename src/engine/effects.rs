//! Les effets typés du match (éclats, souffles, étincelles…) : leurs
//! réserves, leur émission par les trois émetteurs du jeu, et leur vie,
//! avancée à la fin de chaque image par `FUN_0047be10`, `FUN_0047cf10` et
//! `FUN_0044f9b0` ; celle des effets de premier plan, par `FUN_00478570` au
//! début de l'image, même pendant un arrêt sur image.
//!
//! Chaque réserve est un tableau d'emplacements à un décalage fixe de
//! l'objet de match ; elle est partagée par plages, une par émetteur : le
//! joueur 0 (`fx_emit`, `FUN_0046b080`), le joueur 1 (`FUN_0046f410`), puis
//! la scène (`FUN_00473790` : le disque, les stages, les supers). Deux types
//! peuvent partager une réserve (`0x13`/`0x14`, `0x15`/`0x16`). Une émission
//! prend le premier emplacement libre de sa plage, et se perd si la plage est
//! pleine. Une dernière plage de quelques réserves tient les effets de
//! premier plan, que le jeu écrit directement (l'éclair des coups spéciaux,
//! celui du « GO ») et dessine après tout le reste. Chaque image, un
//! emplacement pris avance son compteur, se libère
//! au bout de sa vie, et certains bougent ; plusieurs effets de la scène
//! suivent le disque, et vivent autant que son état le permet.
//!
//! Le dessin ([`crate::effects_view`]) lit ces emplacements. Seule
//! l'occupation des étincelles (`0x13`/`0x14`) compte pour la partie : un
//! coup de jet n'y tire au hasard que si l'emplacement visé est libre.
//!
//! Seuls les types et les émetteurs du code porté sont décrits ; émettre un
//! autre type, ou par un autre émetteur, est une erreur de programmation.

use crate::engine::flaws::{Flaw, Flaws};
use std::ops::Range;

use crate::engine::disc::Disc;
use crate::engine::math;
use crate::rng::Rng;

/// L'émetteur de la scène, après ceux des deux joueurs.
pub const SCENE: usize = 2;

/// La plage des effets de premier plan, après la scène.
pub const FOREGROUND: usize = 3;

/// Un effet vivant. Les types 0 à 3 (emplacements étroits) n'ont ni angle
/// ni couleur, mais un drapeau `tag` (le sens).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Effect {
    pub tag: u8,
    /// `+4` : l'angle, en degrés.
    pub angle: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// `+0x14` : le compteur, parti de la valeur d'émission.
    pub timer: i32,
    /// `+0x18..+0x20` : la teinte.
    pub color: [f32; 3],
}

/// Ce qu'un effet fait de lui-même à chaque image, en plus de vieillir.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    Still,
    /// Glisse de `dx` sur le côté (à droite si `tag` vaut 0) et de `dy` en
    /// hauteur.
    Slide {
        dx: f32,
        dy: f32,
    },
    /// Avance de tant le long de son angle.
    Advance(f32),
    /// Avance le long de son angle de tant par image qui lui reste à vivre.
    Coast(f32),
    /// Recule de 4 le long de son angle.
    Recoil,
    /// Recule le long de son angle : de `negative` si l'angle est négatif,
    /// de `positive` sinon.
    RecoilBySign { negative: f32, positive: f32 },
    /// Avance le long de son angle de `speed − z·0,05` (la hauteur sert de
    /// frein), en tournant de 10° par image si `turning`.
    Burst {
        speed: f32,
        turning: bool,
    },
    /// Tourne de `step` degrés par image, dans le sens de son angle (positif
    /// ou nul, ou négatif).
    Spin(f32),
    /// Tourne de 4° par image, en s'éloignant de 180°.
    SpinFrom180,
    /// Tourne de `step` degrés par image.
    Turn(f32),
    /// Tourne au hasard de `[−10, 9]` degrés par image, sur le générateur
    /// de la partie.
    Jitter,
    /// Prend le cap du disque, et sa position tant que le compteur vaut 0.
    Trail,
    /// Tourne de 20° par image en s'éloignant de 0 (vers le bas s'il vaut
    /// 0), et suit le disque au sol.
    Orbit,
    /// Prend le cap et la position du disque.
    Ride,
    /// Prend la position du disque et tourne de `step` degrés par image, dans
    /// le sens de son angle.
    SpinOnDisc(f32),
    /// Avance sur le côté à la vitesse du disque.
    Drift,
    /// Prend la place du disque au sol, garde sa hauteur, et tourne de 5° par
    /// image.
    Whirl,
    /// Prend la position du disque et s'ouvre en éventail autour de son
    /// cap : à `±(120 − 3·compteur)°` pendant 30 images, puis à `±30°` ; les
    /// emplacements pairs d'un côté, les impairs de l'autre.
    Fan,
}

/// La vie d'un effet.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Life {
    /// Le compteur monte ; l'effet disparaît quand il dépasse la limite.
    Up(i32),
    /// Le compteur descend ; l'effet disparaît sous 1.
    Down,
    /// Le compteur monte ; l'effet disparaît quand le disque prend l'un de
    /// ces états.
    UntilDisc(&'static [i32]),
    /// Le compteur monte de `step` ; l'effet disparaît quand le disque quitte
    /// ces états.
    WhileDisc { states: &'static [i32], step: i32 },
    /// Le compteur monte ; l'effet disparaît quand le disque n'est plus
    /// téléguidé : `0x6f..0x74` par la sorte 2, `0x9d` par la sorte 8. Le jeu
    /// oublie `0x72..0x74`, ceux du joueur 1 ([`Flaw::RemoteRays`]).
    WhileRemote,
    /// Comme `UntilDisc`, mais un compteur qui atteint 1 revient à 0 : parti
    /// de 0, il y reste.
    HeldUntilDisc(&'static [i32]),
    /// Le compteur monte ; seul le coup qui a posé l'effet l'efface.
    Kept,
    /// Sa vie est celle d'un coup ([`crate::engine::kind6::shells`]) : rien
    /// n'avance ici.
    Elsewhere,
}

/// Les états du disque qui effacent les effets qui le suivent (dont le
/// repos `0`, les buts `4` et `5`, le disque tenu `6` et la parade `0x32`).
const GROUNDED: [i32; 7] = [0, 4, 5, 6, 0x14, 0x15, 0x32];

/// Une réserve : son décalage dans l'objet de match (son nom), sa taille,
/// la vie de ses effets et leur mouvement.
struct PoolSpec {
    offset: u32,
    len: usize,
    life: Life,
    motion: Motion,
}

const POOLS: [PoolSpec; 67] = [
    PoolSpec {
        offset: SKIDS,
        len: 60,
        life: Life::Up(0xb),
        motion: Motion::Slide { dx: 10.0, dy: 0.0 },
    },
    PoolSpec {
        offset: 0x6454,
        len: 4,
        life: Life::Up(0x14),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x64cc,
        len: 4,
        life: Life::Up(0x13),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x6544,
        len: 4,
        life: Life::Up(0x10),
        motion: Motion::Slide { dx: 6.0, dy: -4.0 },
    },
    PoolSpec {
        offset: 0x65bc,
        len: 12,
        life: Life::Up(0x15),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: THROW_TRAILS,
        len: 6,
        life: Life::HeldUntilDisc(&[0, 4, 5, 6, 0x14, 0x15, 0x32, 0x99]),
        motion: Motion::Trail,
    },
    PoolSpec {
        offset: 0x6844,
        len: 4,
        life: Life::Up(0xf),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x691c,
        len: 30,
        life: Life::Up(0xb),
        motion: Motion::Recoil,
    },
    PoolSpec {
        offset: 0x6d54,
        len: 60,
        life: Life::Up(10),
        motion: Motion::Burst {
            speed: 15.0,
            turning: true,
        },
    },
    PoolSpec {
        offset: 0x75c4,
        len: 60,
        life: Life::Up(10),
        motion: Motion::Burst {
            speed: 15.0,
            turning: false,
        },
    },
    PoolSpec {
        offset: 0x7e34,
        len: 90,
        life: Life::Up(0xc),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x8adc,
        len: 6,
        life: Life::Up(7),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x8c20,
        len: 60,
        life: Life::Up(0xe),
        motion: Motion::Spin(4.0),
    },
    PoolSpec {
        offset: 0x9490,
        len: 30,
        life: Life::Up(8),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x9a30,
        len: 12,
        life: Life::Up(8),
        motion: Motion::SpinFrom180,
    },
    PoolSpec {
        offset: 0x9be0,
        len: 30,
        life: Life::Up(0x19),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: SMOKES,
        len: 60,
        life: Life::Up(0x16),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xa888,
        len: 40,
        life: Life::Up(10),
        motion: Motion::Burst {
            speed: 25.0,
            turning: false,
        },
    },
    PoolSpec {
        offset: 0xaf90,
        len: 6,
        life: Life::Up(0x14),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: SPARKS,
        len: 90,
        life: Life::Up(0xb),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: HALOS,
        len: 100,
        life: Life::Up(0x11),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xce5c,
        len: 32,
        life: Life::Down,
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xd2dc,
        len: 6,
        life: Life::Up(0x1d),
        motion: Motion::Jitter,
    },
    PoolSpec {
        offset: 0xd3b4,
        len: 12,
        life: Life::Up(0x1d),
        motion: Motion::Turn(-4.0),
    },
    PoolSpec {
        offset: 0xd564,
        len: 60,
        life: Life::Up(0x1d),
        motion: Motion::Turn(-6.0),
    },
    PoolSpec {
        offset: 0xddd4,
        len: 6,
        life: Life::Up(0x11),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xdeac,
        len: 60,
        life: Life::Up(0x14),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xe9ec,
        len: 30,
        life: Life::Up(0x14),
        motion: Motion::Turn(20.0),
    },
    PoolSpec {
        offset: 0xee24,
        len: 4,
        life: Life::WhileDisc {
            states: &[0x6a, 0x6b, 0x6c, 0x6d, 0x81, 0x9c],
            step: 2,
        },
        motion: Motion::Orbit,
    },
    PoolSpec {
        offset: 0xeeb4,
        len: 30,
        life: Life::Up(0x1d),
        motion: Motion::Turn(-10.0),
    },
    PoolSpec {
        offset: 0xf2ec,
        len: 4,
        life: Life::Up(5),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xf37c,
        len: 4,
        life: Life::UntilDisc(&[0, 4, 5, 6, 0x14, 0x15, 0x32, 0x6e]),
        motion: Motion::Ride,
    },
    PoolSpec {
        offset: 0xf40c,
        len: 12,
        life: Life::Up(0x13),
        motion: Motion::Spin(16.0),
    },
    PoolSpec {
        offset: 0xf5bc,
        len: 12,
        life: Life::WhileRemote,
        motion: Motion::Spin(12.0),
    },
    PoolSpec {
        offset: 0xf76c,
        len: 40,
        life: Life::Up(0x13),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xfd0c,
        len: 9,
        life: Life::WhileDisc {
            states: &[0x78],
            step: 1,
        },
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0xfe50,
        len: 9,
        life: Life::Up(0xb),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: CRATERS,
        len: 9,
        life: Life::Up(0x3f),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x100d8,
        len: 2,
        life: Life::Up(9),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x10120,
        len: 2,
        life: Life::UntilDisc(&GROUNDED),
        motion: Motion::SpinOnDisc(8.0),
    },
    PoolSpec {
        offset: 0x10168,
        len: 30,
        life: Life::Up(10),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x105a0,
        len: 60,
        life: Life::Up(0xd),
        motion: Motion::RecoilBySign {
            negative: 6.0,
            positive: 2.0,
        },
    },
    PoolSpec {
        offset: 0x10e10,
        len: 60,
        life: Life::Up(0x27),
        motion: Motion::Spin(0.5),
    },
    PoolSpec {
        offset: POWER_AURAS,
        len: 6,
        life: Life::Down,
        motion: Motion::Spin(4.0),
    },
    PoolSpec {
        offset: 0x11758,
        len: 6,
        life: Life::Up(0x13),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x11830,
        len: 30,
        life: Life::Up(9),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x11c68,
        len: 30,
        life: Life::Up(0xf),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: BEAMS,
        len: 7,
        life: Life::Up(0x27),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x1219c,
        len: 7,
        life: Life::Up(0x22),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x12298,
        len: 12,
        life: Life::Up(10),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: CAMP_SEALS,
        len: 5,
        life: Life::Kept,
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x124fc,
        len: 5,
        life: Life::Kept,
        motion: Motion::Turn(-4.8),
    },
    PoolSpec {
        offset: 0x125b0,
        len: 5,
        life: Life::Kept,
        motion: Motion::Turn(0.4),
    },
    PoolSpec {
        offset: 0x12664,
        len: 5,
        life: Life::Kept,
        motion: Motion::Turn(-0.4),
    },
    PoolSpec {
        offset: 0x12718,
        len: 5,
        life: Life::Kept,
        motion: Motion::Turn(4.8),
    },
    PoolSpec {
        offset: SHELLS,
        len: 21,
        life: Life::Elsewhere,
        motion: Motion::Still,
    },
    PoolSpec {
        offset: BLASTS,
        len: 21,
        life: Life::Elsewhere,
        motion: Motion::Still,
    },
    PoolSpec {
        offset: MISSILE_BURSTS,
        len: 70,
        life: Life::Up(0x3f),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: SIGHTS,
        len: 2,
        life: Life::Elsewhere,
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x137d4,
        len: 60,
        life: Life::Up(9),
        motion: Motion::Advance(10.0),
    },
    PoolSpec {
        offset: 0x14044,
        len: 60,
        life: Life::Up(0xb),
        motion: Motion::Advance(10.0),
    },
    PoolSpec {
        offset: 0x148b4,
        len: 10,
        life: Life::UntilDisc(&GROUNDED),
        motion: Motion::Fan,
    },
    PoolSpec {
        offset: 0x14a1c,
        len: 2,
        life: Life::UntilDisc(&GROUNDED),
        motion: Motion::SpinOnDisc(12.0),
    },
    PoolSpec {
        offset: 0x14a64,
        len: 10,
        life: Life::Up(0x3f),
        motion: Motion::Still,
    },
    PoolSpec {
        offset: 0x14bcc,
        len: 24,
        life: Life::Down,
        motion: Motion::Coast(0.3),
    },
    PoolSpec {
        offset: 0x14f2c,
        len: 8,
        life: Life::WhileDisc {
            states: &[0x92],
            step: 1,
        },
        motion: Motion::Drift,
    },
    PoolSpec {
        offset: 0x1504c,
        len: 2,
        life: Life::WhileDisc {
            states: &[0x93],
            step: 1,
        },
        motion: Motion::Whirl,
    },
];

/// La réserve des étincelles (types `0x13` et `0x14`).
pub const SPARKS: u32 = 0xb0d4;

/// La réserve des traînées de lancer (type 5), dont la scène tient les
/// emplacements 4 et 5.
pub const THROW_TRAILS: u32 = 0x676c;

/// La réserve de l'aura de la sorte 4 sous tension (type `0x2d`), qui suit
/// son joueur.
pub const POWER_AURAS: u32 = 0x11680;

/// La réserve des cratères (type `0x27`), qui crachent de la fumée
/// ([`crate::engine::Match::age_effects`]).
pub const CRATERS: u32 = 0xff94;

/// La réserve des halos (types `0x15` et `0x16`).
pub const HALOS: u32 = 0xc04c;

/// Les places de la réserve des halos écrites directement par la sorte 6 sous
/// tension, et dessinées au sol, sous les joueurs.
pub const FLOOR_HALOS: Range<usize> = 80..100;

/// La réserve de la fumée (type `0x10`). Seuls les missiles de la sorte 6
/// prennent ses vingt dernières places, hors des plages des joueurs : rien ne
/// les fait vieillir ([`LIVES`]) ni ne les dessine, et une fois prises, elles
/// le restent tout le match.
pub const SMOKES: u32 = 0xa018;

/// La réserve des éclats de missile (type `0x3b`), que les missiles de la
/// sorte 6 prennent en entier.
pub const MISSILE_BURSTS: u32 = 0x12db4;

/// La réserve des rayons de la sorte 6 (type `0x31`), qui glissent vers le
/// milieu du court ([`crate::engine::Match::age_effects`]).
pub const BEAMS: u32 = 0x120a0;

/// La réserve du sceau que la sorte 6 sous tension pose sur son camp (type
/// `0x34`).
pub const CAMP_SEALS: u32 = 0x12448;

/// Les réserves des obus de la sorte 6 (type `0x39`), de leurs explosions
/// (`0x3a`) et de sa mire (`0x3c`), dont la vie est dans
/// [`crate::engine::kind6::shells`].
pub const SHELLS: u32 = 0x127cc;
pub const BLASTS: u32 = 0x12ac0;
pub const SIGHTS: u32 = 0x1378c;

/// La réserve des dérapages du disque (type 0, emplacements étroits).
pub const SKIDS: u32 = 0x5fa4;

/// Les deux moitiés de la plage de la scène dans les dérapages : celle d'un
/// dérapage émis avec un angle nul, dessinée derrière le disque, puis celle
/// des autres, dessinée devant.
pub const SCENE_SKIDS: [Range<usize>; 2] = [40..50, 50..60];

/// L'ordre de vie des effets de chaque émetteur, en fin d'image : ceux du
/// joueur 0 (`FUN_0047be10`), du joueur 1 (`FUN_0047cf10`), puis de la scène
/// (`FUN_0044f9b0`). Ce qu'un effet pose au passage peut donc vieillir dès
/// cette image, ou attendre la suivante. Les éclats de l'émetteur viennent
/// ensuite ([`Effects::age_shards`]).
#[rustfmt::skip]
pub const LIVES: [&[(u32, Range<usize>)]; 3] = [
    &[
        (0x6454, 0..2), (0x9490, 0..10), (0x6844, 0..2), (0x64cc, 0..2), (0x6544, 0..2), (0x691c, 0..10), (0x8adc, 0..3), (0x7e34, 0..30), (0x6d54, 0..20), (0x75c4, 0..20),
        (0x8c20, 0..20), (0x9a30, 0..4), (0x9be0, 0..10), (SMOKES, 0..20), (0xa888, 0..20), (0xaf90, 0..3), (SPARKS, 0..30), (HALOS, 0..30), (0xce5c, 0..8),
        (0xd564, 0..10), (0xdeac, 0..20), (0xe9ec, 0..10), (0xeeb4, 0..10), (0xf40c, 0..4), (0xfe50, 0..3), (CRATERS, 0..3), (0xf76c, 0..10), (0x10168, 0..10),
        (0x105a0, 0..20), (0x10e10, 0..20), (POWER_AURAS, 0..2), (0x11758, 0..2), (BEAMS, 0..3), (0x1219c, 0..3), (0x12298, 0..5), (CAMP_SEALS, 0..2), (0x124fc, 0..2),
        (0x125b0, 0..2), (0x12664, 0..2), (0x12718, 0..2), (SHELLS, 0..10), (BLASTS, 0..10), (MISSILE_BURSTS, 0..30), (SIGHTS, 0..1), (0x137d4, 0..10), (0x14044, 0..20),
        (0x14a64, 0..2), (0x14bcc, 0..8), (0x14f2c, 0..2),
    ],
    &[
        (0x6454, 2..4), (0x9490, 10..20), (0x6844, 2..4), (0x64cc, 2..4), (0x6544, 2..4), (0x691c, 10..20), (0x8adc, 3..6), (0x7e34, 30..60), (0x6d54, 20..40),
        (0x75c4, 20..40), (0x8c20, 20..40), (0x9a30, 4..8), (0x9be0, 10..20), (SMOKES, 20..40), (0xa888, 20..40), (0xaf90, 3..6), (SPARKS, 30..60), (HALOS, 30..60),
        (0xce5c, 8..16), (0xd564, 10..20), (0xdeac, 20..40), (0xe9ec, 10..20), (0xeeb4, 10..20), (0xf40c, 4..8), (0xf76c, 10..20), (0xfe50, 3..6), (CRATERS, 3..6),
        (0x10168, 10..20), (0x105a0, 20..40), (0x10e10, 20..40), (POWER_AURAS, 2..4), (0x11758, 2..4), (BEAMS, 3..6), (0x1219c, 3..6), (0x12298, 5..10), (CAMP_SEALS, 2..4),
        (0x124fc, 2..4), (0x125b0, 2..4), (0x12664, 2..4), (0x12718, 2..4), (SHELLS, 10..20), (BLASTS, 10..20), (MISSILE_BURSTS, 30..60), (SIGHTS, 1..2), (0x137d4, 10..20),
        (0x14044, 20..40), (0x14a64, 2..4), (0x14bcc, 8..16), (0x14f2c, 2..4),
    ],
    &[
        (SKIDS, 40..60), (0x65bc, 8..12), (THROW_TRAILS, 4..6), (0x691c, 20..30), (0x6d54, 40..60), (0x75c4, 40..60), (0x7e34, 60..90), (0x8c20, 40..60), (0x9490, 20..30),
        (0x9a30, 8..12), (0x9be0, 20..30), (SPARKS, 60..90), (HALOS, 60..70), (0xce5c, 16..24), (0xd564, 20..60), (0xdeac, 40..60), (0xe9ec, 20..30), (0xee24, 0..4),
        (0xf2ec, 2..4), (0xf37c, 2..4), (0xf5bc, 8..12), (0xf76c, 20..40), (0xfd0c, 6..9), (CRATERS, 6..9), (0x100d8, 1..2), (0x10120, 1..2), (0x10168, 20..30),
        (0x105a0, 40..60), (0x11758, 4..6), (0x11830, 20..30), (0x11c68, 10..30), (0x137d4, 20..60), (0x14044, 40..60), (0x148b4, 4..10), (0x14a1c, 0..2), (0x14a64, 4..10),
        (0x14bcc, 16..24), (0x14f2c, 4..8), (0x1504c, 0..2),
    ],
];

/// Un type : sa réserve, et la plage de chaque émetteur (joueur 0, joueur 1,
/// scène) et du premier plan ; `None` pour une plage qu'aucun code porté
/// n'écrit.
struct KindSpec {
    kind: u8,
    pool: u32,
    ranges: [Option<Range<usize>>; 4],
}

const fn players(
    p0: Range<usize>,
    p1: Range<usize>,
    scene: Option<Range<usize>>,
) -> [Option<Range<usize>>; 4] {
    [Some(p0), Some(p1), scene, None]
}

const fn scene(range: Range<usize>) -> [Option<Range<usize>>; 4] {
    [None, None, Some(range), None]
}

const fn foreground(range: Range<usize>) -> [Option<Range<usize>>; 4] {
    [None, None, None, Some(range)]
}

const KINDS: [KindSpec; 68] = [
    KindSpec {
        kind: 1,
        pool: 0x6454,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 2,
        pool: 0x64cc,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 3,
        pool: 0x6544,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 4,
        pool: 0x65bc,
        ranges: scene(8..12),
    },
    KindSpec {
        kind: 5,
        pool: THROW_TRAILS,
        ranges: scene(4..6),
    },
    KindSpec {
        kind: 6,
        pool: 0x6844,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 7,
        pool: 0x691c,
        ranges: players(0..10, 10..20, Some(20..30)),
    },
    KindSpec {
        kind: 8,
        pool: 0x6d54,
        ranges: players(0..20, 20..40, Some(40..60)),
    },
    KindSpec {
        kind: 9,
        pool: 0x75c4,
        ranges: players(0..20, 20..40, Some(40..60)),
    },
    KindSpec {
        kind: 0xa,
        pool: 0x7e34,
        ranges: players(0..30, 30..60, Some(60..90)),
    },
    KindSpec {
        kind: 0xb,
        pool: 0x8adc,
        ranges: players(0..3, 3..6, None),
    },
    KindSpec {
        kind: 0xc,
        pool: 0x8c20,
        ranges: players(0..20, 20..40, Some(40..60)),
    },
    KindSpec {
        kind: 0xd,
        pool: 0x9490,
        ranges: players(0..10, 10..20, None),
    },
    KindSpec {
        kind: 0xe,
        pool: 0x9a30,
        ranges: players(0..4, 4..8, Some(8..12)),
    },
    KindSpec {
        kind: 0xf,
        pool: 0x9be0,
        ranges: players(0..10, 10..20, Some(20..30)),
    },
    KindSpec {
        kind: 0x10,
        pool: SMOKES,
        ranges: players(0..20, 20..40, None),
    },
    KindSpec {
        kind: 0x11,
        pool: 0xa888,
        ranges: players(0..20, 20..40, None),
    },
    KindSpec {
        kind: 0x12,
        pool: 0xaf90,
        ranges: players(0..3, 3..6, None),
    },
    KindSpec {
        kind: 0x13,
        pool: SPARKS,
        ranges: players(0..15, 30..45, Some(60..90)),
    },
    KindSpec {
        kind: 0x14,
        pool: SPARKS,
        ranges: players(15..30, 45..60, None),
    },
    KindSpec {
        kind: 0x15,
        pool: HALOS,
        ranges: [Some(0..15), Some(30..45), Some(60..70), Some(70..80)],
    },
    KindSpec {
        kind: 0x16,
        pool: HALOS,
        ranges: players(15..30, 45..60, None),
    },
    KindSpec {
        kind: 0x17,
        pool: 0xce5c,
        ranges: [Some(0..8), Some(8..16), Some(16..24), Some(24..32)],
    },
    KindSpec {
        kind: 0x18,
        pool: 0xd2dc,
        ranges: foreground(0..6),
    },
    KindSpec {
        kind: 0x19,
        pool: 0xd3b4,
        ranges: foreground(0..12),
    },
    KindSpec {
        kind: 0x1a,
        pool: 0xd564,
        ranges: players(0..10, 10..20, Some(20..60)),
    },
    KindSpec {
        kind: 0x1b,
        pool: 0xddd4,
        ranges: foreground(0..6),
    },
    KindSpec {
        kind: 0x1c,
        pool: 0xdeac,
        ranges: players(0..20, 20..40, Some(40..60)),
    },
    KindSpec {
        kind: 0x1d,
        pool: 0xe9ec,
        ranges: players(0..10, 10..20, Some(20..30)),
    },
    KindSpec {
        kind: 0x1e,
        pool: 0xee24,
        ranges: scene(0..4),
    },
    KindSpec {
        kind: 0x1f,
        pool: 0xeeb4,
        ranges: players(0..10, 10..20, None),
    },
    KindSpec {
        kind: 0x20,
        pool: 0xf2ec,
        ranges: scene(2..4),
    },
    KindSpec {
        kind: 0x21,
        pool: 0xf37c,
        ranges: scene(2..4),
    },
    KindSpec {
        kind: 0x22,
        pool: 0xf40c,
        ranges: players(0..4, 4..8, None),
    },
    KindSpec {
        kind: 0x23,
        pool: 0xf5bc,
        ranges: scene(8..12),
    },
    KindSpec {
        kind: 0x24,
        pool: 0xf76c,
        ranges: players(0..10, 10..20, Some(20..40)),
    },
    KindSpec {
        kind: 0x25,
        pool: 0xfd0c,
        ranges: scene(6..9),
    },
    KindSpec {
        kind: 0x26,
        pool: 0xfe50,
        ranges: players(0..3, 3..6, None),
    },
    KindSpec {
        kind: 0x27,
        pool: CRATERS,
        ranges: scene(6..9),
    },
    KindSpec {
        kind: 0x28,
        pool: 0x100d8,
        ranges: scene(1..2),
    },
    KindSpec {
        kind: 0x29,
        pool: 0x10120,
        ranges: scene(1..2),
    },
    KindSpec {
        kind: 0x2a,
        pool: 0x10168,
        ranges: players(0..10, 10..20, Some(20..30)),
    },
    KindSpec {
        kind: 0x2b,
        pool: 0x105a0,
        ranges: players(0..20, 20..40, Some(40..60)),
    },
    KindSpec {
        kind: 0x2c,
        pool: 0x10e10,
        ranges: players(0..20, 20..40, None),
    },
    KindSpec {
        kind: 0x2d,
        pool: POWER_AURAS,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 0x2e,
        pool: 0x11758,
        ranges: players(0..2, 2..4, Some(4..6)),
    },
    KindSpec {
        kind: 0x2f,
        pool: 0x11830,
        ranges: scene(20..30),
    },
    KindSpec {
        kind: 0x30,
        pool: 0x11c68,
        ranges: scene(10..30),
    },
    KindSpec {
        kind: 0x31,
        pool: BEAMS,
        ranges: players(0..3, 3..6, None),
    },
    KindSpec {
        kind: 0x32,
        pool: 0x1219c,
        ranges: players(0..3, 3..6, None),
    },
    KindSpec {
        kind: 0x33,
        pool: 0x12298,
        ranges: players(0..5, 5..10, None),
    },
    KindSpec {
        kind: 0x34,
        pool: CAMP_SEALS,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 0x35,
        pool: 0x124fc,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 0x36,
        pool: 0x125b0,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 0x37,
        pool: 0x12664,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 0x38,
        pool: 0x12718,
        ranges: players(0..2, 2..4, None),
    },
    KindSpec {
        kind: 0x39,
        pool: SHELLS,
        ranges: players(0..10, 10..20, None),
    },
    KindSpec {
        kind: 0x3a,
        pool: BLASTS,
        ranges: players(0..10, 10..20, None),
    },
    KindSpec {
        kind: 0x3b,
        pool: MISSILE_BURSTS,
        ranges: players(0..30, 30..60, None),
    },
    KindSpec {
        kind: 0x3c,
        pool: SIGHTS,
        ranges: players(0..1, 1..2, None),
    },
    KindSpec {
        kind: 0x3d,
        pool: 0x137d4,
        ranges: scene(20..60),
    },
    KindSpec {
        kind: 0x3e,
        pool: 0x14044,
        ranges: players(0..20, 20..40, Some(40..60)),
    },
    KindSpec {
        kind: 0x3f,
        pool: 0x148b4,
        ranges: scene(4..10),
    },
    KindSpec {
        kind: 0x40,
        pool: 0x14a1c,
        ranges: scene(0..2),
    },
    KindSpec {
        kind: 0x41,
        pool: 0x14a64,
        ranges: scene(4..10),
    },
    KindSpec {
        kind: 0x42,
        pool: 0x14bcc,
        ranges: players(0..8, 8..16, Some(16..24)),
    },
    KindSpec {
        kind: 0x43,
        pool: 0x14f2c,
        ranges: scene(4..8),
    },
    KindSpec {
        kind: 0x44,
        pool: 0x1504c,
        ranges: scene(0..2),
    },
];

/// La réserve et la plage du type `kind` pour l'émetteur `emitter` (0 et 1
/// les joueurs, [`SCENE`] la scène, [`FOREGROUND`] le premier plan).
pub fn range_of(kind: u8, emitter: usize) -> (u32, Range<usize>) {
    let k = KINDS
        .iter()
        .find(|k| k.kind == kind)
        .unwrap_or_else(|| panic!("effet {kind:#x} : aucun code porté ne l'émet"));
    let range = k.ranges[emitter].clone().unwrap_or_else(|| {
        panic!("effet {kind:#x} : aucun code porté ne l'émet par l'émetteur {emitter}")
    });
    (k.pool, range)
}

/// La plage de chaque émetteur dans la réserve des éclats.
const SHARD_RANGES: [Range<usize>; 3] = [0..50, 50..100, 100..150];

/// Un éclat (`+0x1fbdc`, 150 places de `0x34` octets, émis par
/// `FUN_00478190` ou écrit directement par les coups) : un morceau qui
/// tourne sur lui-même en volant, retombe (gravité 0,5) et disparaît sous
/// le sol (`FUN_0045f390`, `FUN_0045f3f0`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shard {
    pub timer: i32,
    /// En degrés ; il tourne de `spin` par image, dans le sens de son signe.
    pub angle: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub spin: f32,
    pub color: [f32; 3],
}

impl Shard {
    /// Une image : le compteur avance, l'éclat s'efface s'il est passé sous
    /// le sol, puis il bouge.
    fn age(&mut self) -> bool {
        self.timer += 1;
        let alive = self.z <= 0.0;
        self.angle += if self.angle < 0.0 {
            -self.spin
        } else {
            self.spin
        };
        self.x += self.vx;
        self.y += self.vy;
        self.z += self.vz;
        self.vz += 0.5;
        alive
    }
}

/// Les réserves d'effets du match.
#[derive(Clone, Debug, PartialEq)]
pub struct Effects {
    pools: Vec<Vec<Option<Effect>>>,
    /// Le compteur de chaque place à sa dernière libération : le jeu ne
    /// l'efface pas, et l'effet `0x26` du joueur 1 en lit un.
    spent: Vec<Vec<i32>>,
    shards: Vec<Option<Shard>>,
}

impl Default for Effects {
    fn default() -> Effects {
        Effects::new()
    }
}

impl Effects {
    pub fn new() -> Effects {
        Effects {
            pools: POOLS.iter().map(|p| vec![None; p.len]).collect(),
            spent: POOLS.iter().map(|p| vec![0; p.len]).collect(),
            shards: vec![None; 150],
        }
    }

    /// Toutes les réserves : leur décalage dans l'objet du jeu et leurs places.
    pub fn pools(&self) -> impl Iterator<Item = (u32, &[Option<Effect>])> {
        POOLS.iter().zip(&self.pools).map(|(spec, slots)| (spec.offset, slots.as_slice()))
    }

    fn index(pool: u32) -> usize {
        POOLS
            .iter()
            .position(|p| p.offset == pool)
            .unwrap_or_else(|| panic!("réserve {pool:#x} inconnue"))
    }

    /// Les emplacements d'une réserve.
    pub fn slots(&self, pool: u32) -> &[Option<Effect>] {
        &self.pools[Self::index(pool)]
    }

    /// Le compteur d'une place, libre ou non.
    pub fn timer(&self, pool: u32, slot: usize) -> i32 {
        let index = Self::index(pool);
        self.pools[index][slot].map_or(self.spent[index][slot], |e| e.timer)
    }

    /// Reste-t-il une place pour le type `kind` dans la plage de l'émetteur
    /// `emitter` ? (les coups qui écrivent directement dans une réserve, et
    /// ne tirent au hasard qu'après avoir trouvé une place)
    pub fn has_room(&self, kind: u8, emitter: usize) -> bool {
        let (pool, range) = range_of(kind, emitter);
        self.slots(pool)[range].iter().any(Option::is_none)
    }

    /// Les effets vivants du type `kind` dans la plage de l'émetteur
    /// `emitter`, à retoucher (les coups qui déplacent ou recolorent leurs
    /// effets en cours de route).
    pub fn each_mut(&mut self, kind: u8, emitter: usize) -> impl Iterator<Item = &mut Effect> {
        let (pool, range) = range_of(kind, emitter);
        self.pools[Self::index(pool)][range].iter_mut().flatten()
    }

    /// Efface les effets du type `kind` de la plage de l'émetteur `emitter`.
    pub fn clear(&mut self, kind: u8, emitter: usize) {
        let (pool, range) = range_of(kind, emitter);
        self.pools[Self::index(pool)][range].fill(None);
    }

    /// Efface le premier effet vivant du type `kind` dans la plage de
    /// l'émetteur `emitter`, s'il y en a un.
    pub fn remove_first(&mut self, kind: u8, emitter: usize) {
        let (pool, range) = range_of(kind, emitter);
        if let Some(slot) = self.pools[Self::index(pool)][range]
            .iter_mut()
            .find(|e| e.is_some())
        {
            *slot = None;
        }
    }

    /// Reste-t-il une place pour un éclat dans la plage de l'émetteur ?
    /// (les coups qui écrivent directement dans la réserve, et ne tirent au
    /// hasard qu'après avoir trouvé une place)
    pub fn has_shard_room(&self, emitter: usize) -> bool {
        self.shards[SHARD_RANGES[emitter].clone()]
            .iter()
            .any(Option::is_none)
    }

    /// Un éclat de l'émetteur, à la première place libre de sa plage ; rien
    /// si elle est pleine.
    pub fn emit_shard(&mut self, emitter: usize, shard: Shard) {
        let range = SHARD_RANGES[emitter].clone();
        if let Some(slot) = self.shards[range].iter_mut().find(|s| s.is_none()) {
            *slot = Some(shard);
        }
    }

    /// Toute la réserve des éclats.
    pub fn shard_slots(&self) -> &[Option<Shard>] {
        &self.shards
    }

    /// Les éclats vivants de l'émetteur.
    pub fn shards(&self, emitter: usize) -> impl Iterator<Item = &Shard> {
        self.shards[SHARD_RANGES[emitter].clone()].iter().flatten()
    }

    /// L'emplacement `slot` de la réserve est-il pris ?
    pub fn used(&self, pool: u32, slot: usize) -> bool {
        self.slots(pool)[slot].is_some()
    }

    /// Le premier emplacement libre de `range` dans la réserve (les coups qui
    /// écrivent dans une plage qui n'est celle d'aucun type).
    pub fn free_slot(&self, pool: u32, mut range: Range<usize>) -> Option<usize> {
        range.find(|&slot| self.slots(pool)[slot].is_none())
    }

    /// L'emplacement `slot` de la réserve, à retoucher ou à effacer.
    pub fn slot_mut(&mut self, pool: u32, slot: usize) -> &mut Option<Effect> {
        &mut self.pools[Self::index(pool)][slot]
    }

    /// Pose un effet à un emplacement donné (les coups qui écrivent
    /// directement dans une réserve).
    pub fn place(&mut self, pool: u32, slot: usize, effect: Effect) {
        self.pools[Self::index(pool)][slot] = Some(effect);
    }

    /// Pose le compteur de l'emplacement `slot` de la réserve, s'il est pris
    /// (les stages qui écrivent directement dans une réserve).
    pub fn set_timer(&mut self, pool: u32, slot: usize, timer: i32) {
        if let Some(effect) = &mut self.pools[Self::index(pool)][slot] {
            effect.timer = timer;
        }
    }

    /// Émet un effet du type `kind` par l'émetteur `emitter` : le premier
    /// emplacement libre de sa plage, rien si elle est pleine.
    pub fn emit(&mut self, kind: u8, emitter: usize, effect: Effect) {
        let (pool, range) = range_of(kind, emitter);
        self.fill(pool, range, effect);
    }

    /// Émet un dérapage du disque par la scène, devant le disque si
    /// `front`, derrière sinon.
    pub fn emit_skid(&mut self, front: bool, effect: Effect) {
        self.fill(SKIDS, SCENE_SKIDS[usize::from(front)].clone(), effect);
    }

    fn fill(&mut self, pool: u32, range: Range<usize>, effect: Effect) {
        let slots = &mut self.pools[Self::index(pool)];
        if let Some(slot) = slots[range].iter_mut().find(|s| s.is_none()) {
            *slot = Some(effect);
        }
    }

    /// Une image de vie des places `slots` d'une réserve : chaque effet avance
    /// son compteur, se libère au bout de sa vie, puis bouge ; certains
    /// suivent le disque.
    pub fn age(&mut self, pool: u32, slots: Range<usize>, disc: &Disc, rng: &mut Rng, flaws: Flaws) {
        let index = Self::index(pool);
        let spec = &POOLS[index];
        for i in slots {
            let slot = &mut self.pools[index][i];
            let Some(e) = slot else { continue };
            let alive = live(e, spec.life, disc.state, flaws);
            let mut moved = *e;
            step(&mut moved, i, spec.motion, disc, rng);
            self.spent[index][i] = moved.timer;
            *slot = alive.then_some(moved);
        }
    }

    /// Une image de vie des éclats de l'émetteur.
    pub fn age_shards(&mut self, emitter: usize) {
        for slot in &mut self.shards[SHARD_RANGES[emitter].clone()] {
            if slot.as_mut().is_some_and(|s| !s.age()) {
                *slot = None;
            }
        }
    }

    /// Une image de vie des effets de premier plan, puis des halos au sol
    /// (`FUN_008940c0`), même à l'arrêt sur image.
    pub fn age_foreground(&mut self, disc: &Disc, rng: &mut Rng, flaws: Flaws) {
        for kind in &KINDS {
            if let Some(slots) = &kind.ranges[FOREGROUND] {
                self.age(kind.pool, slots.clone(), disc, rng, flaws);
            }
        }
        self.age(HALOS, FLOOR_HALOS, disc, rng, flaws);
    }
}

/// Une image de vie : avance le compteur, et dit si l'effet reste.
fn live(e: &mut Effect, life: Life, disc_state: i32, flaws: Flaws) -> bool {
    match life {
        Life::Up(limit) => {
            e.timer += 1;
            e.timer <= limit
        }
        Life::Down => {
            e.timer -= 1;
            1 <= e.timer
        }
        Life::UntilDisc(states) => {
            e.timer += 1;
            !states.contains(&disc_state)
        }
        Life::WhileRemote => {
            e.timer += 1;
            match disc_state {
                0x6f..=0x71 | 0x9d => true,
                0x72..=0x74 => !flaws.has(Flaw::RemoteRays),
                _ => false,
            }
        }
        Life::WhileDisc { states, step } => {
            e.timer += step;
            states.contains(&disc_state)
        }
        Life::Kept => {
            e.timer += 1;
            true
        }
        Life::Elsewhere => true,
        Life::HeldUntilDisc(states) => {
            e.timer += 1;
            if e.timer == 1 {
                e.timer = 0;
            }
            !states.contains(&disc_state)
        }
    }
}

/// Le cap du disque : l'angle de sa position vers celle de l'image suivante.
fn heading(d: &Disc) -> f32 {
    math::angle_to(d.x, d.y, d.x + d.vx, d.y + d.vy)
}

/// L'effet avancé de `pace` le long de son angle.
fn push(e: &mut Effect, pace: f64) {
    let rad = math::DEG2RAD * e.angle;
    e.x = (math::cos(rad) * pace + f64::from(e.x)) as f32;
    e.y = (math::sin(rad) * pace + f64::from(e.y)) as f32;
}

/// Le mouvement d'une image de l'effet de l'emplacement `slot`.
fn step(e: &mut Effect, slot: usize, motion: Motion, disc: &Disc, rng: &mut Rng) {
    let rad = math::DEG2RAD * e.angle;
    match motion {
        Motion::Still => {}
        Motion::Slide { dx, dy } => {
            e.x += if e.tag == 0 { dx } else { -dx };
            e.y += dy;
        }
        Motion::Advance(pace) => push(e, f64::from(pace)),
        Motion::Coast(pace) => push(e, f64::from(e.timer as f32 * pace)),
        Motion::Recoil => {
            e.x = (f64::from(e.x) - math::cos(rad) * 4.0) as f32;
            e.y = (f64::from(e.y) - math::sin(rad) * 4.0) as f32;
        }
        Motion::RecoilBySign { negative, positive } => {
            let back = f64::from(if e.angle < 0.0 { negative } else { positive });
            e.x = (f64::from(e.x) - math::cos(rad) * back) as f32;
            e.y = (f64::from(e.y) - math::sin(rad) * back) as f32;
        }
        Motion::Burst { speed, turning } => {
            let pace = f64::from(speed) - f64::from(e.z) * f64::from(0.05_f32);
            e.x = (pace * math::cos(rad) + f64::from(e.x)) as f32;
            e.y = (pace * math::sin(rad) + f64::from(e.y)) as f32;
            if turning {
                e.angle += 10.0;
            }
        }
        Motion::Spin(step) => e.angle += if 0.0 <= e.angle { step } else { -step },
        Motion::SpinFrom180 => e.angle += if 180.0 <= e.angle { 4.0 } else { -4.0 },
        Motion::Turn(step) => e.angle += step,
        Motion::Jitter => e.angle += (i32::from(rng.next_u15()) % 0x14) as f32 - 10.0,
        Motion::Trail => {
            e.angle = heading(disc);
            if e.timer == 0 {
                (e.x, e.y, e.z) = (disc.x, disc.y, disc.z);
            }
        }
        Motion::Orbit => {
            e.angle += if 0.0 < e.angle { 20.0 } else { -20.0 };
            (e.x, e.y) = (disc.x, disc.y);
        }
        Motion::Ride => {
            e.angle = heading(disc);
            (e.x, e.y, e.z) = (disc.x, disc.y, disc.z);
        }
        Motion::SpinOnDisc(step) => {
            (e.x, e.y, e.z) = (disc.x, disc.y, disc.z);
            e.angle += if e.angle < 0.0 { -step } else { step };
        }
        Motion::Drift => e.x += disc.vx,
        Motion::Whirl => {
            (e.x, e.y) = (disc.x, disc.y);
            e.angle += 5.0;
        }
        Motion::Fan => {
            (e.x, e.y, e.z) = (disc.x, disc.y, disc.z);
            let spread = if e.timer < 0x1f {
                120.0 - (e.timer * 3) as f32
            } else {
                30.0
            };
            e.angle = if slot.is_multiple_of(2) {
                heading(disc) + spread
            } else {
                heading(disc) - spread
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image de vie de tous les émetteurs.
    fn age(fx: &mut Effects, disc: &Disc, rng: &mut Rng) {
        for (pool, slots) in LIVES.iter().copied().flatten() {
            fx.age(*pool, slots.clone(), disc, rng, Flaws::NONE);
        }
    }

    fn at(x: f32) -> Effect {
        Effect {
            x,
            ..Effect::default()
        }
    }

    fn disc(state: i32) -> Disc {
        Disc {
            state,
            ..Disc::default()
        }
    }

    #[test]
    fn chaque_joueur_a_sa_plage() {
        let mut fx = Effects::new();
        for _ in 0..3 {
            fx.emit(0xb, 0, at(1.0));
        }
        fx.emit(0xb, 0, at(2.0));
        fx.emit(0xb, 1, at(3.0));
        let slots = fx.slots(0x8adc);
        assert_eq!(
            slots.iter().filter(|s| s.is_some()).count(),
            4,
            "la plage pleine perd l'émission"
        );
        assert_eq!(
            slots[3].map(|e| e.x),
            Some(3.0),
            "le joueur 1 émet après le joueur 0"
        );
    }

    #[test]
    fn la_scene_emet_apres_les_joueurs() {
        let mut fx = Effects::new();
        fx.emit(0xf, SCENE, at(1.0));
        assert!(fx.used(0x9be0, 20));
        fx.emit_skid(false, at(2.0));
        fx.emit_skid(true, at(3.0));
        assert!(
            fx.used(SKIDS, 40) && fx.used(SKIDS, 50),
            "un dérapage derrière, un devant"
        );
    }

    #[test]
    fn le_premier_plan_vit_a_part() {
        let mut fx = Effects::new();
        fx.emit(0x15, FOREGROUND, at(1.0));
        fx.emit(0x15, SCENE, at(2.0));
        fx.age_foreground(&disc(0), &mut Rng::new(1), Flaws::NONE);
        let slots = fx.slots(0xc04c);
        assert_eq!((slots[70].unwrap().timer, slots[60].unwrap().timer), (1, 0));
        age(&mut fx, &disc(0), &mut Rng::new(1));
        let slots = fx.slots(0xc04c);
        assert_eq!((slots[70].unwrap().timer, slots[60].unwrap().timer), (1, 1));
    }

    #[test]
    fn deux_types_partagent_les_etincelles() {
        let mut fx = Effects::new();
        fx.emit(0x13, 0, at(1.0));
        fx.emit(0x14, 0, at(2.0));
        fx.emit(0x13, 1, at(3.0));
        assert!(fx.used(SPARKS, 0) && fx.used(SPARKS, 15) && fx.used(SPARKS, 30));
    }

    #[test]
    fn un_effet_vit_sa_duree() {
        let mut fx = Effects::new();
        fx.emit(0xd, 0, at(0.0));
        for _ in 0..8 {
            age(&mut fx, &disc(0), &mut Rng::new(1));
        }
        assert!(fx.used(0x9490, 0), "encore là à son compteur 8");
        age(&mut fx, &disc(0), &mut Rng::new(1));
        assert!(!fx.used(0x9490, 0), "libéré passé 8");
    }

    #[test]
    fn le_souffle_glisse_de_son_cote() {
        let mut fx = Effects::new();
        fx.emit(
            3,
            0,
            Effect {
                tag: 1,
                x: 100.0,
                y: 50.0,
                ..Effect::default()
            },
        );
        age(&mut fx, &disc(0), &mut Rng::new(1));
        let e = fx.slots(0x6544)[0].unwrap();
        assert_eq!((e.x, e.y, e.timer), (94.0, 46.0, 1));
    }

    #[test]
    fn la_trainee_suit_le_disque_jusqu_au_sol() {
        let mut fx = Effects::new();
        fx.emit(5, SCENE, at(0.0));
        let flying = Disc {
            state: 0x0d,
            x: 200.0,
            y: 300.0,
            z: -20.0,
            vx: 0.0,
            vy: 5.0,
            ..Disc::default()
        };
        age(&mut fx, &flying, &mut Rng::new(1));
        let e = fx.slots(THROW_TRAILS)[4].unwrap();
        let down = math::angle_to(0.0, 0.0, 0.0, 1.0);
        assert_eq!(
            (e.x, e.y, e.z, e.angle, e.timer),
            (200.0, 300.0, -20.0, down, 0),
            "le cap vers le bas, le compteur à 0"
        );
        age(&mut fx, &disc(6), &mut Rng::new(1));
        assert!(
            !fx.used(THROW_TRAILS, 4),
            "le disque tenu efface la traînée"
        );
    }

    #[test]
    fn l_eventail_s_ouvre_de_part_et_d_autre_du_cap() {
        let mut fx = Effects::new();
        fx.emit(0x3f, SCENE, at(0.0));
        fx.emit(0x3f, SCENE, at(0.0));
        let flying = Disc {
            state: 0x0d,
            vx: 4.0,
            ..Disc::default()
        };
        age(&mut fx, &flying, &mut Rng::new(1));
        let slots = fx.slots(0x148b4);
        assert_eq!(
            (slots[4].unwrap().angle, slots[5].unwrap().angle),
            (117.0, -117.0)
        );
    }

    #[test]
    fn l_effet_d_un_super_vit_tant_que_dure_son_etat() {
        let mut fx = Effects::new();
        fx.emit(0x25, SCENE, at(0.0));
        age(&mut fx, &disc(0x78), &mut Rng::new(1));
        assert!(fx.used(0xfd0c, 6));
        age(&mut fx, &disc(0x0d), &mut Rng::new(1));
        assert!(!fx.used(0xfd0c, 6));
    }
}
