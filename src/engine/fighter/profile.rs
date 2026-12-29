//! Le profil d'une sorte de combattant : tout ce qui la distingue dans le
//! moteur commun, constantes et écarts de structure nommés. Là où le jeu
//! traite ses deux joueurs différemment, le champ est un tableau `[_; 2]`,
//! joueur 0 puis joueur 1.

#[cfg(doc)]
use crate::engine::flaws::Flaw;
use core::ops::Range;

use super::super::Match;
use super::Tilt;
use super::super::player::CommandBlock;
use crate::input::Buttons;

/// Une boîte posée autour du joueur : ses bords gauche, haut, droit et bas,
/// rapportés à sa position tronquée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Around {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Around {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Around {
            left,
            top,
            right,
            bottom,
        }
    }

    /// La boîte autour du point `(x, y)`.
    pub fn at(self, x: f32, y: f32) -> [i32; 4] {
        let (x, y) = (x as i32, y as i32);
        [x + self.left, y + self.top, x + self.right, y + self.bottom]
    }
}

/// Ce qui distingue une sorte de combattant dans le moteur commun.
pub struct Profile {
    /// La sorte, 1..9.
    pub kind: i32,
    /// Les blocs de commande de chaque joueur (le joueur 1 a gauche et droite
    /// échangées) : huit, dix pour les sortes 5 et 9, onze pour la sorte 6.
    pub commands: [&'static [CommandBlock]; 2],
    /// La boîte de corps, celle que le disque touche.
    pub body_box: Around,
    /// La boîte de portée, qui tient le joueur dans son camp.
    pub reach_box: Around,
    pub ready: Ready,
    pub catch: Catch,
    pub jump: Jump,
    /// Le plongeon commun ; `None` pour une sorte qui a le sien dans ses
    /// coups ([`Moves::brain`]).
    pub dive: Option<Dive>,
    /// La traînée du plongeon du joueur 1.
    pub p1_dive_trail: P1DiveTrail,
    pub resolve: Resolve,
    pub charge: Charge,
    pub voices: Voices,
    pub throws: Throws,
    pub receive: Receive,
    /// L'éclat de la pose gagnante ; `None` pour une sorte qui n'en a pas, ou
    /// qui a ses poses dans ses coups.
    pub pose: Option<Pose>,
    pub physics: Physics,
    /// La traînée que le joueur porte à chaque image, même sans frapper
    /// (sorte 6) : sa longueur.
    pub constant_trail: Option<i32>,
    /// Les coups du joueur 1 allument la traînée du joueur 0, et non la
    /// sienne (sortes 7 à 9, [`Flaw::TrailOwner`]).
    pub p1_marks_p0_trail: bool,
    /// Les coups propres à la sorte.
    pub moves: Moves,
    pub cpu: Cpu,
}

/// Sa sorte suffit : le reste ne change jamais.
impl std::fmt::Debug for Profile {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Profile({})", self.kind)
    }
}

/// Les états propres à une sorte, hors du moteur commun.
#[derive(Debug)]
pub struct Moves {
    /// Dans le cerveau : `None` si l'état n'est pas à elle, sinon vrai si le
    /// cerveau ordinateur s'arrête là, sans sa fin.
    pub brain: fn(&mut Match, usize) -> Option<bool>,
    /// Dans la physique : faux si l'état n'est pas à elle.
    pub physics: fn(&mut Match, usize) -> bool,
    /// Après l'image de l'état, sauf quand le cerveau s'y arrête : ce qui
    /// suit le joueur quel que soit son état.
    pub after: Option<fn(&mut Match, usize)>,
    /// Dans la lecture des entrées, avant les commandes communes : les
    /// commandes des coups spéciaux, pour le mode, le joueur `j` et
    /// l'exemplaire `owner`. `None` si aucune n'est reconnue, sinon vrai si
    /// l'anneau des boutons doit être effacé.
    pub commands: fn(&mut Match, i32, usize, usize, &Buttons) -> Option<bool>,
}

/// La décision de l'ordinateur ([`crate::engine::ai`]) : ce qui distingue
/// celle de la sorte. Ses vitesses, ses boîtes et ses relances sont celles
/// du joueur ([`Resolve`], [`Ready::catch_box`], [`Parry::catch_box`]).
#[derive(Debug)]
pub struct Cpu {
    /// Toutes les 240 images, le mode d'attente au fond se tire en deux
    /// fois, sur `niveau × 5 + back_odds[0]` puis `niveau × 2 +
    /// back_odds[1]` centièmes.
    pub back_odds: [i32; 2],
    /// Le saut vise un disque prévu entre ces deux hauteurs, bornes
    /// exclues : la plus basse, puis la plus haute.
    pub jump_band: [f32; 2],
    /// Les marges ajoutées à la boîte de rattrapage pour viser un disque à
    /// sauter : à gauche, à droite, en haut, en bas.
    pub jump_margin: [f32; 4],
    /// En deçà de cette distance du disque prévu, le plongeon droit sur lui
    /// laisse place au plongeon lointain.
    pub near_dive: f32,
    /// Le second plongeon, vers un disque qui vient.
    pub follow_dive: FollowDive,
    /// Le plongeon prolongé en saut, sur un disque haut qui retombe : les
    /// distances minimale et maximale, et la hauteur (moins un dixième de la
    /// distance) que le disque ne doit pas dépasser.
    pub dive_leap: [f32; 3],
    /// La marche vers le point de chute du disque s'arrête à cette distance,
    /// sur chaque axe.
    pub landing_reach: f32,
    /// Le mode d'attente vise cette distance devant sa ligne de but.
    pub wait_line: f32,
    /// Tant que c'est vrai, l'ordinateur ne décide rien.
    pub waits: Option<fn(&Match) -> bool>,
    /// En tenue, les coups spéciaux se tentent même quand l'ordinateur lobe ;
    /// sinon seulement à la place du lob.
    pub hold_specials_first: bool,
    /// En tenue, le lob et le super choisis sont remplacés aussitôt par la
    /// direction d'un lancer (sortes 1 et 2) ; sinon la décision s'arrête là.
    pub hold_runs_on: bool,
    /// À l'état prêt, avant le saut : rend vrai si un coup est joué.
    pub ready: fn(&mut Match, usize, i32) -> bool,
    /// Le disque prévu trop haut pour le saut : rend vrai si l'ordinateur
    /// s'en occupe ; sinon, il saute près de l'adversaire.
    pub high_disc: Option<fn(&mut Match, usize, i32) -> bool>,
    /// Le saut devant un adversaire qui a rattrapé en l'air y prévoit un
    /// coup.
    pub close_jump: Option<fn(&mut Match, usize)>,
    /// Au rattrapage puis en tenue, quand l'ordinateur n'a pas son super :
    /// rend vrai si un coup est joué.
    pub catch: Option<fn(&mut Match, usize) -> bool>,
    pub hold: fn(&mut Match, usize) -> bool,
    /// Le mode `< 0x29`, le saut.
    pub jump: fn(&mut Match, usize, i32),
    /// Les modes `0x3d` et au-delà, ceux des coups propres à la sorte.
    pub moves: Option<fn(&mut Match, i32, usize)>,
}

/// Le second plongeon de l'état prêt, vers un disque qui vient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FollowDive {
    /// Vers le disque prévu six images plus loin, à `reach` ou plus, en vol
    /// sous 15 de hauteur. `remeasures` : la distance se mesure sur cette
    /// prévision, et non sur celle du premier plongeon.
    Ahead { reach: f32, remeasures: bool },
    /// Vers l'ombre d'un disque qui tombe, à 50 ou plus.
    Shadow,
}

/// La lecture des entrées (`resolve_move`).
#[derive(Debug)]
pub struct Resolve {
    /// La vitesse de la marche (états 1..8).
    pub run_speed: f32,
    /// L'élan vertical du saut (B), sur place puis en avançant.
    pub jump_lift: [f32; 2],
    /// La vitesse au sol du saut, puis celle du plongeon (A).
    pub jump_speed: f32,
    pub dive_speed: f32,
    /// La relance depuis un rattrapage garde cette part de la quantité de
    /// mouvement du disque, et gagne cet élan vertical.
    pub relaunch_keep: f32,
    pub relaunch_lift: f32,
    /// La charge au-delà de laquelle A ne lance plus le super.
    pub super_limit: f32,
    /// La vitesse de la ruée.
    pub dash_speed: f32,
    /// Les modes du plongeon dirigé, son cône (en degrés de part et d'autre
    /// de la course), sa vitesse et son élan vertical.
    pub steer_modes: Range<i32>,
    pub steer_cone: f32,
    pub steer_speed: f32,
    pub steer_lift: f32,
    /// Le plané ouvert en fin de saut arrête le joueur (vitesses à zéro).
    pub glide_halts: [bool; 2],
    /// L'état du coup spécial de la tenue (C, 30 de jauge).
    pub hold_special: i32,
    /// L'échelle que pose ce coup spécial, si la sorte en pose une.
    pub special_scale: Option<[f32; 2]>,
    /// Le joueur 1 paie la jauge de la courbe basse avant de borner la
    /// charge, et non après.
    pub p1_curve_pays_first: bool,
    /// S'arrêter de marcher garde le sous-compteur (sortes 3 à 6) : l'état
    /// prêt reprend l'animation où la marche l'a laissée.
    pub stop_keeps_substate: bool,
}

/// L'état prêt `0`, la marche `1..8` et la reprise `10`.
#[derive(Debug)]
pub struct Ready {
    /// La boîte de rattrapage, aussi celle du début du saut.
    pub catch_box: Around,
    /// L'état prêt arrête le joueur (vitesses remises à zéro).
    pub halts: bool,
    /// Le dernier sous-état du cycle de l'état prêt, puis de la marche ;
    /// `None` : le sous-état compte sans reboucler.
    pub idle_cycle: Option<i32>,
    pub run_cycle: Option<i32>,
    /// La part de la quantité de mouvement du disque que le rattrapage
    /// transmet au joueur, à l'arrêt puis en marche.
    pub idle_push: f32,
    pub run_push: f32,
    /// Le dernier sous-état de la reprise, avant l'état prêt.
    pub recovery: i32,
}

/// Ce qui est commun aux rattrapages.
#[derive(Debug)]
pub struct Catch {
    /// Le facteur qui fait de la quantité de mouvement du disque la durée
    /// de la poussée.
    pub push_scale: f32,
    /// L'élan que prend le compteur d'animation au rattrapage, par unité de
    /// vitesse du disque : à l'état prêt, en marche, en saut.
    pub anim_rates: [f32; 3],
    /// D'où partent les étincelles du rattrapage, pour chaque joueur.
    pub spray: [CatchSpray; 2],
    /// Les deux éclats du joueur 1 restent à sa droite, à l'état prêt
    /// ([`Flaw::Flair`]).
    pub p1_ready_sparks_stay: bool,
}

/// Le côté d'où partent les étincelles et les particules d'un rattrapage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatchSpray {
    /// De 40 à droite du joueur.
    Right,
    /// De 40 à gauche.
    Left,
    /// De 40 à gauche, à l'envers : vitesses négatives, angles toujours
    /// tirés de 90° à 270°, et sans suivre la hauteur du disque en l'air.
    LeftReversed,
    /// De même depuis 40 à droite, les angles tirés de −90° à 90°.
    RightReversed,
    /// De 40 à gauche, vers la gauche : les angles tirés de 90° à 270°, et la
    /// hauteur du disque suivie en miroir.
    LeftOutward,
}

/// Le saut `0xb..0x13` (B).
#[derive(Debug)]
pub struct Jump {
    /// Les premières images, où la boîte de rattrapage suit le joueur.
    pub catch_frames: i32,
    /// La lecture des entrées : `early_mode` pendant `early_frames` images,
    /// puis `late_mode`.
    pub early_frames: i32,
    pub early_mode: i32,
    pub late_mode: i32,
    /// Le sous-état avance après le rattrapage ou le coup reçu de l'image,
    /// et non avant.
    pub counts_late: bool,
    /// La part de la quantité de mouvement du disque rattrapé en l'air
    /// ajoutée à la vitesse, sur chaque axe (le dernier : `speed`).
    pub catch_momentum: [f32; 3],
    pub p1_flash: JumpFlash,
    /// Le plané qui prolonge le saut, chez les sortes qui planent.
    pub glide: Option<Glide>,
    /// L'état et le sous-état où reprend le saut après la relance A
    /// (`0x2d`) et l'attente en l'air (99).
    pub resume: (i32, i32),
}

/// Le plané : passé le sous-état `after`, le saut continue en `0x14` (en
/// reculant) ou en `9`, jusqu'à ce que la physique le pose.
#[derive(Debug)]
pub struct Glide {
    pub after: i32,
    pub steering: Steering,
    pub ways: GlideWays,
}

/// L'état où plane le joueur selon qu'il recule ou avance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlideWays {
    /// En `0x14` en reculant, en `9` en avançant.
    Mirrored,
    /// De même pour le joueur 0 ; l'inverse pour le joueur 1.
    P1Swapped,
    /// Toujours en `9`.
    Single,
}

/// Le flash du rattrapage en l'air du joueur 1, en miroir sans [`Flaw::Flair`] ; celui du joueur 0 est
/// devant lui, 10 plus bas que sa position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpFlash {
    /// Comme celui du joueur 0, en miroir.
    Mirrored,
    /// Devant lui, 20 plus haut.
    Raised,
    /// Derrière lui, et 20 plus haut.
    Behind,
}

/// Ce que lit le plané.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Steering {
    /// Il compte son image, sur un cycle qui reboucle après ce sous-état s'il
    /// y en a un, puis lit le mode `0x1f`.
    Cycle(Option<i32>),
    /// Il lit ce mode, puis compte son image.
    Mode(i32),
}

/// Le plongeon `0x15..0x1c` (A).
#[derive(Debug)]
pub struct Dive {
    /// La lecture des entrées des dix premières images.
    pub mode: i32,
    /// Le sous-état où le plongeon finit, en reprise.
    pub frames: i32,
    /// Les sous-états où le joueur peut être touché, pour chaque joueur.
    pub vulnerable: [Range<i32>; 2],
    /// La boîte de rattrapage de chaque direction, de `0x15` à `0x1c`, et le
    /// sous-état où elle se ferme.
    pub catch_boxes: [Around; 8],
    pub catch_until: i32,
    /// L'élan pris par le compteur d'animation au rattrapage.
    pub anim_rate: f32,
    /// Le freinage d'un plongeon vers son propre but qui rattrape.
    pub brake: f32,
    /// La réception (`0x37..0x3a`) de chaque direction.
    pub receptions: [i32; 8],
    /// La part de la quantité de mouvement ajoutée à la vitesse.
    pub push: f32,
    /// La sorte plonge en vrille : ce son toutes les huit images (le joueur 0
    /// seulement), et une poussière à chaque image.
    pub whirl: Option<u32>,
    /// Le joueur 1 est freiné, comme le joueur 0, quand il plonge vers la
    /// gauche : vers le filet, et non vers son but (sortes 7 à 9,
    /// [`Flaw::DiveBrake`]).
    pub p1_brakes_forward: bool,
}

/// Ce que la traînée du plongeon du joueur 1 a de propre. La poussière ne
/// diffère qu'avec [`Flaw::Flair`].
#[derive(Debug)]
pub struct P1DiveTrail {
    /// Les plongeons dont les étincelles s'écartent en miroir de celles du
    /// joueur 0.
    pub mirrored: std::ops::RangeInclusive<i32>,
    /// La poussière part du mauvais côté dans les plongeons horizontaux.
    pub swaps_dust: bool,
    /// Le plongeon vers le bas (`0x18`) la pose trois fois.
    pub triples_dust: bool,
}

impl P1DiveTrail {
    /// Tous les plongeons qui vont en hauteur sont en miroir (sortes 1 et 2).
    pub const MIRRORED: P1DiveTrail = P1DiveTrail { mirrored: 0x17..=0x1c, swaps_dust: false, triples_dust: false };
    /// Les diagonales seules le sont (sortes 4 et 6).
    pub const DIAGONALS: P1DiveTrail = P1DiveTrail { mirrored: 0x19..=0x1c, ..Self::MIRRORED };
    /// Aucun ne l'est (sortes 7 à 9).
    #[allow(clippy::reversed_empty_ranges)]
    pub const SAME: P1DiveTrail = P1DiveTrail { mirrored: 1..=0, ..Self::MIRRORED };
}

/// La charge d'un lancer, portée par l'échelle de la pose (`facing_scale`).
#[derive(Debug)]
pub struct Charge {
    /// Le sous-état de la tenue où elle part ; l'échelle vaut 1 avant.
    pub starts: i32,
    /// L'échelle dont elle part, puis son maximum.
    pub base: f32,
    pub max: f32,
    /// Jusqu'à cette charge, le lancer est faible : cri court, traînée
    /// longue.
    pub weak: f32,
    /// L'échelle que laisse un lancer parti à charge 1.
    pub spent: f32,
}

/// Les voix de la sorte.
#[derive(Debug)]
pub struct Voices {
    /// Les sons communs, que certaines sortes remplacent.
    pub sounds: Sounds,
    /// Le cri d'un lancer à charge 1, l'une des deux au hasard.
    pub shout: [u32; 2],
    /// Le super crie aussi l'une de `shout`.
    pub super_shout: bool,
    /// La parade (`0x32`) de chaque joueur, puis la projection (`0x3c`).
    pub parry: [&'static [u32]; 2],
    pub knocked: u32,
    /// La victoire du match (`0xca`), l'une des deux au hasard.
    pub victory: [u32; 2],
}

/// Ce qui arrive au plongeon du joueur 1 contre le filet et contre sa ligne
/// de but : le jeu l'a écrit de trois façons.
#[derive(Debug)]
pub struct P1DiveWalls {
    /// L'état d'arrêt au filet, puis à la ligne de but.
    pub states: [i32; 2],
    /// Lequel des deux fait vibrer le filet : lui, ou la ligne de but.
    pub net_shakes: bool,
}

impl P1DiveWalls {
    /// Sortes 1, 2, 3 et 6 : le filet vibre quand on bute sur la ligne de but.
    pub const GOAL_SHAKES: P1DiveWalls = P1DiveWalls { states: [0x1e, 0x1f], net_shakes: false };
    /// Sortes 4, 5, 7 et 8.
    pub const NET_SHAKES: P1DiveWalls = P1DiveWalls { states: [0x1e, 0x1f], net_shakes: true };
    /// Sorte 9 : les deux états sont échangés.
    pub const SWAPPED: P1DiveWalls = P1DiveWalls { states: [0x1f, 0x1e], net_shakes: true };
}

/// Les sons des états communs.
#[derive(Debug)]
pub struct Sounds {
    /// Le lancer à forte charge, à faible charge, puis à charge 1.
    pub throw: [u32; 3],
    /// Le lancer de base et la relance B, pour chaque joueur.
    pub lob: [u32; 2],
    /// Le rattrapage.
    pub catch: u32,
    /// Le plongeon et la ruée.
    pub dash: u32,
    /// La réception d'un saut, puis la chute d'un joueur projeté.
    pub landing: u32,
    pub crash: u32,
}

/// Les sons de la plupart des sortes.
pub const SOUNDS: Sounds = Sounds {
    throw: [0, 1, 2],
    lob: [0x13; 2],
    catch: 5,
    dash: 4,
    landing: 3,
    crash: 7,
};

/// Les lancers depuis la tenue (`0x27..0x2b`), les relances depuis un
/// rattrapage en l'air (`0x2d`, `0x2e`) et le lâcher du super.
#[derive(Debug)]
pub struct Throws {
    /// Le cri des courbes et de la relance A coupe l'image avant la lecture
    /// des entrées (jet) ; sinon, après.
    pub shout_first: bool,
    pub p1_strays: P1Strays,
    pub lob: Lob,
    pub charged: ChargedThrow,
    pub high: HighThrow,
    pub curve: CurveThrow,
    pub snap: SnapThrow,
    /// La distance du disque devant le joueur au lâcher du super, au sol
    /// (`0x46`) puis en l'air (`0x47`), pour chaque joueur.
    pub super_reach: [[f32; 2]; 2],
    /// Le disque monte de tant, à l'écran, au lâcher du super au sol.
    pub super_rise: f32,
    /// Le disque du super en l'air part de tant plus haut que le joueur.
    pub super_air_rise: f32,
    /// Le sous-état où le super au sol se fige.
    pub super_linger_at: i32,
    /// Les éclats du super du joueur 1.
    pub p1_super_flair: SuperFlair,
    /// Le joueur 0 lit ses entrées pendant son super avec l'exemplaire de
    /// `resolve_move` de la sorte 9, qui a son propre anneau : le sien
    /// n'avance pas.
    pub p0_super_strays: bool,
    /// Ce que la sorte ajoute au lâcher de ses lancers : effets, secousse et
    /// recul.
    pub release: Option<fn(&mut Match, usize, Release)>,
}

/// Les éclats que le jeu donne au joueur 1 au lâcher de son super ; tous en
/// miroir sans [`Flaw::Flair`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuperFlair {
    /// Ceux du joueur 0, dans le même sens.
    Kept,
    /// Ceux du joueur 0, dans le même sens ; au sol, passés de l'autre côté du
    /// joueur.
    Shifted,
    /// Retournés vers le joueur 0 ; en l'air, l'éclair reste derrière la place
    /// qu'il aurait chez le joueur 0, et les six rayons sont tracés avec les
    /// effets du joueur 0.
    Turned,
    /// En miroir de ceux du joueur 0.
    Mirrored,
}

/// Le lancer lâché, pour [`Throws::release`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Release {
    /// Le lancer chargé et sa direction.
    Charged(Aim),
    /// Le lob tendu.
    High,
    /// La courbe, vers le haut ou le bas.
    Curve { up: bool },
    /// La relance A et sa direction.
    Snap(Tilt),
}

impl Throws {
    /// L'état de la relance B.
    pub fn snap_lob_state(&self) -> i32 {
        if self.charged.apart { 0x26 } else { 0x2e }
    }
}

/// Quand part le cri d'un lancer : tant que le sous-état est sous `until`,
/// passé `weak_after` à charge faible, passé `strong_after` à forte charge.
#[derive(Clone, Copy, Debug)]
pub struct Cry {
    pub until: i32,
    pub weak_after: i32,
    pub strong_after: i32,
}

pub const fn cry(until: i32, weak_after: i32, strong_after: i32) -> Cry {
    Cry {
        until,
        weak_after,
        strong_after,
    }
}

/// Les lobs, le lancer de base (`0x27`) et la relance B (`0x2e`).
#[derive(Debug)]
pub struct Lob {
    /// Le disque au lâcher du lancer de base, pour chaque joueur : devant
    /// lui, et en y.
    pub hand: [[f32; 2]; 2],
    /// Sa hauteur au lâcher du lancer de base.
    pub height: f32,
    /// Le disque devant le joueur au lâcher de la relance B.
    pub snap_hand: f32,
    /// La pente en y, vers le haut ou le bas de l'écran.
    pub slope: f32,
    /// La durée du vol du lancer de base, en images.
    pub frames: f32,
    /// L'élan vertical et la gravité.
    pub vz: f32,
    pub gravity: f32,
    /// La relance B compte son image avant de tester si le joueur peut être
    /// touché, et non après.
    pub counts_first: bool,
}

/// Où le jeu lit les entrées du joueur 1 avec l'exemplaire de `resolve_move`
/// du joueur 0, dont il avance l'anneau ([`Flaw::ForeignRing`]).
#[derive(Debug)]
pub struct P1Strays {
    /// Les lancers concernés.
    pub states: &'static [i32],
    /// L'ordinateur aussi : pendant ces lancers, il ne décide rien.
    pub cpu: bool,
}

/// La direction visée d'un lancer chargé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    ForwardUp,
    ForwardDown,
    Up,
    Down,
    Straight,
}

/// Une valeur par direction visée.
#[derive(Clone, Copy, Debug)]
pub struct Aims<T> {
    pub forward_up: T,
    pub forward_down: T,
    pub up: T,
    pub down: T,
    pub straight: T,
}

impl<T: Copy> Aims<T> {
    /// La même valeur dans toutes les directions.
    pub const fn all(value: T) -> Self {
        Aims {
            forward_up: value,
            forward_down: value,
            up: value,
            down: value,
            straight: value,
        }
    }
}

impl<T> Aims<T> {
    pub fn get(&self, aim: Aim) -> &T {
        match aim {
            Aim::ForwardUp => &self.forward_up,
            Aim::ForwardDown => &self.forward_down,
            Aim::Up => &self.up,
            Aim::Down => &self.down,
            Aim::Straight => &self.straight,
        }
    }
}

/// Le lancer chargé `0x28`.
#[derive(Debug)]
pub struct ChargedThrow {
    /// Le haut et le bas ont leurs propres états, `0x2e` et `0x2f`, choisis
    /// au départ ; `0x28` ne garde que l'avant, dévié si le haut ou le bas
    /// est tenu. La relance B, dont l'état est `0x2e`, passe alors en
    /// `0x26` ([`Throws::snap_lob_state`]).
    pub apart: bool,
    pub cry: Cry,
    /// Le disque au lâcher : devant le joueur, et en y.
    pub hands: Aims<[f32; 2]>,
    /// Le lâcher remet le compteur du disque à zéro.
    pub resets_settle: [bool; 2],
    pub shots: Aims<Shot>,
    /// La quantité de mouvement verticale, par unité de charge.
    pub lift: f32,
    /// La traînée et le sillage d'un lancer à charge 1.
    pub flair: [Aims<Flair>; 2],
    /// La gerbe d'un lancer à charge 1 part en miroir.
    pub mirrored_spray: [bool; 2],
    /// Le sous-état où un lancer faible se fige, et ce que sa charge gagne à
    /// chaque image.
    pub linger_at: i32,
    pub linger_step: f32,
}

/// Un lancer droit : l'angle (négatif vers le haut de l'écran), la vitesse,
/// et le poids (la quantité de mouvement).
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub angle: f32,
    pub speed: f32,
    pub weight: f32,
}

pub const fn shot(angle: f32, speed: f32, weight: f32) -> Shot {
    Shot {
        angle,
        speed,
        weight,
    }
}

/// Les effets d'un lancer chargé à charge 1 : la traînée (son angle selon
/// que le disque part vers la droite ou la gauche, et son écart en x depuis
/// le disque), et le sillage (angle, écart depuis le joueur).
#[derive(Clone, Copy, Debug)]
pub struct Flair {
    pub trail: [f32; 2],
    pub trail_dx: f32,
    pub wake: [f32; 3],
}

pub const fn flair(trail: [f32; 2], trail_dx: f32, wake: [f32; 3]) -> Flair {
    Flair {
        trail,
        trail_dx,
        wake,
    }
}

/// Le lob tendu `0x29`.
#[derive(Debug)]
pub struct HighThrow {
    pub cry: Cry,
    /// Le disque au lâcher, pour chaque joueur : devant lui, et en y ; puis sa
    /// hauteur.
    pub hand: [[f32; 2]; 2],
    pub height: f32,
    /// Le temps de vol : `(charge − 1) × flight[0] + flight[1]`.
    pub flight: [f32; 2],
    /// La distance parcourue, d'où la vitesse : `reach / temps de vol`.
    pub reach: f32,
    /// L'angle d'un lob vers le haut ou le bas de l'écran, puis celui de sa
    /// quantité de mouvement, pour chaque joueur.
    pub angle: f32,
    pub momentum_angle: [f32; 2],
    /// L'élan vertical : `lift[0] − (charge − 1) × lift[1]`.
    pub lift: [f32; 2],
    /// Le poids, puis la quantité de mouvement verticale par unité de
    /// charge.
    pub weight: f32,
    pub spin: f32,
    /// Le sillage d'un lancer à charge 1 : angle, écart en x.
    pub wake: [[f32; 2]; 2],
    pub mirrored_spray: [bool; 2],
    pub linger_at: i32,
}

/// Les courbes `0x2a` (vers le haut) et `0x2b` (vers le bas).
#[derive(Debug)]
pub struct CurveThrow {
    pub cry: Cry,
    /// Le disque au lâcher, devant le joueur et en y : courbe haute, basse.
    pub hands: [[f32; 2]; 2],
    /// Le biais : `slant[0] − (charge − 1) × slant[1]`.
    pub slant: [f32; 2],
    pub turn: Turn,
    /// La vitesse, divisée par la charge.
    pub spin_speed: f32,
    /// Le poids : la quantité de mouvement au sol par unité de rotation.
    /// Puis la quantité de mouvement verticale par unité de charge.
    pub weight: f32,
    pub spin: f32,
    pub resets_settle: [bool; 2],
    /// La courbe part du côté où elle se referme : la haute vers le bas, la
    /// basse vers le haut, et chacune tourne en sens inverse.
    pub inward: bool,
    /// Le joueur 1 part avec une vitesse en x de signe opposé à son angle,
    /// que la physique du disque corrige à l'image suivante : courbe haute,
    /// basse.
    pub p1_reversed: [bool; 2],
    /// La quantité de mouvement en x du joueur 1 est mise en miroir, comme
    /// sa position : courbe haute, basse.
    pub p1_mirrors_momentum: [bool; 2],
    /// Le joueur 1 tourne la courbe haute à `180 + biais`, et non à
    /// `−(180 − biais)` : le même cap, écrit un tour plus loin.
    pub p1_up_past_half_turn: bool,
    /// Le sillage d'un lancer à charge 1 : angle, écart en x.
    pub wake: [[f32; 2]; 2],
    pub mirrored_spray: [bool; 2],
}

/// La rotation d'une courbe, selon la charge.
#[derive(Clone, Copy, Debug)]
pub enum Turn {
    /// `(a − charge × b) + c`.
    Offset([f32; 3]),
    /// `a − (charge − 1) × b`.
    FromOne([f32; 2]),
}

impl Turn {
    pub fn at(self, charge: f32) -> f32 {
        match self {
            Turn::Offset([a, b, c]) => (a - charge * b) + c,
            Turn::FromOne([a, b]) => a - (charge - 1.0) * b,
        }
    }
}

/// La relance A `0x2d`, un tir qui monte depuis la hauteur du joueur.
#[derive(Debug)]
pub struct SnapThrow {
    pub cry: Cry,
    /// Le disque devant le joueur au lâcher, pour chaque joueur, et de combien
    /// il part plus haut que lui.
    pub hand: [f32; 2],
    pub rise: f32,
    pub angle: f32,
    pub speed: f32,
    /// L'élan vertical, divisé par la charge.
    pub drop: f32,
    pub weight: f32,
    pub spin: f32,
    pub resets_settle: [bool; 2],
    /// La charge exacte où part la gerbe ; à 1,1, un lancer à charge 1 n'en
    /// a pas.
    pub spray_at: f32,
    pub mirrored_spray: [bool; 2],
    /// Le sillage du joueur 1 part en miroir ; sinon, du même côté que celui
    /// du joueur 0.
    pub p1_mirrors_wake: bool,
    /// Le joueur ne peut être touché qu'à partir de ce sous-état, regardé
    /// avant de compter l'image ; sinon il peut l'être toujours, après.
    pub open_from: Option<i32>,
}

/// La suite des rattrapages (`0x1e..0x3d`).
#[derive(Debug)]
pub struct Receive {
    /// La poussée d'un rattrapage réflexe (`0x1e..0x21`) : la part de la
    /// quantité de mouvement du disque.
    pub reflex_push: f32,
    /// De combien la boîte de portée dépasse sa ligne de but avant que le
    /// joueur repoussé soit projeté.
    pub goal_slack: f32,
    /// Projeté derrière sa ligne, le joueur 1 repart à l'échelle 1 : depuis
    /// une poussée simple (`0x30`, `0x31`), puis depuis celles d'où il peut
    /// partir en ruée.
    pub p1_goal_rescales: [bool; 2],
    /// L'ordinateur ne décide rien pendant la ruée (`0x3b`).
    pub cpu_dashes_blind: bool,
    /// La glissade `0x34` remet l'échelle à 1 en passant en tenue.
    pub slide_unscales: [bool; 2],
    /// En `0x34`, les touches de l'image sont lues en dernier, et pas du tout
    /// si le joueur part en ruée (et non en premier).
    pub slide_reads_last: bool,
    pub parry: Parry,
    /// La projection `0x3c` boucle : passé le premier sous-état, retour au
    /// second.
    pub knocked_loop: Option<[i32; 2]>,
    /// Au sol (`0x3d`), le joueur laisse encore sa traînée.
    pub grounded_trail: [bool; 2],
    /// Les traces de pas des réceptions de plongeon (`0x37..0x3a`), chez les
    /// sortes qui en laissent.
    pub reception_skid: Option<Skid>,
    /// Combien de fois l'adversaire gagne 20 de jauge quand le disque touche
    /// le joueur.
    pub hit_gains: usize,
}

/// La parade `0x32`.
#[derive(Debug)]
pub struct Parry {
    /// La boîte de parade renvoie le disque dès le sous-état `opens`, et avant
    /// `closes` ; hors de là, le joueur peut être touché. Passé `last`, la
    /// parade finit.
    pub opens: i32,
    pub closes: i32,
    pub last: i32,
    pub catch_box: Around,
    /// Le renvoi : une part au hasard, sous `scatter` centièmes, de la
    /// quantité de mouvement ; l'élan vertical en part de la quantité
    /// verticale ; ce que la quantité de mouvement garde.
    pub scatter: i32,
    pub lift: f32,
    pub decay: f32,
    /// Le cri vient après le coup reçu, qui le fait taire (et non avant).
    pub hit_silences: bool,
    /// D'où part la gerbe de chaque joueur.
    pub spray: [ParrySpray; 2],
    /// Les deux éclairs (angle et hauteur), puis l'angle du halo.
    pub bolts: [[(f32, f32); 2]; 2],
    pub halo: [f32; 2],
    /// Les éclats du joueur 1 partent en miroir de ceux du joueur 0.
    pub p1_turned: bool,
    /// Sauf l'éclair de l'impact, qui reste à droite.
    pub p1_flash_stays: bool,
    /// Le halo du joueur 1 est l'un des deux types `0x15` ou `0x16`, au
    /// hasard.
    pub p1_halo_varies: bool,
    /// Les huit lueurs du joueur 1 restent à sa droite.
    pub p1_glows_stay: bool,
    /// La fumée de l'impact est posée de tant plus bas que le disque, chez le
    /// joueur 1 (20 chez le joueur 0).
    pub p1_smoke_dy: f32,
}

/// D'où part la gerbe d'une parade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParrySpray {
    /// De 60 à droite du joueur.
    Right,
    /// De 60 à gauche.
    Left,
    /// De 60 à gauche, à l'envers : vitesses négatives.
    LeftReversed,
}

/// Les poses de fin de manche (`200..0xca`).
#[derive(Debug)]
pub struct Pose {
    /// L'éclat de la pose gagnante : son image, son angle et son écart en x.
    pub win_flash_at: i32,
    pub win_flash: [[f32; 2]; 2],
}

/// La physique des états communs.
#[derive(Debug)]
pub struct Physics {
    /// La marge entre le joueur et les bords de son camp.
    pub margin: f32,
    /// En saut, le déplacement par image de chaque direction tenue.
    pub air_control: Option<f32>,
    /// La réception du saut secoue l'écran.
    pub landing_shakes: bool,
    /// Les anneaux de poussière d'une réception.
    pub landing_rings: Rings,
    /// Pendant un lancer, le joueur recule de sa vitesse, qui garde cette
    /// part d'une image à l'autre.
    pub throw_recoil: Option<f32>,
    /// Le freinage du plongeon, à chaque image dès la troisième.
    pub dive_drag: f32,
    /// Les murs qui arrêtent le plongeon du joueur 1.
    pub p1_dive_walls: P1DiveWalls,
    /// Le son de la réception (`3`) en fin de relance (`0x2d`, `0x2e`,
    /// `0x47`), puis en fin de rattrapage en l'air (`0x36`).
    pub relaunch_lands_aloud: bool,
    pub air_catch_lands_aloud: bool,
    /// Rattrapé en l'air par le joueur 1, le disque prend sa place en x avant
    /// que le bord du camp ne l'arrête (et non après).
    pub p1_air_catch_overruns: bool,
    /// Les traces de pas de la glissade (`0x31`, `0x34`), puis du recul de
    /// la parade (`0x35`).
    pub slide_skid: Skid,
    pub parried_skid: Skid,
    /// Les traces du joueur 1 sont en miroir de celles du joueur 0.
    pub p1_mirrors_skids: bool,
    /// Comment le joueur est tenu dans son camp, là où les sortes ou les
    /// joueurs diffèrent.
    pub holds: Holds,
}

/// Des anneaux de poussière (type `0xf`) sous le joueur : leur compte, à 10°,
/// 30°…, et leur couleur.
#[derive(Clone, Copy, Debug)]
pub struct Rings {
    pub count: i32,
    pub color: [f32; 3],
}

/// L'anneau de la plupart des sortes.
pub const ONE_RING: Rings = Rings {
    count: 1,
    color: [1.0, 0.8, 0.6],
};

/// Les deux traces de pas d'un joueur poussé : devant puis derrière lui, en
/// écart (vers l'adversaire, puis en y) depuis sa position.
#[derive(Clone, Copy, Debug)]
pub struct Skid {
    pub front: [f32; 2],
    pub back: [f32; 2],
}

/// La façon de tenir le joueur dans son camp, pour le joueur 0 puis le
/// joueur 1, de chaque groupe d'états où elle varie.
#[derive(Debug)]
pub struct Holds {
    /// L'état prêt `0`, la ruée `0x3b` et la projection `0x3c`.
    pub common: [Hold; 2],
    /// Le lancer de base `0x27`.
    pub base_throw: [Hold; 2],
    /// Les lancers `0x28..0x2b` et le super au sol `0x46`.
    pub throws: [Hold; 2],
    /// Les relances depuis un rattrapage en l'air (`0x2d`, `0x2e`, `0x47`).
    pub relaunch: [Hold; 2],
    /// La parade `0x32`.
    pub parry: [Hold; 2],
    /// La tenue `0x33`.
    pub holding: [Hold; 2],
    /// Le recul de la parade `0x35`.
    pub parried: [Hold; 2],
    /// Le rattrapage en l'air `0x36`.
    pub air_catch: [Hold; 2],
    /// Le rebond au sol `0x3d`.
    pub bounce: [Hold; 2],
    /// Le plongeon arrêté contre le côté gauche (`0x1e`) puis droit
    /// (`0x1f`) de son camp.
    pub walls: [[Wall; 2]; 2],
}

/// Quand le plongeon arrêté contre un côté de son camp y est ramené, selon
/// sa boîte de portée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wall {
    /// Le bord atteint ou dépassé.
    Reached,
    /// Le bord dépassé seulement.
    Past,
    /// Le bord pas dépassé : le test du jeu, retourné, tient le joueur
    /// contre ce côté tant qu'il est dans son camp.
    Inside,
}

/// Comment un état tient le joueur dans son camp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// Par la boîte de portée (celle d'avant le déplacement de l'image) ;
    /// un bord atteint compte, ou seulement un bord dépassé, sur les côtés
    /// puis en haut et en bas.
    Reach { reached_x: bool, reached_y: bool },
    /// Par la position, à la marge des bords.
    Position,
    /// Pas du tout.
    Free,
}

impl Hold {
    /// Par la boîte de portée, les bords dépassés seulement.
    pub const PAST: Hold = Hold::Reach {
        reached_x: false,
        reached_y: false,
    };
    /// Par la boîte de portée, les bords atteints.
    pub const REACHED: Hold = Hold::Reach {
        reached_x: true,
        reached_y: true,
    };
}
