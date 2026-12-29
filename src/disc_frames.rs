//! Les images des disques du match, dans `DISK_01.ghp` (l'emplacement `0x29`
//! des textures) : le disque principal (`FUN_00423ab0`), une entrée de sa
//! traînée (`FUN_00426000`), un disque volant (`FUN_00428ea0`), leurs ombres
//! (`FUN_00428570`, `FUN_0042b430`, dans `P_SHADOW.ghp`) et le repère
//! d'atterrissage (`FUN_004289f0`).
//!
//! Les trois dessins du disque partagent le choix de l'image : l'état du
//! disque donne un aspect (`Look`, nommé d'après ce qu'il dessine), son
//! compteur (`+0x44`) l'image de l'animation. Ils diffèrent par quelques
//! états rangés ailleurs, quelques positions, la couleur et le mélange. Les
//! rectangles sources sont rendus ici en pixels de la feuille ; le jeu les
//! divise par la taille de la feuille.

/// Lequel des trois dessins du disque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscKind {
    /// Le disque principal.
    Main,
    /// Une entrée de la traînée d'un disque.
    Trail,
    /// Un disque volant.
    Flying,
}

/// Une image de disque : le quad à l'écran `[gauche, haut, droite, bas]` et
/// le rectangle source `[u0, v0, u1, v1]` en pixels (un `u0 > u1` retourne
/// l'image).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiscFrame {
    pub quad: [f32; 4],
    pub src: [f32; 4],
    /// Le dessin d'un disque volant ignore son opacité pour cette image.
    pub opaque: bool,
}

/// Les aspects du disque, chacun avec sa pose du quad et son animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// Posé hors de l'écran (`x − 1000`) : le disque tenu ou au repos.
    Hidden,
    /// Tourne, à taille fixe.
    Spin,
    /// Tourne, grandi avec la hauteur.
    SpinLifted,
    /// Comme `SpinLifted` ; un disque volant à la hauteur −10 garde sa taille.
    Perched,
    /// Tourne vite, gonflé avec la hauteur (l'état `0xb` gonfle à chaque tour).
    Fast,
    /// La même animation que `Spin`, grandie avec la hauteur.
    Bounce,
    /// Une boule, gonflée avec la hauteur.
    Ball,
    /// Roule sur la tranche, une image toutes les 3.
    Roll,
    /// Roule sur la tranche, une image par image.
    Unroll,
    /// Vacille.
    Wobble,
    /// Se pose en vacillant, puis s'arrête.
    Settle,
    /// Tournoie, l'image retournée à mi-tour.
    Spiral,
    /// L'aspect des supers.
    Super,
}

/// L'aspect du disque dans l'état `state`, ou `None` pour un état que le jeu
/// ne prévoit pas (il dessinerait alors un quad laissé au hasard de la pile).
/// La traînée et les disques volants rangent `0x78` et `0x8d` ailleurs.
fn look(kind: DiscKind, state: i32) -> Option<Look> {
    use Look::*;
    let other = kind != DiscKind::Main;
    Some(match state {
        0x78 if other => Unroll,
        0x8d if other => SpinLifted,
        0 | 6 | 0x32 | 0x67 | 0x69 | 0x6e | 0x8b | 0x92 => Hidden,
        1..=5 | 0x65 | 0x75 | 0x76 | 0x78 | 0x7d => Spin,
        0x80 | 0x81 | 0x82 | 0x85 | 0x86 | 0x89 | 0x8c | 0x8e | 0x93 | 0x94 | 0x96 | 0x97
        | 0x9c | 0x9f => Spin,
        9 | 0x8a | 0x90 | 0x9d => SpinLifted,
        0x6c | 0x6d => Perched,
        10 | 0xb | 0xd | 0xe | 0x66 | 0x68 | 0x77 | 0x79 | 0x7b => Fast,
        0x83 | 0x87 | 0x8d | 0x91 | 0x95 | 0x9a | 0x9b | 0x1fe | 0x1ff => Fast,
        0xc | 0x7e => Bounce,
        100 => Ball,
        0x14 | 0x5a | 0x208 => Roll,
        0x15 | 0x7c | 0x98 | 0x99 | 0x209 => Unroll,
        0x16 | 0x18 | 0x19 | 0x6a | 0x6b | 0x20a => Wobble,
        0x17 | 0x20b => Settle,
        0x88 => Spiral,
        0x6f..=0x74 | 0x7a | 0x7f | 0x84 | 0x8f | 0x9e => Super,
        _ => return None,
    })
}

/// Le premier seuil que `phase` n'atteint pas donne l'image ; au-delà du
/// dernier, la dernière image.
fn pick(phase: i32, until: &[i32]) -> usize {
    until.iter().position(|&t| phase < t).unwrap_or(until.len())
}

/// Un seuil par image.
const EACH: [i32; 17] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];

/// Tourner : 3 images de 38 × 38.
const SPIN: [[f32; 4]; 3] = [
    [0.0, 0.0, 38.0, 38.0],
    [38.0, 0.0, 76.0, 38.0],
    [76.0, 0.0, 114.0, 38.0],
];
/// Tourner vite, et la boule : 4 images sous les premières.
const FAST: [[f32; 4]; 4] = [
    [0.0, 40.0, 38.0, 78.0],
    [38.0, 40.0, 76.0, 78.0],
    [76.0, 40.0, 114.0, 78.0],
    [114.0, 40.0, 152.0, 78.0],
];
/// Rouler : 10 images, puis 8 retournées (décalées d'un pixel).
const ROLL: [[f32; 4]; 18] = [
    [0.0, 0.0, 38.0, 38.0],
    [114.0, 0.0, 152.0, 38.0],
    [152.0, 0.0, 190.0, 38.0],
    [190.0, 0.0, 228.0, 38.0],
    [228.0, 0.0, 266.0, 38.0],
    [266.0, 0.0, 304.0, 38.0],
    [304.0, 0.0, 342.0, 38.0],
    [342.0, 0.0, 380.0, 38.0],
    [380.0, 0.0, 418.0, 38.0],
    [418.0, 0.0, 456.0, 38.0],
    [417.0, 0.0, 379.0, 38.0],
    [379.0, 0.0, 341.0, 38.0],
    [341.0, 0.0, 303.0, 38.0],
    [303.0, 0.0, 265.0, 38.0],
    [265.0, 0.0, 227.0, 38.0],
    [227.0, 0.0, 189.0, 38.0],
    [189.0, 0.0, 151.0, 38.0],
    [151.0, 0.0, 113.0, 38.0],
];
/// Les seuils de `Roll` : 3 images de jeu par image.
const ROLL_UNTIL: [i32; 17] = [
    3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51,
];
/// Vaciller : 7 images de 42 × 39, puis 5 retournées.
const WOBBLE: [[f32; 4]; 12] = [
    [160.0, 40.0, 202.0, 79.0],
    [202.0, 40.0, 244.0, 79.0],
    [244.0, 40.0, 286.0, 79.0],
    [286.0, 40.0, 328.0, 79.0],
    [328.0, 40.0, 370.0, 79.0],
    [370.0, 40.0, 412.0, 79.0],
    [412.0, 40.0, 454.0, 79.0],
    [412.0, 40.0, 370.0, 79.0],
    [370.0, 40.0, 328.0, 79.0],
    [328.0, 40.0, 286.0, 79.0],
    [286.0, 40.0, 244.0, 79.0],
    [244.0, 40.0, 202.0, 79.0],
];
const WOBBLE_UNTIL: [i32; 11] = [3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23];
/// Se poser : une image, droite puis retournée, et le disque arrêté.
const SETTLE_A: [f32; 4] = [454.0, 40.0, 496.0, 79.0];
const SETTLE_B: [f32; 4] = [496.0, 40.0, 454.0, 79.0];
const SETTLE: [[f32; 4]; 6] = [SETTLE_A, SETTLE_B, SETTLE_A, SETTLE_B, SETTLE_A, SETTLE_B];
const SETTLE_UNTIL: [i32; 5] = [3, 5, 8, 12, 17];
/// Le compteur à partir duquel le disque posé est arrêté.
const SETTLED: i32 = 0x17;
/// Tournoyer : 10 images, puis 8 retournées de haut en bas.
const SPIRAL: [[f32; 4]; 18] = [
    [0.0, 120.0, 38.0, 158.0],
    [38.0, 120.0, 76.0, 158.0],
    [76.0, 120.0, 114.0, 158.0],
    [114.0, 120.0, 152.0, 158.0],
    [152.0, 120.0, 190.0, 158.0],
    [190.0, 120.0, 228.0, 158.0],
    [228.0, 120.0, 266.0, 158.0],
    [266.0, 120.0, 304.0, 158.0],
    [304.0, 120.0, 342.0, 158.0],
    [342.0, 120.0, 380.0, 158.0],
    [304.0, 158.0, 342.0, 120.0],
    [266.0, 158.0, 304.0, 120.0],
    [228.0, 158.0, 266.0, 120.0],
    [190.0, 158.0, 228.0, 120.0],
    [152.0, 158.0, 190.0, 120.0],
    [114.0, 158.0, 152.0, 120.0],
    [76.0, 158.0, 114.0, 120.0],
    [38.0, 158.0, 76.0, 120.0],
];
/// Les supers : 7 images de 41 × 40, puis 5 retournées.
const SUPER: [[f32; 4]; 12] = [
    [0.0, 80.0, 41.0, 120.0],
    [41.0, 80.0, 82.0, 120.0],
    [82.0, 80.0, 123.0, 120.0],
    [123.0, 80.0, 164.0, 120.0],
    [164.0, 80.0, 205.0, 120.0],
    [205.0, 80.0, 246.0, 120.0],
    [246.0, 80.0, 287.0, 120.0],
    [245.0, 80.0, 204.0, 120.0],
    [204.0, 80.0, 163.0, 120.0],
    [163.0, 80.0, 122.0, 120.0],
    [122.0, 80.0, 81.0, 120.0],
    [81.0, 80.0, 40.0, 120.0],
];

/// Le facteur de taille d'un disque en l'air (`z < 0`) : 1 % de plus tous
/// les 2 de hauteur.
fn grow(z: f32) -> f32 {
    1.0 - z * 0.005
}

/// Le carré de 37 centré sur `(x, y + z)`.
fn square(x: f32, y: f32, z: f32) -> [f32; 4] {
    let (left, top) = (x - 18.5, (y + z) - 18.5);
    [left, top, left + 37.0, top + 37.0]
}

/// Le carré de 37, mis à l'échelle depuis son coin.
fn scaled(x: f32, y: f32, z: f32) -> [f32; 4] {
    let g = grow(z);
    let (left, top) = (x - g * 18.5, (y + z) - g * 18.5);
    [left, top, g * 37.0 + left, g * 37.0 + top]
}

/// Le rectangle `w × h` centré sur `(x, y + z)` à `(half_w, half_h)` de son
/// coin, gonflé autour de son centre avec la hauteur.
fn swollen(x: f32, y: f32, z: f32, half_w: f32, half_h: f32, w: f32, h: f32) -> [f32; 4] {
    let g = grow(z);
    let (sw, sh) = (g * w - w, g * h - h);
    let (left, top) = ((x - half_w) - sw * 0.5, ((y + z) - half_h) - sh * 0.5);
    [left, top, left + w + sw, top + h + sh]
}

/// Le rectangle de 41 × 38 du disque qui vacille.
fn wide(x: f32, y: f32, z: f32) -> [f32; 4] {
    let (left, top) = (x - 20.5, (y + z) - 19.0);
    [left, top, left + 41.0, top + 38.0]
}

/// L'image du disque `kind` dans l'état `state`, à la position `(x, y, z)`
/// (décalée par la secousse) et au compteur `timer`. `None` : rien de visible.
pub fn frame(kind: DiscKind, x: f32, y: f32, z: f32, state: i32, timer: i32) -> Option<DiscFrame> {
    let trail = kind == DiscKind::Trail;
    let look = look(kind, state)?;
    let (quad, src) = match look {
        Look::Hidden => return None,
        Look::Spin => (square(x, y, z), SPIN[pick(timer % 11, &[4, 8])]),
        Look::SpinLifted => (scaled(x, y, z), SPIN[pick(timer % 11, &[4, 8])]),
        Look::Perched => {
            let quad = if kind == DiscKind::Flying && z == -10.0 {
                square(x, y, z)
            } else {
                scaled(x, y, z)
            };
            (quad, SPIN[pick(timer % 11, &[4, 8])])
        }
        Look::Fast => {
            let phase = timer % 8;
            let quad = if state == 0xb {
                let swell = (phase / 2) as f32;
                let (left, top) = ((x - 21.0) - swell, ((y + z) - 32.0) - swell);
                [
                    left,
                    top,
                    left + 42.0 + phase as f32,
                    top + 42.0 + phase as f32,
                ]
            } else {
                swollen(x, y, z, 18.5, 18.5, 37.0, 37.0)
            };
            (quad, FAST[pick(phase, &[2, 4, 6])])
        }
        Look::Bounce => {
            // La traînée lit le compteur sans le ramener au cycle.
            let phase = if trail { timer } else { timer % 12 };
            (scaled(x, y, z), SPIN[pick(phase, &[4, 8])])
        }
        Look::Ball => {
            let phase = if trail { timer } else { timer % 4 };
            (
                swollen(x, y, z, 18.5, 18.5, 37.0, 37.0),
                FAST[pick(phase, &[1, 2, 3])],
            )
        }
        Look::Roll => {
            let cycle = if kind == DiscKind::Main { 55 } else { 54 };
            (
                swollen(x, y, z, 18.5, 18.5, 37.0, 37.0),
                ROLL[pick(timer % cycle, &ROLL_UNTIL)],
            )
        }
        Look::Unroll => {
            let quad = if trail {
                let (left, top) = (z / 4.0 + (x - 18.5), z / 4.0 + ((y + z) - 18.5));
                [left, top, (left + 37.0) - z / 2.0, (top + 37.0) - z / 2.0]
            } else {
                swollen(x, y, z, 18.5, 18.5, 37.0, 37.0)
            };
            (quad, ROLL[pick(timer % 18, &EACH)])
        }
        Look::Wobble => {
            let quad = if trail {
                swollen(x, y, z, 20.5, 19.0, 41.0, 38.0)
            } else {
                wide(x, y, z)
            };
            (quad, WOBBLE[pick(timer % 25, &WOBBLE_UNTIL)])
        }
        Look::Settle => {
            let quad = if timer < SETTLED {
                wide(x, y, z)
            } else {
                square(x, y, z)
            };
            let src = if SETTLED <= timer {
                SPIN[0]
            } else {
                SETTLE[pick(timer, &SETTLE_UNTIL)]
            };
            (quad, src)
        }
        Look::Spiral => (scaled(x, y, z), SPIRAL[pick(timer % 18, &EACH)]),
        Look::Super => {
            let g = grow(z);
            let (left, top) = (x - g * 20.0, (y + z) - g * 28.0);
            (
                [left, top, g * 40.0 + left, g * 39.0 + top],
                SUPER[pick(timer % 12, &EACH[..11])],
            )
        }
    };
    let opaque = matches!(
        look,
        Look::Fast | Look::Roll | Look::Unroll | Look::Wobble | Look::Settle
    );
    Some(DiscFrame { quad, src, opaque })
}

/// L'ombre d'un disque (`FUN_00428570`) : les deux tiers de `P_SHADOW.ghp`
/// (`w × h`), décalés de la moitié de la hauteur, d'autant plus claire que le
/// disque est haut. Rend le quad et le gris.
pub fn shadow(x: f32, y: f32, z: f32, w: f32, h: f32) -> ([f32; 4], f32) {
    let left = (z / 2.0 + x) - (w as u32 / 3) as f32;
    let top = (y - z / 2.0) - (h as u32 / 3) as f32;
    (
        [left, top, w / 1.5 + left, h / 1.5 + top],
        (z / 30.0) * 0.1 + 0.8,
    )
}

/// L'ombre d'un disque volant (`FUN_0042b430`) : celle du disque, assombrie
/// d'autant qu'il est transparent.
pub fn flying_shadow(x: f32, y: f32, z: f32, opacity: f32, w: f32, h: f32) -> ([f32; 4], f32) {
    let (quad, gray) = shadow(x, y, z, w, h);
    (quad, (gray - (1.0 - opacity)).max(0.0))
}

/// Les images du repère d'atterrissage, chacune 4 dessins de suite.
const MARKER: [[f32; 4]; 3] = [
    [0.0, 460.0, 51.0, 511.0],
    [51.0, 460.0, 102.0, 511.0],
    [102.0, 460.0, 153.0, 511.0],
];
/// Le cycle du compteur du repère.
pub const MARKER_CYCLE: u8 = 12;

/// Le repère d'atterrissage (`FUN_004289f0`) : un carré de 50 au sol sous
/// `(x, y)`, d'autant plus rouge que le point est haut (`z`). `clock` est le
/// compteur de ses dessins (`DAT_008fe9d8`), avancé à chacun. Rend le quad,
/// la source et la couleur.
pub fn marker(x: f32, y: f32, z: f32, clock: u8) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let (left, top) = (x - 25.0, y - 25.0);
    let src = MARKER[pick(i32::from(clock), &[4, 8])];
    let mut redden = (z / 15.0) * 0.05;
    if redden <= -1.0 {
        redden = -1.0;
    }
    (
        [left, top, left + 50.0, top + 50.0],
        src,
        [1.0, 1.0 + redden, 1.0 + redden, 1.0],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_disque_tenu_ne_se_voit_pas() {
        assert_eq!(frame(DiscKind::Main, 100.0, 200.0, 0.0, 6, 0), None);
        assert_eq!(
            frame(DiscKind::Main, 100.0, 200.0, 0.0, 0x50, 0),
            None,
            "état sans dessin"
        );
    }

    #[test]
    fn le_disque_qui_tourne_au_sol() {
        let f = frame(DiscKind::Main, 100.0, 200.0, 0.0, 1, 5).unwrap();
        assert_eq!(f.quad, [81.5, 181.5, 118.5, 218.5]);
        assert_eq!(f.src, SPIN[1]);
    }

    #[test]
    fn la_trainee_range_ailleurs_deux_etats() {
        assert_eq!(look(DiscKind::Main, 0x78), Some(Look::Spin));
        assert_eq!(look(DiscKind::Trail, 0x78), Some(Look::Unroll));
        assert_eq!(look(DiscKind::Main, 0x8d), Some(Look::Fast));
        assert_eq!(look(DiscKind::Flying, 0x8d), Some(Look::SpinLifted));
    }

    #[test]
    fn rouler_avance_d_une_image_toutes_les_trois() {
        let at = |t| frame(DiscKind::Main, 0.0, 0.0, 0.0, 0x14, t).unwrap().src;
        assert_eq!(
            (at(2), at(3), at(50), at(51), at(54)),
            (ROLL[0], ROLL[1], ROLL[16], ROLL[17], ROLL[17])
        );
        assert_eq!(at(55), ROLL[0], "le cycle du disque principal est de 55");
        let trail = frame(DiscKind::Trail, 0.0, 0.0, 0.0, 0x14, 54).unwrap().src;
        assert_eq!(trail, ROLL[0], "celui de la traînée, de 54");
    }

    #[test]
    fn le_disque_pose_s_arrete() {
        let at = |t| frame(DiscKind::Main, 0.0, 0.0, 0.0, 0x17, t).unwrap();
        assert_eq!(
            (at(0).src, at(4).src, at(22).src),
            (SETTLE_A, SETTLE_B, SETTLE_B)
        );
        let still = at(23);
        assert_eq!((still.src, still.quad), (SPIN[0], square(0.0, 0.0, 0.0)));
    }

    #[test]
    fn en_l_air_le_disque_grandit() {
        let f = frame(DiscKind::Main, 0.0, 0.0, -100.0, 9, 0).unwrap();
        assert_eq!(f.quad[2] - f.quad[0], 37.0 * 1.5);
    }

    #[test]
    fn le_repere_rougit_avec_la_hauteur() {
        let (quad, src, color) = marker(100.0, 200.0, -150.0, 9);
        assert_eq!(quad, [75.0, 175.0, 125.0, 225.0]);
        assert_eq!(src, MARKER[2]);
        assert!((color[1] - 0.5).abs() < 1e-6);
        assert_eq!(
            marker(0.0, 0.0, -1000.0, 0).2[1],
            0.0,
            "plafonné à rouge pur"
        );
    }
}
