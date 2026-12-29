//! Le disque principal (`match + 0x2c10`), la structure `MainDisc` de Ghidra.
//! Ses ~79 états (`state`) sont la machine de `FUN_0042b8c0` (transitions) et
//! `FUN_0043ad80` (physique) ; les cerveaux des joueurs lisent et écrivent ces
//! mêmes champs (rattrapage, lancers, coups reçus).

/// Le disque : son bloc dans le jeu, décalages par champ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disc {
    /// `+0x00..+0x08` : position au sol et hauteur (négative en l'air).
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// `+0x10` : l'avance propre des coups de la sorte 5, posée à ±2 par
    /// certains supers : la dérive en x de la spirale (`0x81`), le quart de
    /// la période du créneau (`0x82`), en images.
    pub field_10: f32,
    /// `+0x14` : retirée de `vz` chaque image en vol ; 0 au sol.
    pub gravity: f32,
    /// `+0x18..+0x20` : vitesse.
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    /// `+0x24` : la hitbox (gauche, haut, droite, bas), `±18` autour de x, y ;
    /// mise à zéro quand le disque n'est plus rattrapable.
    pub hitbox: [i32; 4],
    /// `+0x34` : l'état (0 repos, 6 tenu…).
    pub state: i32,
    /// `+0x38..+0x40` : la quantité de mouvement, transmise au joueur qui le
    /// rattrape ou qu'il touche.
    pub momentum: [f32; 3],
    /// `+0x44` : compteur de l'état courant (dont l'état posé `0x16`).
    pub settle_timer: i32,
    /// `+0x4c..+0x54` : le vol courbe (angle, pas de l'angle, vitesse).
    pub spin_angle: f32,
    pub spin_rate: f32,
    pub spin_speed: f32,
    /// `+0x58` : posé à 2 par les lancers courbes, où son rôle n'est pas
    /// établi ; la part de l'élan gardée par le rebond du disque `0x83`.
    pub field_58: f32,
    /// `+0x48` : 1 dans plusieurs états de vol ou de super, 0 au sol : le
    /// dessin du match pose alors le repère d'atterrissage (et prévoit sa
    /// position, [`crate::engine::frame::drawn`]).
    pub landing_marker: i32,
    /// `+0x5c` : quand il est posé, un joueur touché ne renvoie pas le
    /// disque (`jet_get_hit`) ; rôle complet non établi.
    pub field_5c: bool,
    /// `+0x5d` : le disque n'a pas d'ombre (le dessin du match la saute) ;
    /// posé au repos et pendant certains supers.
    pub no_shadow: bool,
    /// `+0x5e` : 1 dans les états spéciaux, où le disque ne se rattrape pas.
    pub uncatchable: bool,
    /// `+0x5f` : quand il est posé, la parade (`0x32`) ne renvoie pas le
    /// disque ; rôle complet non établi.
    pub field_5f: bool,
}

impl Disc {
    /// Le disque d'un match neuf (`FUN_0040c220`) : au repos à sa hauteur de
    /// sol (`z = −10`), avec la gravité du vol et une quantité de mouvement
    /// verticale de 10.
    pub fn new() -> Disc {
        Disc {
            z: -10.0,
            gravity: 0.7,
            momentum: [0.0, 0.0, 10.0],
            ..Disc::default()
        }
    }
}
