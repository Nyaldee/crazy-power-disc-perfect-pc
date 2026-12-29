//! Le générateur pseudo-aléatoire du jeu (`FUN_008cf6fd`) : c'est exactement le
//! LCG du `rand()` de Microsoft C. `graine = graine·214013 + 2531011`, puis la
//! valeur rendue est `(graine >> 16) & 0x7FFF` (donc 0..=32767). On le reproduit
//! à l'identique pour que **tous les tirages du jeu collent** (placements des
//! disques, dispersion des particules, choix du CPU…).
//!
//! Le jeu n'en a qu'un, jamais réensemencé (`srand` n'est pas appelé) : la
//! graine vaut 1 au lancement, et une même suite sert aux écrans, à la logique
//! du match et à son dessin, qui y tire aussi (panneau des jauges, tremblement
//! des corps, effets). Un tirage ne demande donc qu'un emprunt partagé : le
//! dessin, qui ne modifie pas le match, y tire comme la logique.

use std::cell::Cell;

/// L'état du générateur (la graine, `DAT_008fd820` dans l'original).
#[derive(Clone, Debug, PartialEq)]
pub struct Rng {
    seed: Cell<u32>,
}

impl Rng {
    /// Un générateur initialisé avec une graine.
    pub fn new(seed: u32) -> Rng {
        Rng {
            seed: Cell::new(seed),
        }
    }

    /// Le générateur du jeu au lancement : la graine par défaut du `rand()`.
    pub fn at_launch() -> Rng {
        Rng::new(1)
    }

    /// Un tirage dans `0..=32767`, comme `rand()` / `FUN_008cf6fd`.
    pub fn next_u15(&self) -> u16 {
        let seed = self.seed.get().wrapping_mul(214013).wrapping_add(2531011);
        self.seed.set(seed);
        ((seed >> 16) & 0x7fff) as u16
    }

    /// Un tirage dans `0..n`, comme `FUN_008cf6fd() % n` (omniprésent dans le
    /// code de combat : `% 0x168` pour un angle, `% n` pour un index…).
    pub fn below(&self, n: u16) -> u16 {
        self.next_u15() % n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suite_canonique_de_rand_msvc() {
        // Pour la graine 1, le rand() de MSVC produit cette suite connue : si on
        // la retrouve, notre LCG est exactement le bon.
        let r = Rng::at_launch();
        let suite: Vec<u16> = (0..5).map(|_| r.next_u15()).collect();
        assert_eq!(suite, [41, 18467, 6334, 26500, 19169]);
    }

    #[test]
    fn below_reste_dans_l_intervalle() {
        let r = Rng::new(12345);
        for _ in 0..1000 {
            assert!(r.below(360) < 360);
        }
    }
}
