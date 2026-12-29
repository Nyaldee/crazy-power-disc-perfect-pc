//! Le moteur de combat, transcrit fonction par fonction du binaire.
//!
//! [`Match`] tient les champs de l'objet de match d'origine que les fonctions
//! portées lisent ou écrivent, sous les noms de la structure `Match` de Ghidra
//! (`Tools/DeclareStructs.java`) ; un champ dont le rôle n'est pas établi garde
//! le nom de son offset. Chaque fonction portée cite son adresse d'origine.

pub mod ai;
pub mod disc;
pub mod disc_brain;
pub mod effects;
pub mod fighter;
pub mod flaws;
pub mod flow;
pub mod flying;
pub mod frame;
pub mod goal_rays;
pub mod items;
pub mod jet;
pub mod kind2;
pub mod kind3;
pub mod kind4;
pub mod kind5;
pub mod kind6;
pub mod kind7;
pub mod kind8;
pub mod kind9;
pub mod math;
pub mod obstacles;
pub mod overlays;
pub mod player;
pub mod round;
pub mod stage;
pub mod supers;

use std::ops::Range;

use crate::input::Buttons;
use crate::particles::{DriftBank, Particle, Particles};
use crate::rng::Rng;
use crate::sound::SoundQueue;

use disc::Disc;
use effects::{Effect, Effects};
use flaws::{Flaw, Flaws};
use goal_rays::GoalRay;
use kind6::missiles::{Beam, Missile};
use obstacles::Obstacle;
use overlays::{Overlay, Queue};
use player::{Player, RING};

/// `collide_box` (`FUN_00401b20`) : deux boîtes entières (gauche, haut,
/// droite, bas) se chevauchent strictement au sol, et leurs hauteurs
/// diffèrent d'au plus `z_range`.
pub fn collide_box(a: [i32; 4], az: f32, b: [i32; 4], bz: f32, z_range: f32) -> bool {
    let dz = (az - bz).abs();
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] && dz <= z_range
}

/// L'effet que range un émetteur d'effets typés : un emplacement étroit (types 0 à 3) garde
/// le drapeau, la position et le compteur ; un large garde l'angle (`p4`), la
/// position, le compteur et la teinte (`p9` à `p11`). Le compteur part de
/// `p8`, un entier que les appelants passent dans un flottant.
fn typed_effect(
    kind: u8,
    tag: u8,
    p4: f32,
    [x, y, z]: [f32; 3],
    p8: f32,
    color: [f32; 3],
) -> Effect {
    let timer = p8.to_bits() as i32;
    if kind < 4 {
        Effect {
            tag,
            x,
            y,
            z,
            timer,
            ..Effect::default()
        }
    } else {
        Effect {
            angle: p4,
            x,
            y,
            z,
            timer,
            color,
            ..Effect::default()
        }
    }
}

/// Un disque volant (`+0x2cc8`, 4 entrées de `0x30` octets), lancé par
/// certains coups et certains supers ; voir [`flying`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flying {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub gravity: f32,
    /// `+0x20` : l'opacité du dessin, qui baisse à mesure que le disque
    /// s'éloigne du milieu vers le bord qu'il vise.
    pub opacity: f32,
    pub state: i32,
    pub timer: i32,
    /// `+0x2c` : le dessin pose le repère d'atterrissage sous le disque ;
    /// posé par les durées des cloches, remis à zéro chaque image et au repos.
    pub landing_marker: bool,
}

/// Un objet du pool de 100 (`+0x2d98`, `0x34` octets), comme les débris d'un
/// super ; mis à jour par `items::update`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Item {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub angle: f32,
    pub kind: i32,
    /// `+0x24` : le compteur de l'objet, avancé chaque image.
    pub timer: i32,
    /// `+0x28..+0x30` : la teinte, que lit le dessin.
    pub color: [f32; 3],
}

/// Les places du pool d'objets.
const ITEMS: usize = 100;

/// Un point de la traînée du disque (`+0x5440`, entrées de `0x14` octets) :
/// l'état, la position et le compteur du disque, une image plus tôt par entrée.
/// Le cerveau du disque la décale chaque image (50 entrées) ; un lancer la
/// remet à zéro (130 entrées), `y = −1000` cachant l'entrée. Les 50 premières
/// sont celles du disque principal, puis 20 par disque volant.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TrailPoint {
    pub state: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub settle_timer: i32,
}

/// Une entrée de traînée cachée.
const HIDDEN_TRAIL: TrailPoint = TrailPoint {
    state: 0,
    x: 0.0,
    y: -1000.0,
    z: 0.0,
    settle_timer: 0,
};

/// Les entrées que le cerveau du disque décale chaque image.
pub const TRAIL_SHIFTED: usize = 0x32;

/// Les entrées de la traînée du disque.
const TRAIL: usize = 0x82;

/// Les entrées de la traînée d'un joueur.
const PLAYER_TRAIL: usize = 0x33;

/// Le match : tout l'état d'une partie ; chaque champ donne son décalage
/// dans l'objet du jeu. Une copie en est un instantané complet : elle se rejoue
/// à l'identique.
#[derive(Clone, Debug)]
pub struct Match {
    /// `+0x04` : les entrées tenues cette image par chaque joueur (le bloc lu
    /// par `input_for`).
    pub input: [Buttons; 2],
    /// `+0x08` : les deux blocs joueur.
    pub players: [Player; 2],
    /// `+0x2bd8` : la variante de coup choisie par l'ordinateur ; chaque coup
    /// du joueur 1 la lit à sa façon (direction d'un lancer, côté d'un éventail…).
    pub ai_move: i32,
    /// `+0x2bec` : le niveau de l'ordinateur (`FUN_00421920`) ; petit = fort.
    pub cpu_level: i32,
    /// `+0x2bf0`, `+0x2bf4` : l'angle et la distance de la cible de
    /// l'ordinateur.
    pub ai_angle: f32,
    pub ai_distance: f32,
    /// Les images comptées par l'ordinateur, puis l'écart de patience qu'il
    /// retire toutes les dix images (jet : `DAT_008fea28` et `DAT_008fea24` ;
    /// chaque sorte a les siens).
    pub ai_clock: i32,
    pub ai_jitter: i32,
    /// `+0x2bf8` : le mode de jeu de l'ordinateur (0 : attendre au fond, 1 :
    /// monter au filet), retiré toutes les 240 images ; remis à 0 par le
    /// disque au repos.
    pub ai_mode: u8,
    /// `+0x2bdc` : la position prévue du disque (x, y, z), [`Match::predict_disc`].
    pub ai_target: [f32; 3],
    /// `+0x2be8` : le nombre d'images avant que le disque ne retombe, compté par
    /// [`Match::disc_shadow`].
    pub fall_frames: f32,
    /// `+0x2bfc` : la phase du déroulé du match ([`flow`]) ; 100 quand il est
    /// fini.
    pub flow_phase: i32,
    /// `+0x2c00` : le chrono de la manche, décompté toutes les 4 images.
    pub clock: i32,
    /// `+0x2c04` : le compteur de la phase du déroulé.
    pub flow_timer: i32,
    /// `+0x2c08`, `+0x2c0c` : les manches gagnées par chaque joueur.
    pub games: [i32; 2],
    /// `+0x2c10` : le disque principal.
    pub disc: Disc,
    /// `+0x2cc8` : les disques volants.
    pub flying: [Flying; 4],
    /// `+0x2cb4` : les obstacles du stage ([`obstacles`]).
    pub obstacles: Vec<Obstacle>,
    /// `+0x2d98` : le pool d'objets.
    pub items: [Item; ITEMS],
    /// `+0x41e8` : les missiles de la sorte 6 ([`kind6::missiles`]).
    pub missiles: [Option<Missile>; kind6::missiles::MISSILES],
    /// `+0x4c10` : son rayon.
    pub beam: Option<Beam>,
    /// `+0x2c70` : la caméra ne suit pas le disque vers le haut de l'écran.
    /// Remis à zéro chaque image, posé par les disques `0x79`, `0x8f` et
    /// `0x90`.
    pub camera_stays: bool,
    /// `+0x2c71` : quand il est posé, un rattrapage mène à l'état `0x31` (ou
    /// `0x30` en plongeon) au lieu de la tenue ; rôle complet non établi.
    pub field_2c71: bool,
    /// `+0x2c75` : le disque est posé ou tenu : la physique du disque coupe
    /// alors sa gravité. Remis à zéro chaque image par le cerveau du disque,
    /// posé par les états de repos et par [`Match::disc_shadow`] (point de chute
    /// dans la moitié gauche).
    pub field_2c75: bool,
    /// `+0x4c34`, `+0x5030` : la traînée de chaque joueur (état, position,
    /// compteur), décalée chaque image par [`frame::players_trail`].
    pub player_trail: [[TrailPoint; PLAYER_TRAIL]; 2],
    /// `+0x542c`/`+0x5430`, `+0x5434`/`+0x5438` : la traînée que dessine
    /// chaque joueur, posée par ses coups : `longueur × pas` entrées, une sur
    /// `pas`, de plus en plus pâles.
    pub trail_length: [i32; 2],
    pub trail_step: [i32; 2],
    /// `+0x543c`, `+0x543d` : la traînée suit le joueur cette image (posé par
    /// ses coups, remis à zéro avant les cerveaux).
    pub trail_on: [bool; 2],
    /// `+0x2d8c` : la hauteur de l'arbitre, sous le bord bas du court ; le
    /// disque revient dans ses mains entre deux points, et elle le sert de là.
    pub judge_y: f32,
    /// `+0x5440` : la traînée du disque.
    pub disc_trail: [TrailPoint; TRAIL],
    /// `+0x5e68`, `+0x5e6c` : la longueur de la traînée dessinée du disque et
    /// son pas (une entrée sur `pas`) ; chaque lancer pose les siens, un coup
    /// reconnu les remet à 0 et 1 (plus de traînée).
    pub disc_trail_length: i32,
    pub disc_trail_step: i32,
    /// `+0x5e70` : la file des sons.
    pub sounds: SoundQueue,
    /// `+0x15f38..+0x15f44` : les bornes du court ; gauche et droite sont les
    /// lignes de but.
    pub court_top: f32,
    pub court_left: f32,
    pub court_right: f32,
    pub court_bottom: f32,
    /// `+0x15f48`, `+0x15f4c` : les deux bords du filet, limites des camps
    /// du joueur 0 (à gauche) et du joueur 1 (à droite).
    pub net_left: f32,
    pub net_right: f32,
    /// `+0x15f50` : le milieu du court, qui sépare les deux camps.
    pub center_x: f32,
    /// `+0x15f64`, `+0x15f6c`, `+0x15f74` : posés à 10 quand un plongeon
    /// heurte le filet, le mur du haut ou celui du bas (l'éclat du mur).
    pub bump_net: i32,
    pub bump_top: i32,
    pub bump_bottom: i32,
    /// `+0x15f7c`, `+0x15f84` : posés à 20 quand le disque entre dans le but
    /// droit (le point est au joueur 0) ou dans le but gauche.
    pub goal_right: i32,
    pub goal_left: i32,
    /// `+0x15f90`, `+0x15f94`, `+0x15f98` : la secousse d'écran (active,
    /// puis deux paramètres).
    pub shake_on: bool,
    pub shake_a: i32,
    pub shake_b: i32,
    /// `+0x15634` : la file d'affichage ([`overlays`]).
    pub queue: Queue,
    /// `+0x15ea4` : la bannière du coup spécial de chaque joueur.
    pub banners: [Option<Overlay>; 2],
    /// `+0x15eec` : les éclairs que posent les bannières.
    pub banner_flashes: [Option<Overlay>; 2],
    /// `+0x15f9c` : le banc de particules de `fx_emit_a`.
    pub particles_a: Particles,
    /// `+0x1adbc` : le banc de particules de `fx_emit_b`.
    pub particles_b: DriftBank,
    /// Les réserves des effets typés ([`effects`]).
    pub fx: Effects,
    /// `+0x15094` : les rayons des buts ([`goal_rays`]).
    pub goal_rays: [Option<GoalRay>; goal_rays::PLACES],
    /// `+0x21a58` : l'arrêt sur image global.
    pub freeze: i32,
    /// `+0x21a5c`, `+0x21a60` : le gel de chaque joueur (hitstop).
    pub hitstop: [i32; 2],
    /// `+0x21a64` : le chrono du match ; le disque n'avance que s'il est
    /// négatif.
    pub timer: i32,
    /// `+0x21a68..+0x21a70` : le décalage de la caméra (secousse et suivi du
    /// disque), `+0x21a74` son inclinaison après un but.
    pub camera: [f32; 3],
    pub tilt: f32,
    /// `+0x21a80`, `+0x21a84` : les points de chaque joueur dans la manche (3,
    /// 4 ou 5 par but) ; remis tous deux à zéro dès que l'un dépasse 20.
    pub score: [i32; 2],
    /// `+0x2d90`, `+0x2d94` : la phase de la manche ([`round`]) et son compteur,
    /// qui sont aussi la pose de l'arbitre et l'avancée de son animation.
    pub round_phase: i32,
    pub round_timer: i32,
    /// `+0x2d88` : la position de l'arbitre, au milieu du court ; la manche
    /// regarde de quel côté d'elle est le disque.
    pub judge_x: f32,
    /// `+0x15f34` : le stage.
    pub stage: usize,
    /// `+0x15f54..+0x15f60` : la boîte du filet (gauche, haut, droite, bas).
    pub net_box: [i32; 4],
    /// `+0x15f68`…`+0x15f88` : le tremblement du filet, des murs et des buts
    /// touchés (dessin).
    pub wall_shake: [f32; 5],
    /// `+0x15f8c` : les images écoulées dans le stage.
    pub stage_frames: i32,
    /// `DAT_008fe9e8`, `DAT_008fe9ec`, `DAT_008fe9f0` : l'angle et deux
    /// longueurs que le lâcher du super calcule et garde d'un appel à l'autre.
    pub super_angle: f32,
    pub super_weight: f32,
    pub super_speed: f32,
    /// `DAT_008fea10` (joueur 0), `DAT_008fea18` (joueur 1, second joueur) et
    /// `DAT_008fea20` (joueur 1, ordinateur) : le cri du lancer en cours est
    /// parti ; remis à zéro par les états prêts et à la fin de la préparation.
    pub shouted: [bool; 2],
    /// La place courante dans l'anneau des commandes, avancée par chaque
    /// lecture des entrées ([`Match::cursor`]) : chaque exemplaire de
    /// `resolve_move` a la sienne, un par sorte et par joueur (jet :
    /// `DAT_008fea14` et `DAT_008fea1c`).
    pub cmd_cursor: [[usize; 2]; 9],
    /// Le joueur 1 est piloté par l'ordinateur (le paramètre de `match_update`).
    pub p1_cpu: bool,
    /// Les erreurs du jeu que garde ce match.
    pub flaws: Flaws,
    /// Le `rand()` du jeu, partagé par tout le match.
    pub rng: Rng,
}

impl Match {
    /// Un match neuf, qui tire sur le générateur `rng` (celui du jeu, qui
    /// continue sa suite).
    pub fn new(players: [Player; 2], rng: Rng) -> Match {
        Match {
            input: [Buttons::default(); 2],
            players,
            ai_move: 0,
            cpu_level: 1,
            ai_angle: 0.0,
            ai_distance: 0.0,
            ai_clock: 0,
            ai_jitter: 0,
            ai_mode: 0,
            ai_target: [0.0; 3],
            fall_frames: 0.0,
            flow_phase: 0,
            clock: 0,
            flow_timer: 0,
            games: [0; 2],
            disc: Disc::new(),
            flying: [Flying::default(); 4],
            obstacles: Vec::new(),
            items: [Item::default(); ITEMS],
            missiles: [None; kind6::missiles::MISSILES],
            beam: None,
            camera_stays: false,
            field_2c71: false,
            field_2c75: false,
            player_trail: [[HIDDEN_TRAIL; PLAYER_TRAIL]; 2],
            trail_length: [0; 2],
            trail_step: [1; 2],
            trail_on: [false; 2],
            judge_y: 0.0,
            disc_trail: [TrailPoint::default(); TRAIL],
            disc_trail_length: 0,
            disc_trail_step: 1,
            sounds: SoundQueue::new(),
            court_top: 0.0,
            court_left: 0.0,
            court_right: 0.0,
            court_bottom: 0.0,
            net_left: 0.0,
            net_right: 0.0,
            center_x: 0.0,
            bump_net: 0,
            bump_top: 0,
            bump_bottom: 0,
            goal_right: 0,
            goal_left: 0,
            shake_on: false,
            shake_a: 0,
            shake_b: 0,
            queue: Queue::new(),
            banners: [None; 2],
            banner_flashes: [None; 2],
            particles_a: Particles::new(),
            particles_b: DriftBank::new(),
            fx: Effects::new(),
            goal_rays: [None; goal_rays::PLACES],
            freeze: 0,
            hitstop: [0; 2],
            timer: 0,
            camera: [0.0; 3],
            tilt: 0.0,
            score: [0; 2],
            round_phase: 0,
            round_timer: 0,
            judge_x: 0.0,
            stage: 0,
            net_box: [0; 4],
            wall_shake: [0.0; 5],
            stage_frames: 0,
            super_angle: 0.0,
            super_weight: 0.0,
            super_speed: 0.0,
            shouted: [false; 2],
            cmd_cursor: [[0; 2]; 9],
            p1_cpu: false,
            flaws: Flaws::NONE,
            rng,
        }
    }

    /// `rand() % n`, comme l'écrit le jeu.
    pub fn rand_mod(&mut self, n: i32) -> i32 {
        i32::from(self.rng.next_u15()) % n
    }

    /// La place courante de l'exemplaire de `resolve_move` écrit pour le
    /// joueur `owner`, appelé pour le joueur `j` : celui de sa sorte, ou celui
    /// de la sorte 9 ([`fighter::resolve::STRAY_OWNER`]).
    pub fn cursor(&self, j: usize, owner: usize) -> usize {
        let (kind, copy) = self.cursor_copy(j, owner);
        self.cmd_cursor[kind][copy]
    }

    /// Avance cette place (fin de `resolve_move`).
    pub fn advance_cursor(&mut self, j: usize, owner: usize) {
        let (kind, copy) = self.cursor_copy(j, owner);
        self.cmd_cursor[kind][copy] = (self.cmd_cursor[kind][copy] + 1) % RING;
    }

    fn cursor_copy(&self, j: usize, owner: usize) -> (usize, usize) {
        if owner == fighter::resolve::STRAY_OWNER {
            (8, 0)
        } else {
            (self.players[j].kind as usize - 1, owner)
        }
    }

    /// `fx_emit_a` (`FUN_00413360`) : une particule du banc générique.
    #[allow(clippy::too_many_arguments)]
    pub fn fx_emit_a(
        &mut self,
        x: f32,
        y: f32,
        z: f32,
        color: [f32; 3],
        speed: f32,
        vz: f32,
        angle: f32,
    ) {
        self.particles_a.spawn(Particle {
            x,
            y,
            z,
            angle,
            speed,
            vz,
            color,
        });
    }

    /// `fx_emit_b` (`FUN_00413250`) : une particule du second banc, ignorée
    /// s'il est plein.
    pub fn fx_emit_b(&mut self, x: f32, y: f32, z: f32, color: [f32; 3], speed: f32, angle: f32) {
        self.particles_b.spawn(x, y, z, color, speed, angle);
    }

    /// `FUN_00892c00` : un élément de la catégorie `kind` de la file
    /// d'affichage ([`overlays`]), ignoré si sa réserve est pleine.
    #[allow(clippy::too_many_arguments)]
    pub fn overlay(&mut self, kind: i32, x: f32, y: f32, z: f32, angle: f32, params: [f32; 3]) {
        self.queue.push(kind, x, y, z, angle, params);
    }

    /// Un éclair de premier plan (un effet `0x15`), blanc, d'angle `angle` :
    /// celui d'un coup spécial qui frappe le disque (`0x8c`, `0x96`) ou du
    /// « GO ». Le jeu l'écrit directement au premier emplacement libre des
    /// places 70 à 79 de la réserve (`+0xc04c`).
    pub fn special_flash(&mut self, x: f32, y: f32, z: f32, angle: f32) {
        let flash = Effect {
            angle,
            x,
            y,
            z,
            color: [1.0; 3],
            ..Effect::default()
        };
        self.fx.emit(0x15, effects::FOREGROUND, flash);
    }

    /// Le joueur `j` frappe : sa traînée le suit cette image, longue de
    /// `length` entrées ([`Flaw::TrailOwner`]).
    pub fn mark_trail(&mut self, j: usize, length: i32) {
        self.mark_trail_every(j, length, 1);
    }

    /// Comme [`Match::mark_trail`], une entrée sur `step`.
    pub fn mark_trail_every(&mut self, j: usize, length: i32, step: i32) {
        let marked = if self.players[j].profile.p1_marks_p0_trail && self.has(Flaw::TrailOwner) { 0 } else { j };
        self.light_trail(marked, length, step);
    }

    /// Allume cette image la traînée `trail` (`+0x543c`, `+0x542c`,
    /// `+0x5434`).
    pub fn light_trail(&mut self, trail: usize, length: i32, step: i32) {
        self.trail_on[trail] = true;
        self.trail_length[trail] = length;
        self.trail_step[trail] = step;
    }

    /// Cache toute la traînée du disque (au lâcher d'un lancer).
    pub fn reset_disc_trail(&mut self) {
        self.disc_trail = [HIDDEN_TRAIL; TRAIL];
    }

    /// `FUN_00473790` : un effet typé de la scène (le disque, les stages, les
    /// supers), dans la dernière plage de chaque réserve. Un dérapage (type
    /// 0) va devant le disque si `p4` n'est pas nul, derrière sinon ; les
    /// types 4 et 5 ne rangent pas la teinte, que leur dessin ne lit pas.
    #[allow(clippy::too_many_arguments)]
    pub fn fx_spawn(
        &mut self,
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
        let color = if matches!(kind, 4 | 5) {
            [0.0; 3]
        } else {
            [p9, p10, p11]
        };
        let effect = typed_effect(kind, tag, p4, [x, y, z], p8, color);
        if kind == 0 {
            self.fx.emit_skid(p4 != 0.0, effect);
        } else {
            self.fx.emit(kind, effects::SCENE, effect);
        }
    }

    /// `FUN_0046f410` : le double de `fx_emit` qu'emploient le joueur 1 et
    /// l'ordinateur ; il émet dans la plage du joueur 1 de chaque réserve.
    #[allow(clippy::too_many_arguments)]
    pub fn fx_emit_p1(
        &mut self,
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
        self.fx.emit(
            kind,
            1,
            typed_effect(kind, tag, p4, [x, y, z], p8, [p9, p10, p11]),
        );
    }

    /// `fx_emit` (`FUN_0046b080`) : un effet typé, dans la plage du joueur 0.
    #[allow(clippy::too_many_arguments)]
    pub fn fx_emit(
        &mut self,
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
        self.fx.emit(
            kind,
            0,
            typed_effect(kind, tag, p4, [x, y, z], p8, [p9, p10, p11]),
        );
    }

    /// La vie des effets en fin d'image, émetteur par émetteur
    /// ([`effects::LIVES`]).
    pub fn age_effects(&mut self) {
        for (emitter, pools) in effects::LIVES.iter().enumerate() {
            for (pool, slots) in pools.iter().cloned() {
                match pool {
                    effects::SHELLS => kind6::shells::fly(self, emitter, slots),
                    effects::BLASTS => kind6::shells::strike(self, slots),
                    effects::SIGHTS => kind6::shells::hold_sight(self, emitter),
                    _ => {
                        if pool == effects::CRATERS {
                            self.vent_craters(slots.clone());
                        }
                        self.fx.age(pool, slots, &self.disc, &mut self.rng, self.flaws);
                        if pool == effects::BEAMS {
                            self.drift_beams(emitter);
                        }
                    }
                }
            }
            if emitter == effects::SCENE {
                goal_rays::age(&mut self.goal_rays);
            }
            self.fx.age_shards(emitter);
        }
    }

    /// Les rayons du joueur `j` de la sorte 6 (effet `0x31`) glissent vers le
    /// milieu du court.
    fn drift_beams(&mut self, j: usize) {
        let center = self.center_x;
        for beam in self.fx.each_mut(0x31, j) {
            beam.x += if center < beam.x { -0.2 } else { 0.2 };
        }
    }

    /// `FUN_00460fa0` : à l'image qui porte son compteur à `t`, un cratère
    /// (effet `0x27`) crache quatre fumées si `t < 31`, et rallonge l'arrêt
    /// sur image de 2 si `t` est pair ; il s'éteint passé 63.
    fn vent_craters(&mut self, slots: Range<usize>) {
        let craters: Vec<Effect> = self.fx.slots(effects::CRATERS)[slots]
            .iter()
            .flatten()
            .copied()
            .collect();
        for crater in craters {
            let timer = crater.timer + 1;
            if timer < 0x1f {
                for _ in 0..4 {
                    let angle = self.rand_mod(360) as f32;
                    let speed = self.rand_mod(40) as f32;
                    self.fx_emit_b(crater.x, crater.y, crater.z, [1.0, 0.4, 0.1], speed, angle);
                }
            }
            if timer % 2 == 0 {
                self.freeze += 2;
            }
        }
    }

    /// `FUN_00495bc0` : rejoue `frames` images du vol du disque et range la
    /// position prévue dans [`Match::ai_target`]. Les murs haut et bas
    /// renvoient le disque (rayon 18) ; certains états de super y ont leur
    /// propre loi ; au sol (`z >= 0`) il s'arrête. x est borné à [20, 620].
    pub fn predict_disc(&mut self, frames: i32) {
        let d = &self.disc;
        let (mut x, mut y, mut z) = (d.x, d.y, d.z);
        let (mut vx, mut vy, mut vz) = (d.vx, d.vy, d.vz);
        let mut spin = d.spin_angle;
        self.fall_frames = 0.0;
        self.ai_target = [0.0; 3];
        let stops_at_walls = matches!(
            d.state,
            9 | 10 | 0xd | 0x14 | 0x15 | 0x77 | 0x83 | 0x84 | 0x8d | 0x91 | 0x95 | 0x9b
        );
        for _ in 0..frames {
            x += vx;
            y += vy;
            z -= vz;
            if (y - 18.0 <= self.court_top || self.court_bottom <= y + 18.0) && stops_at_walls {
                vy = 0.0;
            }
            if y - 18.0 <= self.court_top {
                y = self.court_top + 18.0 + 1.0;
                vy = -vy;
            }
            if self.court_bottom <= y + 18.0 {
                y = (self.court_bottom - 18.0) - 1.0;
                vy = -vy;
            }
            match d.state {
                0xd => {
                    vx *= 1.02;
                    vy *= 1.02;
                }
                0x78 => {
                    if 1.5 <= vx.abs() {
                        vx *= 0.96;
                    }
                }
                0x7e => vx *= 1.1,
                0x81 => vx *= 1.04,
                0x88 => {
                    vy = (math::sin(spin * math::DEG2RAD) * f64::from(d.spin_speed)) as f32;
                    vz = (math::cos(spin * math::DEG2RAD) * f64::from(d.spin_speed)) as f32;
                    vx *= 1.04;
                    if -10.0 < z {
                        z = -10.0;
                    }
                    if 360.0 - d.spin_rate <= spin {
                        spin = d.spin_rate - (360.0 - spin);
                    } else {
                        spin += d.spin_rate;
                    }
                }
                0xb | 0x95 | 0x9a => vx *= 1.2,
                0x8e => vx += 1.5,
                0x92 => vx += 2.0,
                0x9d => {
                    spin += d.spin_rate;
                    vx = (math::cos(spin * math::DEG2RAD) * f64::from(d.spin_speed)) as f32;
                    vy = (math::sin(spin * math::DEG2RAD) * f64::from(d.spin_speed)) as f32;
                }
                _ => {}
            }
            if 0.0 <= z {
                vx = 0.0;
                vy = 0.0;
                vz = 0.0;
                z = 0.0;
            } else {
                vz -= d.gravity;
            }
        }
        self.ai_target = [x.clamp(20.0, 620.0), y, z];
    }

    /// `disc_shadow` (`FUN_00495a80`) : le point de chute du disque, s'il
    /// est soumis à la gravité. Compte dans [`Match::fall_frames`] les images
    /// passées en l'air, et pose [`Match::field_2c75`] si le point de chute
    /// est dans la moitié gauche.
    pub fn disc_shadow(&mut self) {
        let d = &self.disc;
        let (mut x, mut y, mut z, mut vz) = (d.x, d.y, d.z, d.vz);
        self.fall_frames = 0.0;
        self.ai_target = [0.0; 3];
        if d.gravity == 0.0 {
            return;
        }
        loop {
            x += d.vx;
            y += d.vy;
            z -= vz;
            vz -= d.gravity;
            if z < 0.0 {
                self.fall_frames += 1.0;
            } else {
                if x < self.center_x {
                    self.field_2c75 = true;
                }
                self.ai_target[0] = x;
                self.ai_target[1] = y;
                return;
            }
        }
    }

    /// `FUN_004a1f00` : en lançant un super au sol, remet le disque au repos
    /// si le code de super du joueur `j` est l'un de ceux qui l'exigent.
    pub fn super_resets_disc_ground(&mut self, j: usize) {
        if matches!(
            self.players[j].super_code,
            0x65..=0x69 | 0x6c..=0x74 | 0x79..=0x7c | 0x7f | 0x80 | 0x84..=0x86 | 0x92 | 0x93 | 0x9c..=0x9e
        ) {
            self.disc.state = 0;
        }
    }

    /// `FUN_004a1fa0` : la même chose pour le super en l'air, sur une liste
    /// plus longue de codes.
    pub fn super_resets_disc_air(&mut self, j: usize) {
        if matches!(
            self.players[j].super_code,
            0x65..=0x74
                | 0x78..=0x7d
                | 0x7f..=0x82
                | 0x84..=0x86
                | 0x89
                | 0x8b
                | 0x8c
                | 0x8e..=0x90
                | 0x92..=0x94
                | 0x96
                | 0x97
                | 0x9c..=0x9e
        ) {
            self.disc.state = 0;
        }
    }
}
