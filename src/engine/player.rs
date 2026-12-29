//! Le bloc joueur (`0x15e8` octets, à `match + 8 + j·0x15e8`), commun aux neuf
//! sortes. Les offsets donnés ici sont ceux de la structure `Player` de Ghidra
//! (comptés depuis `match + 8 + j·0x15e8`) ; `docs/moteur.md` les compte depuis
//! `match + j·0x15e8`, soit 8 de plus.

use super::fighter::Profile;
use crate::input::Buttons;

/// Taille de l'anneau d'historique des commandes : 60 images.
pub const RING: usize = 0x3c;

/// Le masque de direction rangé dans l'anneau : `haut 2 | bas 4 | gauche 8 |
/// droite 0x10`, ou 1 si aucune direction n'est tenue.
pub fn dir_mask(b: &Buttons) -> i32 {
    let m = (if b.up { 2 } else { 0 })
        | (if b.down { 4 } else { 0 })
        | (if b.left { 8 } else { 0 })
        | (if b.right { 0x10 } else { 0 });
    if m == 0 { 1 } else { m }
}

/// Un bloc de commande (`0xf8` octets) : une séquence de masques, du plus
/// ancien au plus récent, à retrouver dans les `window` dernières images.
/// Chaque sorte remplit ses blocs à son initialisation (jet :
/// `FUN_005346c0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandBlock {
    /// `+4` : la fenêtre, en images.
    pub window: i32,
    /// `+8…` : les masques (leur nombre est en `+0`).
    pub seq: &'static [i32],
}

/// Un bloc vide (une sorte qui en remplit moins de huit).
pub const NO_COMMAND: CommandBlock = CommandBlock {
    window: 0,
    seq: &[],
};

/// Ce que rend un scan reconnu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    /// `local_14` : la profondeur dans l'anneau où le plus ancien élément a
    /// été trouvé (0 = l'image courante).
    pub depth: i32,
    /// `local_c` : la profondeur du dernier élément trouvé par son masque de
    /// boutons. Les blocs qui le lisent (les lancers courbes) finissent tous
    /// par un bouton ; à défaut il reste à 0.
    pub button_depth: i32,
}

/// Un joueur : son bloc dans le jeu (décalages par champ), plus son profil
/// de sorte.
#[derive(Clone, Debug)]
pub struct Player {
    /// Ce qui distingue sa sorte dans le moteur commun (hors du bloc du jeu).
    pub profile: &'static Profile,
    /// `+0x00` : la sorte, 1..9.
    pub kind: i32,
    /// `+0x04..+0x0c` : position au sol et hauteur (négative en l'air).
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// `+0x10`, `+0x14` : vitesse de commande.
    pub vx: f32,
    pub vy: f32,
    /// `+0x18` : l'élan vertical des sauts (12 sur place, 11,5 en avançant),
    /// retiré de `z` chaque image par la physique.
    pub speed: f32,
    /// `+0x1c` : la boîte de corps (gauche, haut, droite, bas), recalculée
    /// chaque image depuis x et y.
    pub body_box: [i32; 4],
    /// `+0x2c` : la boîte de rattrapage (`x ± 40`, `y − 50 .. y + 37` à l'état
    /// prêt), testée contre la hitbox du disque.
    pub catch_box: [i32; 4],
    /// `+0x3c` : la boîte de portée (`x ± 30`, `y ± 30`), qui tient le joueur
    /// dans son camp.
    pub reach_box: [i32; 4],
    /// `+0x4c` : compteur d'animation, `+= 0,01` par image ; c'est aussi la
    /// jauge que paient les coups spéciaux, bornée à [0, 100] par la physique.
    pub anim_phase: f32,
    /// `+0x50` : la jauge rapportée à 1 (`anim_phase / 100`).
    pub gauge: f32,
    /// `+0x54` : l'état (la machine à états de la sorte).
    pub state: i32,
    /// `+0x58..+0x60` : quantité de mouvement reçue ; `knock_x` sert aussi
    /// d'angle de déplacement dans plusieurs états.
    pub knock_x: f32,
    pub knock_y: f32,
    pub knock_z: f32,
    /// `+0x6a` : une zone interdite occupe le camp du joueur 1
    /// ([`crate::engine::obstacles::Kind::Zone`]) ; le joueur 0 n'est jamais
    /// averti de la sienne.
    pub zone_in_camp: bool,
    /// `+0x6b` : remis à zéro en tête du cerveau ; rôle non établi.
    pub field_6b: bool,
    /// `+0x6c` : la sorte 6 est en surrégime (son coup ↓↑C) : l'adversaire
    /// saute une image sur deux, et sa jauge à elle reste vide.
    pub overdrive: bool,
    /// `+0x90` : les images de surrégime qui restent.
    pub overdrive_timer: i32,
    /// `+0x6d` : la sorte 4 est sous tension (son coup ↓↑C en saut) : sa
    /// jauge reste pleine, et elle s'entoure d'éclairs.
    pub powered: bool,
    /// `+0x94` : les images de tension qui restent.
    pub power_timer: i32,
    /// `+0x98` : le sous-compteur de l'état.
    pub substate: i32,
    /// `+0x9c` : l'échelle du corps ; en tenue, c'est la charge (1,0 → 2,2).
    pub facing_scale: f32,
    /// `+0xa0..+0xa2` : A, B, C déjà tenus (pour n'encoder que leur front).
    pub held: [bool; 3],
    /// `+0xa4` : les blocs de commande de la sorte.
    pub commands: &'static [CommandBlock],
    /// `+0x1404` : l'anneau des masques de direction.
    pub ring_dir: [i32; RING],
    /// `+0x1408` : l'anneau des masques de boutons.
    pub ring_btn: [i32; RING],
    /// `+0x15e4` : le code de super, copié de l'état du disque au rattrapage.
    pub super_code: i32,
}

impl Player {
    /// Le joueur `j` (0 ou 1) de la sorte décrite par `profile`, avec les
    /// commandes de son côté.
    pub fn new(profile: &'static Profile, j: usize) -> Player {
        Player {
            profile,
            kind: profile.kind,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            speed: 0.0,
            body_box: [0; 4],
            catch_box: [0; 4],
            reach_box: [0; 4],
            anim_phase: 0.0,
            gauge: 0.0,
            state: 0,
            knock_x: 0.0,
            knock_y: 0.0,
            knock_z: 0.0,
            zone_in_camp: false,
            field_6b: false,
            overdrive: false,
            overdrive_timer: 0,
            powered: false,
            power_timer: 0,
            substate: 0,
            facing_scale: 0.0,
            held: [false; 3],
            commands: profile.commands[j],
            ring_dir: [0; RING],
            ring_btn: [0; RING],
            super_code: 0,
        }
    }

    /// Range les entrées de l'image à la place `cursor` de l'anneau : la
    /// direction, et les boutons en front montant (en tête de `resolve_move`).
    pub fn record(&mut self, input: &Buttons, cursor: usize) {
        let pressed = [input.a, input.b, input.c];
        for (held, down) in self.held.iter_mut().zip(pressed) {
            if !down {
                *held = false;
            }
        }
        self.ring_dir[cursor] = dir_mask(input);
        let mut buttons = 0;
        for ((held, down), bit) in self.held.iter().zip(pressed).zip([0x20, 0x40, 0x60]) {
            if !held && down {
                buttons |= bit;
            }
        }
        self.ring_btn[cursor] = buttons;
        for (held, down) in self.held.iter_mut().zip(pressed) {
            if down {
                *held = true;
            }
        }
    }

    /// Cherche le bloc `block` dans l'anneau, la place courante étant
    /// `cursor` : chaque élément, du plus récent au plus ancien, doit être
    /// retrouvé (par la direction ou par les boutons d'une image) avant la
    /// fin de la fenêtre. La profondeur n'est jamais remise à zéro d'un
    /// élément au suivant : deux éléments consécutifs peuvent tomber sur la
    /// même image. Une fenêtre plus longue que l'anneau (80 images) y repasse,
    /// mais jamais avant sa première place : le jeu lit alors, devant lui, des
    /// blocs vides.
    pub fn scan(&self, block: usize, cursor: usize) -> Option<Found> {
        self.scan_within(block, cursor, self.commands[block].window)
    }

    /// [`Player::scan`] dans une fenêtre imposée, et non celle du bloc.
    pub fn scan_within(&self, block: usize, cursor: usize, window: i32) -> Option<Found> {
        let b = &self.commands[block];
        let mut depth = 0;
        let mut button_depth = 0;
        for &element in b.seq.iter().rev() {
            loop {
                if depth >= window {
                    return None;
                }
                let at = (cursor + RING).checked_sub(depth as usize)? % RING;
                if self.ring_dir[at] == element {
                    break;
                }
                if self.ring_btn[at] == element {
                    button_depth = depth;
                    break;
                }
                depth += 1;
            }
        }
        if b.seq.is_empty() {
            return None;
        }
        Some(Found {
            depth,
            button_depth,
        })
    }

    /// Efface les deux anneaux, directions et boutons.
    pub fn clear_rings(&mut self) {
        self.ring_dir = [0; RING];
        self.ring_btn = [0; RING];
    }

    /// `FUN_004960c0` : efface l'anneau des boutons, pour qu'une commande
    /// reconnue ne le soit pas une seconde fois.
    pub fn clear_buttons(&mut self) {
        self.ring_btn = [0; RING];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: CommandBlock = CommandBlock {
        window: 10,
        seq: &[0x40],
    };
    const DOWN_UP_C: CommandBlock = CommandBlock {
        window: 20,
        seq: &[4, 2, 0x60],
    };

    fn player() -> Player {
        let mut p = Player::new(&crate::engine::jet::PROFILE, 0);
        p.commands = &[B, DOWN_UP_C];
        p
    }

    #[test]
    fn un_bouton_n_est_encode_qu_a_son_front() {
        let mut p = player();
        let b = Buttons {
            b: true,
            ..Buttons::default()
        };
        p.record(&b, 0);
        p.record(&b, 1);
        assert_eq!(p.ring_btn[0], 0x40);
        assert_eq!(p.ring_btn[1], 0, "tenu : pas de nouveau front");
        assert_eq!(p.ring_dir[0], 1, "aucune direction : neutre");
    }

    #[test]
    fn une_sequence_se_lit_a_rebours() {
        let mut p = player();
        let frames = [
            Buttons {
                down: true,
                ..Buttons::default()
            },
            Buttons {
                up: true,
                ..Buttons::default()
            },
            Buttons {
                c: true,
                ..Buttons::default()
            },
        ];
        for (i, f) in frames.iter().enumerate() {
            p.record(f, i);
        }
        let found = p.scan(1, 2).expect("↓ ↑ C reconnu");
        assert_eq!(found.depth, 2, "le ↓ est deux images plus tôt");
        assert_eq!(found.button_depth, 0, "le C est sur l'image courante");
        assert!(p.scan(0, 2).is_none(), "pas de B");
    }

    #[test]
    fn hors_fenetre_rien_n_est_reconnu() {
        let mut p = player();
        p.record(
            &Buttons {
                b: true,
                ..Buttons::default()
            },
            0,
        );
        for i in 1..=10 {
            p.record(&Buttons::default(), i);
        }
        assert!(
            p.scan(0, 9).is_some(),
            "9 images plus tard : encore dans la fenêtre"
        );
        assert!(p.scan(0, 10).is_none(), "10 images plus tard : sorti");
    }
}
