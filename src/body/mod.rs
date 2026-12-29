//! Les images du corps des combattants : pour chaque état et sous-état, le
//! quad à l'écran, son rectangle source dans l'une des feuilles du joueur, et
//! sa teinte. Le jeu en a une fonction par sorte et par joueur
//! (`FUN_00413bf0` choisit selon la sorte), et de même pour chaque image de
//! sa traînée (`FUN_00415cc0` : les mêmes images, en bleu translucide, sauf
//! celles du joueur 1 de la sorte 7, blanches et opaques). Elles sont transcrites instruction par
//! instruction par `Tools/gen_body_sprites.py`, un module par sorte (relancer
//! le script plutôt que de modifier le code à la main).
//!
//! Le quad est posé depuis le point `(x, y + z)` du joueur, déjà décalé par la
//! secousse de l'écran ; les coordonnées sources sont rapportées à la taille
//! de la première feuille du joueur, comme dans le jeu. Chaque dessin tire
//! deux fois `rand() % 10` sur le générateur du match, le tremblement de
//! certains états ; quelques états de la sorte 3 y tirent aussi leur image.
//! En l'air, d'autres grandissent avec la hauteur.

pub mod jet;
pub mod kind2;
pub mod kind3;
pub mod kind4;
pub mod kind5;
pub mod kind6;
pub mod kind7;
pub mod kind8;
pub mod kind9;

use crate::rng::Rng;

/// Une image du corps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyFrame {
    /// L'emplacement de texture de la feuille (0..5 et 10 pour le joueur 0,
    /// `0x14..0x19` et `0x1e` pour le joueur 1).
    pub sheet: u8,
    /// Le quad à l'écran : gauche, haut, droite, bas.
    pub quad: [f32; 4],
    /// Le rectangle source, en coordonnées de texture (une borne gauche plus
    /// grande que la droite retourne l'image).
    pub uv: [f32; 4],
    /// La teinte du sprite. Celle du corps vire au rouge quand un coup le
    /// touche.
    pub color: [f32; 4],
}

/// Une fonction de dessin : position `x, y, z`, sous-état, état,
/// générateur du match, taille de la première feuille.
pub type Draw = fn(f32, f32, f32, i32, i32, &Rng, [f32; 2]) -> Option<BodyFrame>;

/// Une fonction de dessin de la traînée : comme [`Draw`], avec après l'état
/// l'effacement de l'image, de 0 (la plus récente) à 1.
pub type Trail = fn(f32, f32, f32, i32, i32, f32, &Rng, [f32; 2]) -> Option<BodyFrame>;

/// Le dessin d'une sorte.
pub struct Body {
    /// Le fichier de la feuille d'un emplacement : le corps, et la bannière
    /// des coups spéciaux (`0x0f`, `0x23`).
    pub sheet: fn(u8) -> Option<&'static str>,
    /// Le corps de chaque joueur.
    pub draw: [Draw; 2],
    /// La traînée de chaque joueur.
    pub trail: [Trail; 2],
}

/// Le dessin de la sorte `kind` (1 à 9).
pub fn of(kind: i32) -> Option<&'static Body> {
    match kind {
        1 => Some(&jet::BODY),
        2 => Some(&kind2::BODY),
        3 => Some(&kind3::BODY),
        4 => Some(&kind4::BODY),
        5 => Some(&kind5::BODY),
        6 => Some(&kind6::BODY),
        7 => Some(&kind7::BODY),
        8 => Some(&kind8::BODY),
        9 => Some(&kind9::BODY),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHEET: [f32; 2] = [2048.0, 1024.0];

    #[test]
    fn le_repos_de_jet_respire_en_quatre_images() {
        let frames: Vec<_> = [0, 8, 16, 24]
            .iter()
            .map(|&s| jet::p0(100.0, 200.0, 0.0, s, 0, &Rng::new(1), SHEET).unwrap())
            .collect();
        assert_eq!(frames[0].quad, [52.0, 137.0, 148.0, 224.0]);
        assert_eq!(frames[0].uv, [0.0, 0.0, 97.0 / 2048.0, 88.0 / 1024.0]);
        assert_eq!(frames[3].uv[0], 291.0 / 2048.0);
        assert!(frames.iter().all(|f| f.sheet == 0 && f.color == [1.0; 4]));
    }

    #[test]
    fn le_coup_recu_vire_au_rouge_puis_s_efface() {
        for kind in 1..=9 {
            let draw = of(kind).unwrap().draw[0];
            let green = |s| {
                draw(300.0, 250.0, 0.0, s, 0x62, &Rng::new(1), SHEET)
                    .unwrap()
                    .color[1]
            };
            assert_eq!(
                (green(0), green(5), green(10)),
                (0.0, 0.5, 1.0),
                "sorte {kind}"
            );
        }
    }

    /// Les états que chaque sorte atteint dans un match.
    const STATES: [(i32, &[i32]); 9] = [
        (
            1,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x1e, 0x27, 0x28, 0x2a, 0x2d, 0x30, 0x33, 0x36,
                0x3c, 0x3d, 0x46, 0x62, 100, 0x6e, 0x82, 0x8c, 0x96, 200, 0xc9, 0xca,
            ],
        ),
        (
            2,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x1e, 0x27, 0x28, 0x2a, 0x2d, 0x30, 0x33, 0x36,
                0x3c, 0x3d, 0x46, 0x62, 100, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6e, 0x6f,
                0x70, 0x73, 0x78, 0x82, 0x8c, 0x8d, 0x8e, 0x91, 0x92, 0x93, 0x94, 0x96, 0x97, 0x98,
                200, 0xc9, 0xca,
            ],
        ),
        (
            3,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x16, 0x1e, 0x27, 0x28, 0x2a, 0x2d, 0x30, 0x33,
                0x36, 0x3c, 0x3d, 0x46, 0x62, 0x63, 100, 0x65, 0x6e, 0x6f, 0x78, 0x79, 0x7a, 0x8c,
                0x8d, 0x8e, 0x96, 200, 0xc9, 0xca,
            ],
        ),
        (
            4,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x16, 0x1e, 0x27, 0x28, 0x2a, 0x2d, 0x30, 0x33,
                0x36, 0x3c, 0x3d, 0x46, 0x62, 100, 0x6e, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e,
                0x7f, 0x80, 0x81, 0x8c, 0x96, 200, 0xc9, 0xca,
            ],
        ),
        (
            5,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x16, 0x1e, 0x27, 0x28, 0x2a, 0x2d, 0x30, 0x33,
                0x36, 0x3c, 0x3d, 0x46, 0x62, 100, 0x65, 0x6e, 0x78, 0x8c, 0x96, 200, 0xc9, 0xca,
            ],
        ),
        (
            6,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x16, 0x1e, 0x26, 0x27, 0x28, 0x2a, 0x2d, 0x2e,
                0x2f, 0x30, 0x33, 0x36, 0x3c, 0x3d, 0x46, 0x62, 100, 0x6e, 0x78, 0x8c, 0x96, 0x97,
                0xa0, 0xa1, 0xa2, 200, 0xc9, 0xca,
            ],
        ),
        (
            7,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x16, 0x1e, 0x1f, 0x27, 0x28, 0x2a, 0x2d, 0x30,
                0x33, 0x36, 0x3c, 0x3d, 0x46, 0x62, 100, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74,
                0x75, 0x78, 0x8c, 0x96, 200, 0xc9, 0xca,
            ],
        ),
        (
            8,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x16, 0x1e, 0x1f, 0x27, 0x28, 0x2a, 0x2d, 0x30,
                0x33, 0x36, 0x3c, 0x3d, 0x46, 0x62, 100, 0x6e, 0x6f, 0x70, 0x78, 0x8c, 0x96, 0x97,
                0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 200, 0xc9, 0xca,
            ],
        ),
        (
            9,
            &[
                0, 1, 2, 3, 4, 10, 0xb, 0xc, 0x15, 0x16, 0x1e, 0x1f, 0x27, 0x28, 0x2a, 0x2d, 0x30,
                0x33, 0x36, 0x3c, 0x3d, 0x46, 0x62, 100, 0x6e, 0x78, 0x79, 0x7a, 0x7b, 0x82, 0x83,
                0x8c, 0x96, 0xa0, 0xaa, 0xab, 0xac, 200, 0xc9, 0xca,
            ],
        ),
    ];

    #[test]
    fn la_trainee_du_joueur_1_de_la_sorte_7_est_opaque() {
        let color = |kind, j: usize, state| {
            let trail = of(kind).unwrap().trail[j];
            trail(300.0, 250.0, 0.0, 8, state, 0.5, &Rng::new(1), SHEET)
                .unwrap()
                .color
        };
        for (kind, j) in [(1, 0), (1, 1), (6, 1), (7, 0)] {
            assert_eq!(color(kind, j, 1), [0.4, 0.4, 1.0, 0.5], "sorte {kind}");
        }
        assert_eq!(color(7, 1, 1), [1.0, 0.5, 0.5, 1.0]);
        // Un coup reçu décide lui-même de l'effacement.
        assert_eq!(color(7, 0, 0x62)[3], 0.8);
    }

    #[test]
    fn les_images_egarees_de_la_sorte_4_existent_chez_le_joueur_1() {
        let body = of(4).unwrap();
        let mut strays = 0;
        for (state, substate) in [0x15, 0x79].into_iter().flat_map(|state| (0..60).map(move |substate| (state, substate))) {
            let slot = |j: usize| (body.draw[j])(300.0, 250.0, 0.0, substate, state, &Rng::new(1), SHEET).map(|f| f.sheet);
            let (Some(left), Some(right)) = (slot(0), slot(1)) else { continue };
            // Les emplacements du joueur 1 commencent à `0x14`.
            let own = if right < 0x14 { right + 0x14 } else { right };
            strays += usize::from(right < 0x14);
            let pair = (body.sheet)(left).unwrap().replace(".ghp", "_2.ghp");
            assert_eq!((body.sheet)(own), Some(pair.as_str()), "état {state:#x}, image {substate}");
        }
        assert_ne!(strays, 0);
    }

    #[test]
    fn chaque_etat_a_son_image() {
        for (kind, states) in STATES {
            let body = of(kind).unwrap();
            for &state in states {
                for j in 0..2 {
                    let rng = Rng::new(1);
                    let frames = [
                        (body.draw[j])(300.0, 250.0, -20.0, 3, state, &rng, SHEET),
                        (body.trail[j])(300.0, 250.0, -20.0, 3, state, 0.5, &rng, SHEET),
                    ];
                    for f in frames {
                        let f = f.unwrap_or_else(|| panic!("sorte {kind}, état {state:#x}"));
                        assert!(
                            (body.sheet)(f.sheet).is_some(),
                            "sorte {kind} : feuille {} de l'état {state:#x}",
                            f.sheet
                        );
                        assert!(f.quad[0] < f.quad[2] && f.quad[1] < f.quad[3]);
                    }
                }
            }
        }
    }
}
