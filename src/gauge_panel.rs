//! Le panneau des jauges, en bas de l'écran du match (`FUN_0086aa60`), dans
//! `SYSTEM_00.ghp` (l'emplacement `0x3c` des textures) : pour chaque joueur
//! un panneau, la barre de sa jauge (`+0x50` du bloc joueur, rapportée à 1)
//! et sa valeur en pour cent à un chiffre après la virgule, ou « Excite!! »
//! quand elle est pleine. Il n'est posé ni par la secousse de l'écran ni
//! pendant les phases 4 et 5 du déroulé.
//!
//! Chaque élément tire au hasard (`game_rand()`) : le panneau et la barre
//! alternent entre deux teintes, la barre pleine passe en additif une image
//! sur deux en moyenne, « Excite!! » tremble. Ces tirages se font dans
//! l'ordre du jeu, sur le `rand()` du dessin.

use crate::engine::Match;
use crate::gfx::Sprite;
use crate::render::{Blend, Renderer};
use crate::rng::Rng;

/// La feuille de l'interface.
pub const SHEET: &str = "SYSTEM_00.ghp";

/// Pile ou face, comme le jeu : `rand() % 2 == 0`.
fn heads(rng: &Rng) -> bool {
    rng.next_u15().is_multiple_of(2)
}

/// Une image de la feuille, de `src` (coins en pixels) vers `quad`
/// `[gauche, haut, droite, bas]`.
fn blit(r: &mut Renderer, s: &Sprite, src: [f32; 4], quad: [f32; 4], blend: Blend) {
    let [left, top, right, bottom] = quad;
    s.blit(
        r,
        src,
        [left, top, right - left, bottom - top],
        [1.0; 4],
        blend,
    );
}

/// La largeur de la barre pleine, à l'écran et dans la feuille.
const BAR_W: f32 = 94.0;
const BAR_SRC_W: f32 = 95.0;
/// Les grands chiffres (dizaines et unités) : 10 images de 15 de large,
/// posées en 14 × 20 ; les petits (le dixième) : 11 de large, en 10 × 15.
const BIG_U: [f32; 11] = [
    382.0, 397.0, 412.0, 427.0, 442.0, 457.0, 472.0, 487.0, 502.0, 517.0, 532.0,
];
const SMALL_U: [f32; 11] = [
    382.0, 393.0, 404.0, 415.0, 426.0, 437.0, 448.0, 459.0, 470.0, 481.0, 492.0,
];

/// Ce que le panneau montre d'un joueur : la position de son panneau, de sa
/// barre, de ses chiffres et de « Excite!! », et le sens de sa barre.
struct Side {
    panel_x: f32,
    panel_u: [f32; 2],
    bar_x: f32,
    /// La barre du joueur 0 pousse vers la gauche, celle du joueur 1 vers la
    /// droite, retournée.
    leftward: bool,
    digits_x: [f32; 3],
    excite_x: f32,
}

const SIDES: [Side; 2] = [
    Side {
        panel_x: 8.0,
        panel_u: [0.0, 191.0],
        bar_x: 181.0,
        leftward: true,
        digits_x: [44.0, 56.0, 72.0],
        excite_x: 117.0,
    },
    Side {
        panel_x: 441.0,
        panel_u: [191.0, 382.0],
        bar_x: 458.0,
        leftward: false,
        digits_x: [547.0, 558.0, 574.0],
        excite_x: 622.0,
    },
];

/// Les phases du déroulé où le panneau est affiché.
fn shown(flow_phase: i32) -> bool {
    matches!(flow_phase, 0..=3 | 6..=10 | 100)
}

/// Dessine le panneau : les deux panneaux, les deux barres, puis les deux
/// valeurs.
pub fn draw(r: &mut Renderer, s: &Sprite, m: &Match, rng: &Rng) {
    if !shown(m.flow_phase) {
        return;
    }
    for side in &SIDES {
        let (v0, v1) = if heads(rng) {
            (760.0, 885.0)
        } else {
            (885.0, 1010.0)
        };
        let [u0, u1] = side.panel_u;
        blit(
            r,
            s,
            [u0, v0, u1, v1],
            [side.panel_x, 386.0, side.panel_x + 190.0, 386.0 + 124.0],
            Blend::Normal,
        );
    }
    for (j, side) in SIDES.iter().enumerate() {
        bar(r, s, side, m.players[j].gauge, rng);
    }
    for (j, side) in SIDES.iter().enumerate() {
        value(r, s, side, m.players[j].gauge, rng);
    }
}

/// La barre (`FUN_0086e420`, `FUN_0086e8a0`), coupée à la jauge `gauge`.
fn bar(r: &mut Renderer, s: &Sprite, side: &Side, gauge: f32, rng: &Rng) {
    let (v0, v1) = if heads(rng) {
        (803.0, 846.0)
    } else {
        (760.0, 803.0)
    };
    let blend = if gauge == 1.0 && heads(rng) {
        Blend::Add
    } else {
        Blend::Normal
    };
    let (top, bottom) = (407.0, 407.0 + 42.0);
    let (quad, src) = if side.leftward {
        (
            [side.bar_x - BAR_W * gauge, top, side.bar_x, bottom],
            [477.0 - BAR_SRC_W * gauge, v0, 477.0, v1],
        )
    } else {
        (
            [side.bar_x, top, BAR_W * gauge + side.bar_x, bottom],
            [476.0, v0, 476.0 - BAR_SRC_W * gauge, v1],
        )
    };
    blit(r, s, src, quad, blend);
}

/// Retire `unit` de `rest` tant qu'il le contient, dix fois au plus, et rend
/// le compte : le chiffre de cette unité.
fn count_out(rest: &mut i32, unit: i32) -> usize {
    let mut digit = 0;
    for _ in 0..10 {
        if unit <= *rest {
            *rest -= unit;
            digit += 1;
        }
    }
    digit
}

/// La valeur : « Excite!! » à 1, sinon la jauge en millièmes (tronquée,
/// calculée en simple précision comme dans le jeu),
/// en deux grands chiffres et un petit.
fn value(r: &mut Renderer, s: &Sprite, side: &Side, gauge: f32, rng: &Rng) {
    if gauge == 1.0 {
        excite(r, s, side.excite_x, 464.0, rng);
        return;
    }
    let mut rest = (gauge * 1000.0) as i32;
    let tens = count_out(&mut rest, 100);
    let units = count_out(&mut rest, 10);
    let tenths = count_out(&mut rest, 1);
    let [x_tens, x_units, x_tenths] = side.digits_x;
    for (x, d) in [(x_tens, tens), (x_units, units)] {
        blit(
            r,
            s,
            [BIG_U[d], 846.0, BIG_U[d + 1], 867.0],
            [x, 446.0, x + 14.0, 446.0 + 20.0],
            Blend::Normal,
        );
    }
    blit(
        r,
        s,
        [SMALL_U[tenths], 867.0, SMALL_U[tenths + 1], 883.0],
        [x_tenths, 451.0, x_tenths + 10.0, 451.0 + 15.0],
        Blend::Normal,
    );
}

/// « Excite!! » (`FUN_0086f900`), qui tremble : décalé de `k` (tiré entre 0
/// et 9) et déformé d'autant, dans un sens ou dans l'autre.
fn excite(r: &mut Renderer, s: &Sprite, x: f32, y: f32, rng: &Rng) {
    let k = (rng.next_u15() % 10) as f32;
    let quad = if heads(rng) {
        let (left, top) = ((x - 104.0) - k, (y - 40.0) + k);
        [left, top, left + 108.0 + 2.0 * k, (top + 46.0) - k * 1.5]
    } else {
        let (left, top) = ((x - 104.0) + k, (y - 40.0) - k);
        [left, top, (left + 108.0) - 2.0 * k, k * 1.5 + top + 46.0]
    };
    blit(r, s, [382.0, 883.0, 491.0, 930.0], quad, Blend::Normal);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_chiffres_de_la_jauge() {
        let digits = |gauge: f32| {
            let mut rest = (gauge * 1000.0) as i32;
            (
                count_out(&mut rest, 100),
                count_out(&mut rest, 10),
                count_out(&mut rest, 1),
            )
        };
        assert_eq!(digits(0.25), (2, 5, 0));
        // 0,457 en f32 vaut un peu moins, mais le produit en simple précision
        // s'arrondit à 457 avant la troncature.
        assert_eq!(digits(0.457), (4, 5, 7));
    }

    #[test]
    fn masque_pendant_les_poses_de_fin() {
        assert!(shown(0) && shown(3) && shown(6) && shown(100));
        assert!(!shown(4) && !shown(5));
    }
}
