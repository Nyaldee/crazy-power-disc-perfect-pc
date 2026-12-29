//! Le moteur commun des combattants. Le jeu en a une copie par sorte (jet :
//! le cerveau `FUN_005349b0`, sa lecture des entrées `resolve_move`
//! (`FUN_00548ee0`), son coup reçu `FUN_00544ed0`, sa physique
//! `FUN_005457d0`, et leurs miroirs pour le joueur 1), toutes bâties sur le
//! même modèle : les états prêts, la marche, le saut, les plongeons, les
//! lancers, les rattrapages, le super et les poses s'y retrouvent, avec les
//! constantes et quelques retouches propres à chaque sorte. Elles sont
//! transcrites ici une seule fois ; ce qui distingue une sorte est dans son
//! [`Profile`], et ses coups spéciaux dans son propre module.
//!
//! Le miroir du joueur 1 n'est pas parfait : chaque écart que le jeu fait
//! entre les deux joueurs est repris, signalé là où il se trouve, sauf les
//! erreurs que corrige [`super::flaws`]. Le joueur 0
//! attaque vers la droite, le joueur 1 vers la gauche ; les états de direction
//! (marche, saut, plongeon) restent ceux de l'écran.

pub mod brain;
pub mod hit;
pub mod moves;
pub mod physics;
mod profile;
pub mod receive;
pub mod resolve;
pub mod strikes;
pub mod throws;

pub use profile::*;

use super::Match;
use crate::input::Buttons;

/// Les blocs de commande d'un joueur, par leur rôle dans `resolve_move`.
pub const CMD_B: usize = 0;
pub const CMD_A: usize = 1;
pub const CMD_CURVE_UP: usize = 2;
pub const CMD_CURVE_DOWN: usize = 3;
pub const CMD_C: usize = 4;
/// Les deux commandes de coups spéciaux, que chaque sorte remplit à sa
/// façon (jet : ↓↑C et ←→C ; la sorte 2 : ←→C et ↑↓C).
pub const CMD_SPECIAL_1: usize = 5;
pub const CMD_SPECIAL_2: usize = 6;
/// La troisième commande de coup spécial, propre aux sortes 5, 6 et 9 (←→C) ;
/// puis les deux de plus de la sorte 6 (↓↑C et le tour →↑←↓→C), dont la
/// sorte 9 n'a que la première place (son tour →↑←↓→C).
pub const CMD_SPECIAL_3: usize = 7;
pub const CMD_SPECIAL_4: usize = 8;
pub const CMD_SPECIAL_5: usize = 9;

/// Le profil de la sorte `kind` (1 à 9).
pub fn profile(kind: i32) -> Option<&'static Profile> {
    match kind {
        1 => Some(&super::jet::PROFILE),
        2 => Some(&super::kind2::PROFILE),
        3 => Some(&super::kind3::PROFILE),
        4 => Some(&super::kind4::PROFILE),
        5 => Some(&super::kind5::PROFILE),
        6 => Some(&super::kind6::PROFILE),
        7 => Some(&super::kind7::PROFILE),
        8 => Some(&super::kind8::PROFILE),
        9 => Some(&super::kind9::PROFILE),
        _ => None,
    }
}

/// Le profil du joueur `j`.
pub fn profile_of(m: &Match, j: usize) -> &'static Profile {
    m.players[j].profile
}

/// Le sens dans lequel attaque le joueur `j` : 1 vers la droite (joueur 0),
/// −1 vers la gauche (joueur 1).
pub fn side(j: usize) -> f32 {
    if j == 0 { 1.0 } else { -1.0 }
}

/// La direction tenue vers l'adversaire.
fn forward(input: &Buttons, j: usize) -> bool {
    if j == 0 { input.right } else { input.left }
}

/// La direction tenue vers son propre but.
fn back(input: &Buttons, j: usize) -> bool {
    if j == 0 { input.left } else { input.right }
}

/// La variante de coup de l'ordinateur, quand c'est lui qui joue le joueur
/// `j` : là où un joueur humain est lu dans ses directions, le cerveau
/// ordinateur lit [`Match::ai_move`].
pub fn cpu_move(m: &Match, j: usize) -> Option<i32> {
    (j == 1 && m.p1_cpu).then_some(m.ai_move)
}

/// La direction d'un coup qui ne connaît que le haut, le bas ou tout droit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tilt {
    Up,
    Down,
    Straight,
}

/// Haut ou bas tenu ; l'ordinateur : 1 le haut, 2 le bas.
pub fn tilt(m: &Match, j: usize) -> Tilt {
    if let Some(choice) = cpu_move(m, j) {
        return match choice {
            1 => Tilt::Up,
            2 => Tilt::Down,
            _ => Tilt::Straight,
        };
    }
    let input = &m.input[j];
    if input.up {
        Tilt::Up
    } else if input.down {
        Tilt::Down
    } else {
        Tilt::Straight
    }
}

/// Le coup, qui ne part que vers le haut ou le bas, va-t-il vers le haut ?
/// L'ordinateur le dit par sa variante (1 le haut) ; le joueur par la
/// direction tenue, sinon au hasard.
pub fn tilts_up(m: &mut Match, j: usize) -> bool {
    if cpu_move(m, j).is_some() {
        return tilt(m, j) == Tilt::Up;
    }
    match tilt(m, j) {
        Tilt::Up => true,
        Tilt::Down => false,
        Tilt::Straight => m.rand_mod(2) == 0,
    }
}

/// La lecture des entrées de l'état courant : `resolve_move` pour un joueur
/// humain, la décision de l'ordinateur pour le joueur 1 en ARCADE.
pub fn decide(m: &mut Match, mode: i32, j: usize) {
    if j == 1 && m.p1_cpu {
        crate::engine::ai::decide(m, mode, j);
    } else {
        resolve::resolve_move(m, mode, j);
    }
}

/// [`decide`] pour un état où l'ordinateur suit une autre tranche de sa
/// décision que le mode lu pour un joueur : `human` pour le joueur, `cpu`
/// pour l'ordinateur.
pub fn decide_as(m: &mut Match, human: i32, cpu: i32, j: usize) {
    let mode = if cpu_move(m, j).is_some() { cpu } else { human };
    decide(m, mode, j);
}

/// Un effet typé du joueur `j` : `fx_emit` pour le joueur 0, son double
/// `FUN_0046f410` pour le joueur 1.
#[allow(clippy::too_many_arguments)]
pub fn fx(
    m: &mut Match,
    j: usize,
    kind: u8,
    tag: u8,
    p4: f32,
    x: f32,
    y: f32,
    z: f32,
    p8: f32,
    p9: f32,
    p10: f32,
    p11: f32,
) {
    if j == 0 {
        m.fx_emit(kind, tag, p4, x, y, z, p8, p9, p10, p11);
    } else {
        m.fx_emit_p1(kind, tag, p4, x, y, z, p8, p9, p10, p11);
    }
}
