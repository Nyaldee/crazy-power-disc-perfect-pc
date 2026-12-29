//! Les erreurs du jeu, corrigées dans le portage.
//!
//! Le jeu écrit deux fois le code de chaque sorte, une fois par côté ; en
//! recopiant celui du joueur 0 pour le joueur 1, il garde par endroits le
//! mauvais joueur ou le mauvais sens. Est une erreur ce qui se trompe de cible
//! ou de sens, ou ce qui ne peut pas arriver ; les simples écarts de réglage
//! (poids, durées, angles) sont repris tels quels.
//!
//! Un match neuf les corrige toutes ([`Flaws::NONE`]). `tests/original.rs` les
//! remet toutes ([`Flaws::ALL`]) pour comparer le portage au vrai jeu. Chaque
//! erreur se retrouve dans le code par son nom, et dans `docs/moteur.md`.

use super::Match;
use super::fighter::side;

/// Une erreur du jeu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    /// L'arrêt d'un coup spécial tombe sur un joueur fixe, quel que soit le
    /// lanceur : le joueur 1 pour jet et la sorte 2 (l'adversaire du joueur
    /// 0), le joueur 0 pour les sortes 3 et 4 (le lanceur lui-même).
    FrozenPlayer,
    /// La boule de feu de la sorte 9 (`FUN_00889bb0`) et les missiles de la
    /// sorte 6 (`FUN_00466fb0`) arrêtent le joueur 1, même en touchant le 0.
    StoppedPlayer,
    /// Le disque téléguidé de la sorte 2, tiré ou lobé, remet à 1 la charge du
    /// joueur 1, et non celle du joueur touché.
    RemoteCharge,
    /// Certains lancers du joueur 1 lisent ses touches avec l'exemplaire du
    /// joueur 0, dont ils avancent l'anneau ; le super de la sorte 6 en joueur
    /// 0, avec celui de la sorte 9.
    ForeignRing,
    /// Contre un disque rattrapé en plongeant, le joueur 1 des sortes 7 à 9
    /// est freiné vers le filet, et non vers son but.
    DiveBrake,
    /// Le joueur 1 recule vers la gauche, donc vers le filet, au lâcher de
    /// coups des sortes 2, 5, 8 et 9.
    Recoil,
    /// Des courbes du joueur 1 partent à l'envers pendant une image ; celle de
    /// la ruée de la sorte 2 garde aussi un élan à l'envers.
    CurveStart,
    /// Le mur qui finit les rayons de la sorte 9 en joueur 1 part vers son
    /// propre but avant de se retourner.
    WallStart,
    /// L'ordinateur de la sorte 7 prend la gauche pour la droite dans quatre
    /// de ses huit ruées : il court dans un sens et frappe dans l'autre.
    CpuRush,
    /// L'ordinateur, au filet, ne vise jamais le coin du bas : la limite est
    /// écrite `bas + 90`, hors du court, et non `bas − 90`.
    CpuCorner,
    /// L'obstacle qui prend la place d'un obstacle retiré bouge deux fois dans
    /// l'image ; le dernier de la liste bouge encore, une fois retiré.
    RemovedObstacle,
    /// Les cris des tirs en tenue des sortes 4, 5, 7 et 8 sont attendus à une
    /// image que leur compteur, qui avance de deux, saute toujours.
    LostCry,
    /// Des coups du joueur 1 émettent leurs effets dans les réserves du joueur
    /// 0, qui se remplissent plus vite et se dessinent à son tour.
    ForeignEffects,
    /// Les anneaux que la sorte 2 entraîne sont ceux du joueur 0, même quand
    /// elle est le joueur 1 : elle les arrache à l'adversaire.
    HaloPull,
    /// Les traits du disque téléguidé de la sorte 2 ne vivent qu'avec les
    /// états du joueur 0 : ceux du joueur 1 meurent aussitôt.
    RemoteRays,
    /// Les coups du joueur 1 des sortes 7 à 9 allument la traînée du joueur 0.
    TrailOwner,
    /// La traînée du joueur 1 de la sorte 7 est blanche et opaque, et non
    /// bleue et translucide.
    OpaqueTrail,
    /// Des éclats du joueur 1 gardent le sens ou la place de ceux du joueur 0.
    Flair,
    /// Les étincelles d'un disque volant contre un mur suivent la direction du
    /// disque principal.
    FlyingSparks,
    /// L'onde `0x26` du joueur 1 lit son âge dans une autre réserve
    /// (`+0xa888`) : elle ne s'anime pas.
    ShockTimer,
    /// L'élan de la sorte 4 en joueur 1 (`0x79`) et une image de son plongeon
    /// (`0x15`) se dessinent avec une feuille du joueur 0.
    SuperSheet,
}

/// Les erreurs du jeu que garde un match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flaws(u32);

impl Flaws {
    /// Aucune : le jeu corrigé.
    pub const NONE: Flaws = Flaws(0);
    /// Toutes : le jeu tel qu'il est.
    pub const ALL: Flaws = Flaws(u32::MAX);

    pub fn has(self, flaw: Flaw) -> bool {
        self.0 & (1 << flaw as u32) != 0
    }
}

impl Match {
    /// Ce match garde-t-il cette erreur du jeu ?
    pub fn has(&self, flaw: Flaw) -> bool {
        self.flaws.has(flaw)
    }

    /// Le joueur dont un coup du joueur `j` prend les réserves d'effets, là où
    /// le jeu prend celles du joueur 0 ([`Flaw::ForeignEffects`]).
    pub(super) fn effects_owner(&self, j: usize) -> usize {
        if self.has(Flaw::ForeignEffects) { 0 } else { j }
    }

    /// Le sens des éclats que le jeu ne retourne pas pour le joueur 1
    /// ([`Flaw::Flair`]).
    pub(super) fn flair_side(&self, j: usize) -> f32 {
        if self.has(Flaw::Flair) { 1.0 } else { side(j) }
    }

    /// L'angle `angle` de ces éclats, écrit pour le joueur 0.
    pub(super) fn flair_angle(&self, j: usize, angle: f32) -> f32 {
        if self.flair_side(j) < 0.0 { 180.0 - angle } else { angle }
    }

    /// Le sens vers l'avant d'un recul que le jeu fait vers la gauche pour les
    /// deux joueurs ([`Flaw::Recoil`]).
    pub(super) fn recoil_side(&self, j: usize) -> f32 {
        if self.has(Flaw::Recoil) { 1.0 } else { side(j) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fighter::{brain::control, profile};
    use crate::engine::{effects, player::Player, stage};
    use crate::rng::Rng;

    /// La sorte `kind` en joueur 1, dans l'état `state`, avec ou sans les
    /// erreurs du jeu.
    fn acting(kind: i32, state: i32, substate: i32, flaws: Flaws) -> Match {
        let mut m = Match::new([0, 1].map(|j| Player::new(profile(kind).unwrap(), j)), Rng::new(1));
        stage::setup(&mut m, 0);
        m.flaws = flaws;
        let p = &mut m.players[1];
        (p.state, p.substate) = (state, substate);
        m
    }

    #[test]
    fn chaque_erreur_a_son_bit() {
        assert!((Flaw::SuperSheet as u32) < u32::BITS);
        assert!(Flaws::ALL.has(Flaw::FrozenPlayer) && Flaws::ALL.has(Flaw::SuperSheet));
        assert!(!Flaws::NONE.has(Flaw::FrozenPlayer));
    }

    #[test]
    fn la_courbe_de_la_ruee_part_vers_l_adversaire() {
        for (flaws, forward) in [(Flaws::NONE, true), (Flaws::ALL, false)] {
            let mut m = acting(2, 0x67, 0, flaws);
            while m.disc.state != 2 {
                control(&mut m, 1);
                assert!(m.players[1].substate < 60);
            }
            assert_eq!((m.disc.vx < 0.0, m.disc.momentum[0] < 0.0), (forward, forward));
        }
    }

    #[test]
    fn le_mur_des_rayons_part_vers_l_adversaire() {
        for (flaws, vx) in [(Flaws::NONE, -5.0), (Flaws::ALL, 5.0)] {
            let mut m = acting(9, 0xab, 0xa, flaws);
            control(&mut m, 1);
            assert_eq!((m.disc.state, m.disc.vx), (0x92, vx));
        }
    }

    #[test]
    fn les_tirs_en_tenue_ont_leur_cri() {
        let heard = |kind, flaws| {
            let mut m = acting(kind, 100, 0, flaws);
            let mut sounds = Vec::new();
            for _ in 0..12 {
                control(&mut m, 1);
                sounds.extend(m.sounds.flush());
            }
            sounds
        };
        for (kind, cries) in [(4, [0x95, 0x96]), (5, [0xb4, 0xb5]), (7, [0x1fd, 0x1fc]), (8, [0x21d, 0x21c])] {
            let cried = |flaws| heard(kind, flaws).iter().any(|s| cries.contains(s));
            assert!(cried(Flaws::NONE) && !cried(Flaws::ALL), "sorte {kind}");
        }
    }

    #[test]
    fn les_coups_allument_la_trainee_de_leur_auteur() {
        for (flaws, lit) in [(Flaws::NONE, [false, true]), (Flaws::ALL, [true, false])] {
            let mut m = acting(8, 0, 0, flaws);
            m.mark_trail(1, 8);
            assert_eq!(m.trail_on, lit);
        }
    }

    #[test]
    fn les_traits_du_disque_teleguide_vivent_pour_les_deux_joueurs() {
        for (flaws, left) in [(Flaws::NONE, 1), (Flaws::ALL, 0)] {
            let mut m = acting(2, 0, 0, flaws);
            m.disc.state = 0x72;
            m.fx_spawn(0x23, 0, 90.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0);
            m.age_effects();
            assert_eq!(m.fx.each_mut(0x23, effects::SCENE).count(), left);
        }
    }
}
