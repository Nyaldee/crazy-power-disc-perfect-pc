//! L'état des boutons d'un joueur à une image donnée : les 8 octets du bloc
//! d'entrées que lit `input_for` (`FUN_00420ff0`), quatre directions, les
//! boutons A, B, C et Start (la pause du match). L'original les lit par DirectInput (`FUN_004020a0`) ; ici
//! le clavier et la manette les alimentent (`main.rs`). Les menus valident
//! avec A (l'octet 4) et annulent avec B (l'octet 5), comme l'original. La
//! détection des fronts est faite par la logique du jeu, avec ses gardes : on
//! ne fournit que l'état tenu.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buttons {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub b: bool,
    pub c: bool,
    pub start: bool,
}

impl Buttons {
    /// Les boutons en un octet, un bit chacun, pour le jeu en ligne.
    pub fn bits(self) -> u8 {
        let all = [self.up, self.down, self.left, self.right, self.a, self.b, self.c, self.start];
        all.iter().rev().fold(0, |bits, &held| bits << 1 | u8::from(held))
    }

    pub fn from_bits(bits: u8) -> Buttons {
        let [up, down, left, right, a, b, c, start] = std::array::from_fn(|k| bits >> k & 1 != 0);
        Buttons { up, down, left, right, a, b, c, start }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_boutons_tiennent_dans_un_octet() {
        assert!((0..=u8::MAX).all(|bits| Buttons::from_bits(bits).bits() == bits));
        assert_eq!(Buttons { up: true, start: true, ..Buttons::default() }.bits(), 0x81);
    }
}
