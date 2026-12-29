//! La machine à états du jeu, portée fidèlement du `switch` de `FUN_00417f00` :
//! amorçage → logo (240 frames) → écran-titre → sélection → match. Elle ne
//! connaît ni les fichiers, ni l'écran, ni le son : sa copie est un instantané
//! de toute la partie, que le jeu en ligne reprend et rejoue
//! ([`port_kit::rollback`]).

use port_kit::rollback;

use crate::engine::flow::POSE_MATCH_WIN;
use crate::engine::player::Player;
use crate::engine::{Match, fighter, frame, stage};
use crate::input::Buttons;
use crate::rng::Rng;
use crate::screens::{Arcade, Credits, Decor};
use crate::sound::{self, BGM_CHARASEL, BGM_ED, BGM_TITLE, SoundQueue};

/// L'état courant (état de l'original entre parenthèses).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// États 0/2 : charge les ressources, puis passe au logo.
    Boot,
    /// État 1 : le logo, pendant 240 frames, en fondu après la 160e.
    Logo,
    /// État 3 : l'écran-titre et son menu MODE SELECT.
    Title,
    /// État 4 : l'écran de sélection des combattants (ARCADE).
    CharSelect,
    /// État 6 : l'intro du match, « STAGE n » (l'état 5, le tirage d'ARCADE,
    /// dure une image et la précède).
    Intro,
    /// État 0xC : la sélection des combattants et du stage (VERSUS).
    VersusSelect,
    /// États 7 (ARCADE) et 0xD (VERSUS) : l'écran VS.
    Versus,
    /// États 9 (ARCADE) et 0xF (VERSUS) : le match ([`crate::engine`]),
    /// dessiné par [`crate::matchview`], et sa pause.
    Match,
    /// État 10 : après un match perdu, recommencer (RETRY) ou revenir au titre.
    Continue,
    /// État 0xB : la fin, le générique, après le sixième match gagné.
    Ending,
}

/// Les entrées du menu-titre, dans l'ordre (= valeur de `obj+0xD0`).
pub(crate) const ARCADE: i32 = 0;
pub(crate) const VERSUS: i32 = 1;
const EXIT: i32 = 2;

/// Le son du curseur qui bouge (`cursor.suk`).
const SE_CURSOR: u32 = 10;
/// Le son d'un choix validé (`kettei.suk`).
const SE_KETTEI: u32 = 0xb;
/// La voix « select your fighter » à l'arrivée sur la sélection.
const VOICE_SELECT_FIGHTER: u32 = 0x2e;
/// La voix annoncée au choix de la sorte 1..9 (`FUN_0041e710`).
const VOICE: [u32; 9] = [0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x1c, 0x1d, 0x1e];
/// Les combattants posés sous les curseurs à l'ouverture d'un mode.
const FIRST_FIGHTERS: [i32; 2] = [1, 5];
/// Le choix de stage « au hasard » de la sélection VERSUS (après les six
/// stages) : tiré quand la sélection se termine.
const RANDOM_STAGE: usize = 6;
/// Les matchs à gagner pour finir le parcours d'ARCADE (le sixième est le
/// boss).
const ARCADE_MATCHES: i32 = 6;
/// La durée du générique, s'il n'est pas passé.
const ENDING_FRAMES: u32 = 0x23f0;
/// L'image à partir de laquelle A passe le générique.
const ENDING_SKIPPABLE: u32 = 200;
/// La voix de l'écran d'après défaite.
const VOICE_CONTINUE: u32 = 0x23;
/// L'annonce de l'intro (`next_fight`) et celle de l'écran VS.
const VOICE_NEXT_FIGHT: u32 = 0x22;
const VOICE_VS: u32 = 0xc;
/// La phase du déroulé d'un match fini.
const MATCH_OVER: i32 = 100;

/// Voisin à droite sur l'anneau (table d'adjacence de `FUN_0041e710`) ; le
/// boss, entre 7 et 8, est sauté tant qu'il n'est pas débloqué.
fn nav_right(c: i32, boss: bool) -> i32 {
    match c {
        1 => 2,
        2 => 3,
        3 => 7,
        4 => 5,
        5 => 1,
        6 => 4,
        7 if boss => 9,
        7 => 8,
        8 => 6,
        9 => 8,
        _ => c,
    }
}

/// Voisin à gauche sur l'anneau.
fn nav_left(c: i32, boss: bool) -> i32 {
    match c {
        1 => 5,
        2 => 1,
        3 => 2,
        4 => 6,
        5 => 4,
        6 => 8,
        7 => 3,
        8 if boss => 9,
        8 => 7,
        9 => 7,
        _ => c,
    }
}

/// La musique en cours, ou son silence. Le tour change à chaque demande : la
/// même musique redemandée repart du début.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Music {
    pub id: Option<u32>,
    turn: u32,
}

/// Toute la partie, des menus au match.
#[derive(Clone, Debug)]
pub struct World {
    pub music: Music,
    /// Les sons demandés cette image, par les écrans comme par le match ;
    /// rendus en fin d'image ([`World::frame`]).
    sounds: SoundQueue,
    pub(crate) state: State,
    /// Compteur de frames dans l'état courant (`obj+0x100` de l'original).
    pub(crate) timer: u32,
    /// Option surlignée du menu-titre (`obj+0xD0` : ARCADE / VERSUS / EXIT).
    pub(crate) menu: i32,
    /// Gardes anti-répétition des directions, par joueur (`obj+0x111`,
    /// `obj+0x114`) : un appui agit une fois, jusqu'au relâchement.
    pub(crate) nav_held: [bool; 2],
    /// Gardes des boutons A, B, C, par joueur (`obj+0x10f`, `obj+0x112`).
    pub(crate) act_held: [bool; 2],
    /// L'option du menu-titre validée (`obj+0xD4`) : pour ARCADE, le
    /// sous-menu est alors ouvert.
    pub(crate) menu_validated: bool,
    /// L'option du sous-menu ARCADE, la difficulté (`obj+0xE8`, 0 au
    /// démarrage et gardée d'une partie à l'autre).
    pub(crate) arcade_option: i32,
    /// Le `rand()` du jeu, à sa graine de lancement : les écrans y tirent
    /// (le clignotement des options du titre), le match en prend la suite et
    /// la rend en finissant.
    pub(crate) rng: Rng,
    /// Le mode choisi au titre : VERSUS (deux joueurs) plutôt qu'ARCADE.
    pub(crate) versus: bool,
    /// La sorte (1 à 9) de chaque combattant, sous le curseur de chaque
    /// joueur à la sélection.
    pub(crate) fighters: [i32; 2],
    /// Le choix de chaque joueur validé (`obj+0x10c`, `obj+0x10d`). Celui du
    /// joueur 0 sert aussi aux menus : la pause, l'écran d'après défaite.
    pub(crate) validated: [bool; 2],
    /// Les choix faits : la sélection se termine 40 images plus tard
    /// (`obj+0x11c`, le compteur de cette attente).
    pub(crate) ready: Option<u32>,
    /// Le mode « au hasard » de chaque joueur (`obj+0x115`, `obj+0x116`,
    /// basculé par C) : son curseur saute sur une sorte tirée toutes les 8
    /// images.
    pub(crate) random_pick: [bool; 2],
    /// Le stage montré par la sélection VERSUS, l'intro et l'écran VS (0 à 5,
    /// ou [`RANDOM_STAGE`] pendant la sélection VERSUS).
    pub(crate) stage: usize,
    /// En VERSUS, le stage confirmé avec A par un joueur dont le combattant
    /// est validé (`obj+0x10e`).
    pub(crate) stage_confirmed: bool,
    /// Les compteurs de l'animation de chaque combattant (`obj+0x104`,
    /// `obj+0x108`), remis à 0 quand le curseur change.
    pub(crate) counters: [i32; 2],
    /// Les disques décoratifs de la sélection, de l'intro et de l'écran VS.
    pub(crate) decor: Decor,
    /// Le parcours d'ARCADE.
    pub(crate) arcade: Arcade,
    /// Le boss est offert au choix.
    pub boss_unlocked: bool,
    /// Le niveau de l'ordinateur tiré pour le prochain match.
    pub(crate) cpu_level: i32,
    /// Le match en pause (`obj+0x11c`).
    pub(crate) paused: bool,
    /// Les gardes de Start, par joueur (`obj+0x11d`, `obj+0x11e`), baissées
    /// à chaque image où Start est relâché.
    pub(crate) start_held: [bool; 2],
    /// L'option surlignée de la pause (0 reprendre, 1 recommencer, 2 quitter)
    /// ou de l'écran d'après défaite (1 recommencer, 2 revenir au titre)
    /// (`obj+0x104`).
    pub(crate) choice: i32,
    /// Le choix de l'écran d'après défaite, gardé d'une défaite à l'autre (`DAT_008f2cc8`,
    /// 1 au lancement) : haut et bas partent de lui, quand l'écran surligne
    /// d'abord RETRY.
    pub(crate) continue_choice: i32,
    /// Le générique de la fin.
    pub(crate) credits: Credits,
    /// La fin passée avec A (`obj+0x10e`).
    pub(crate) skip: bool,
    /// Le match en cours (état `Match`).
    pub(crate) game_match: Option<Box<Match>>,
    /// Demande de fermeture (EXIT validé).
    pub quit: bool,
}

impl rollback::World for World {
    fn step(&mut self, input: [u8; 2]) -> Vec<u32> {
        self.frame(&input.map(Buttons::from_bits))
    }

    fn fingerprint(&self) -> u64 {
        rollback::fingerprint(self)
    }
}

impl World {
    /// Le jeu à son lancement.
    pub fn new(boss_unlocked: bool) -> World {
        World {
            music: Music::default(),
            sounds: SoundQueue::new(),
            state: State::Boot,
            timer: 0,
            menu: ARCADE,
            nav_held: [false; 2],
            act_held: [false; 2],
            menu_validated: false,
            arcade_option: 0,
            rng: Rng::at_launch(),
            versus: false,
            fighters: FIRST_FIGHTERS,
            validated: [false; 2],
            ready: None,
            random_pick: [false; 2],
            stage: 0,
            stage_confirmed: false,
            counters: [0; 2],
            decor: Decor::default(),
            arcade: Arcade::default(),
            boss_unlocked,
            cpu_level: 0,
            paused: false,
            start_held: [false; 2],
            choice: 0,
            continue_choice: 1,
            credits: Credits::default(),
            skip: false,
            game_match: None,
            quit: false,
        }
    }

    /// Une image de jeu (60 Hz), avec les boutons tenus cette image par chaque
    /// joueur. Rend les bruitages et les voix demandés (`FUN_00420a90`, en fin
    /// d'image) ; la musique change dans [`World::music`].
    pub fn frame(&mut self, input: &[Buttons; 2]) -> Vec<u32> {
        self.update_state(input);
        let (music, effects): (Vec<u32>, Vec<u32>) = self.sounds.flush().into_iter().partition(|&id| sound::is_music(id));
        for id in music {
            self.change_music(Some(id));
        }
        effects
    }

    fn change_music(&mut self, id: Option<u32>) {
        self.music = Music { id, turn: self.music.turn + 1 };
    }

    fn stop_music(&mut self) {
        self.change_music(None);
    }

    fn update_state(&mut self, input: &[Buttons; 2]) {
        // En tête de chaque image (`FUN_00417f00`) : la garde de Start de
        // chaque joueur retombe dès qu'il relâche Start.
        for (held, b) in self.start_held.iter_mut().zip(input) {
            if !b.start {
                *held = false;
            }
        }
        match self.state {
            // L'original (état 2) charge les ressources puis passe au logo
            // (état 1). Ici les textures sont chargées à la demande et mises
            // en cache, donc rien à précharger.
            State::Boot => self.enter(State::Logo),
            State::Logo => {
                self.timer += 1;
                if self.timer >= 240 {
                    self.enter(State::Title);
                }
            }
            State::Title => {
                self.timer += 1;
                if self.timer == 1 {
                    self.sounds.push_music(BGM_TITLE);
                }
                // Le menu ne répond qu'après ~29 frames (counter > 0x1d).
                if self.timer > 0x1d {
                    self.update_menu(input);
                }
            }
            State::CharSelect => {
                self.selection_frame();
                // Comme au titre, la sélection ne répond qu'après ~29 frames.
                if self.timer > 0x1d {
                    self.update_charsel(&input[0]);
                }
                if self.ready.is_some_and(|wait| 0x27 < wait) {
                    self.validated = [false; 2];
                    self.act_held = [false; 2];
                    self.ready = None;
                    self.prepare_match();
                }
            }
            State::VersusSelect => {
                self.selection_frame();
                if self.timer > 0x1d {
                    self.update_versus_select(input);
                }
                if self.ready.is_some_and(|wait| 0x27 < wait) {
                    self.finish_versus_select();
                }
            }
            State::Intro => {
                self.decor.update();
                if self.timer.is_multiple_of(4) {
                    self.decor.launch(&self.rng, 20.0, 0x28);
                }
                self.timer += 1;
                if self.timer == 0x14 {
                    self.sounds.push(VOICE_NEXT_FIGHT);
                }
                if self.timer == 0xa0 {
                    self.enter(State::Versus);
                }
            }
            // `FUN_00420920`, puis la fin des états 7 et 0xD.
            State::Versus => {
                self.timer += 1;
                for c in &mut self.counters {
                    *c += 1;
                }
                self.decor.update();
                if self.timer.is_multiple_of(2) {
                    self.decor.launch(&self.rng, 40.0, 0x3c);
                }
                if self.timer == 1 {
                    self.sounds.push(VOICE_VS);
                }
                if self.timer == 0x82 {
                    self.stop_music();
                }
                if self.timer == 0x96 {
                    self.decor.clear();
                    self.start_match();
                }
            }
            State::Match => self.update_match(input),
            State::Continue => self.update_continue(&input[0]),
            State::Ending => self.update_ending(&input[0]),
        }
    }

    /// Ce que les deux sélections (états 4 et 0xC) font avant de lire les
    /// joueurs : le compteur, l'attente de fin une fois les choix faits, et à
    /// la 30ᵉ image la voix « select your fighter » et la musique.
    fn selection_frame(&mut self) {
        self.timer += 1;
        if let Some(wait) = &mut self.ready {
            *wait += 1;
        }
        if self.timer == 0x1e {
            self.sounds.push(VOICE_SELECT_FIGHTER);
            self.sounds.push_music(BGM_CHARASEL);
        }
    }

    /// L'état 5 : le tirage d'ARCADE (`FUN_0041ee00`), puis l'intro.
    fn prepare_match(&mut self) {
        let draw = self.arcade.draw(&self.rng, self.arcade_option as usize);
        self.cpu_level = draw.cpu_level;
        self.fighters[1] = draw.opponent;
        self.stage = draw.stage;
        self.counters = [0; 2];
        self.enter(State::Intro);
    }

    /// La fin de la sélection VERSUS : le stage « au hasard » est tiré parmi
    /// les six, puis l'écran VS (état 0xD), sans intro.
    fn finish_versus_select(&mut self) {
        if self.stage == RANDOM_STAGE {
            self.stage = usize::from(self.rng.below(6));
        }
        self.stage_confirmed = false;
        self.validated = [false; 2];
        self.act_held = [false; 2];
        self.counters = [0; 2];
        self.ready = None;
        self.decor.clear();
        self.enter(State::Versus);
    }

    /// Lance le match, à la fin de l'écran VS, avec sa musique
    /// (`FUN_00420b00`) : celle du stage ou, en ARCADE, celle de l'adversaire
    /// s'il a la sienne.
    fn start_match(&mut self) {
        self.start_match_quietly();
        let index = if self.versus {
            sound::stage_music_index(self.stage)
        } else {
            sound::arcade_music_index(self.fighters[1], self.stage)
        };
        self.sounds.push_music(sound::match_music(index));
    }

    /// Un match neuf, qui prend la suite du `rand()` du jeu.
    fn start_match_quietly(&mut self) {
        let players = [0, 1].map(|j| {
            let profile = fighter::profile(self.fighters[j]).expect("une sorte de 1 à 9");
            Player::new(profile, j)
        });
        let mut m = Box::new(Match::new(players, self.rng.clone()));
        stage::setup(&mut m, self.stage);
        m.cpu_level = self.cpu_level;
        self.game_match = Some(m);
        self.enter(State::Match);
    }

    /// Les états 9 et 0xF : une image de match, ou la pause, que Start ouvre
    /// (celui de l'un ou l'autre joueur) ; puis, le match fini, la suite. En
    /// ARCADE, le joueur 1 est l'ordinateur.
    fn update_match(&mut self, input: &[Buttons; 2]) {
        let Some(m) = &mut self.game_match else {
            return;
        };
        if !self.paused {
            for (j, b) in input.iter().enumerate() {
                if b.start && !self.start_held[j] {
                    self.start_held[j] = true;
                    self.paused = true;
                    self.choice = 0;
                    self.validated[0] = false;
                    self.nav_held[j] = true;
                }
            }
            m.input = *input;
            frame::step(m, !self.versus);
            for id in m.sounds.flush() {
                self.sounds.push(id);
            }
        } else {
            self.update_pause(input);
            if self.validated[0] {
                match self.choice {
                    0 => self.paused = false,
                    1 => {
                        self.restart_match();
                        self.paused = false;
                    }
                    _ => {
                        self.validated[0] = false;
                        self.choice = 0;
                        self.paused = false;
                        self.quit_to_title();
                        return;
                    }
                }
            }
        }
        let Some(m) = &self.game_match else { return };
        if m.flow_phase != MATCH_OVER {
            return;
        }
        if self.versus {
            // Un joueur qui tient C relance le match ; sinon, retour au titre.
            if input.iter().any(|b| b.c) {
                self.restart_match();
            } else {
                self.quit_to_title();
            }
        } else if m.players[0].state == POSE_MATCH_WIN {
            self.arcade.beaten += 1;
            self.take_back_rng();
            if self.arcade.beaten == ARCADE_MATCHES {
                self.boss_unlocked = true;
                self.stop_music();
                self.skip = false;
                self.act_held[0] = true;
                self.enter(State::Ending);
            } else {
                self.prepare_match();
            }
        } else {
            self.enter(State::Continue);
            self.validated[0] = false;
            self.act_held[0] = true;
            self.choice = 1;
        }
    }

    /// Le menu de pause (`FUN_0041f670`) : chaque joueur choisit avec
    /// haut/bas et valide avec Start.
    fn update_pause(&mut self, input: &[Buttons; 2]) {
        self.timer += 1;
        for (j, b) in input.iter().enumerate() {
            if !b.up && !b.down {
                self.nav_held[j] = false;
            }
        }
        for (j, b) in input.iter().enumerate() {
            if !self.validated[0] && !self.nav_held[j] && (b.up || b.down) {
                self.sounds.push(SE_CURSOR);
                self.nav_held[j] = true;
                self.choice = (self.choice + if b.up { -1 } else { 1 }).rem_euclid(3);
            }
        }
        for (j, b) in input.iter().enumerate() {
            if b.start && !self.start_held[j] && !self.validated[0] {
                self.validated[0] = true;
                self.sounds.push(SE_KETTEI);
                self.start_held[j] = true;
            }
        }
    }

    /// L'état 10, après un match perdu (`FUN_0041f3b0`) : haut/bas basculent
    /// entre RETRY et RETURN TO TITLE, A valide, B annule. RETRY relance le
    /// match perdu, RETURN TO TITLE ramène au titre.
    fn update_continue(&mut self, input: &Buttons) {
        self.timer += 1;
        if self.timer == 0x14 {
            self.sounds.push(VOICE_CONTINUE);
        }
        if !input.a && !input.c {
            self.act_held[0] = false;
        }
        if !input.up && !input.down {
            self.nav_held[0] = false;
        }
        if !self.validated[0] && !self.nav_held[0] && (input.up || input.down) {
            self.sounds.push(SE_CURSOR);
            self.nav_held[0] = true;
            let next = self.continue_choice + if input.up { -1 } else { 1 };
            self.continue_choice = if next == 0 {
                2
            } else if next == 3 {
                1
            } else {
                next
            };
            self.choice = self.continue_choice;
        }
        if !self.act_held[0] && !self.validated[0] && input.a {
            self.validated[0] = true;
            self.sounds.push(SE_KETTEI);
            self.act_held[0] = true;
        }
        if input.b {
            self.validated[0] = false;
        }
        if self.validated[0] {
            if self.choice == 1 {
                self.restart_match();
            } else {
                self.quit_to_title();
            }
            self.validated = [false; 2];
            self.act_held = [false; 2];
            self.counters = [0; 2];
            self.timer = 0;
        }
    }

    /// L'état 0xB, la fin (`FUN_0041f580`) : la musique du générique à la
    /// première image, le générique ; passé l'image 200, A le passe (un A tenu
    /// avant compte comme tenu). À sa fin, retour au titre.
    fn update_ending(&mut self, input: &Buttons) {
        self.timer += 1;
        if self.timer == 1 {
            self.sounds.push_music(BGM_ED);
        }
        self.credits.update(self.timer as i32);
        if !input.a && !input.b && !input.c {
            self.act_held[0] = false;
        }
        if self.timer < ENDING_SKIPPABLE {
            if input.a {
                self.act_held[0] = true;
            }
        } else if !self.act_held[0] && !self.skip && input.a {
            self.skip = true;
            self.act_held[0] = true;
        }
        if self.timer == ENDING_FRAMES || self.skip {
            self.credits.clear();
            self.skip = false;
            self.validated = [false; 2];
            self.hold_all();
            self.quit_to_title();
        }
    }

    /// Recommence le match en cours (`FUN_0040c220`, `FUN_008696e0`), qui
    /// garde la suite du `rand()`.
    fn restart_match(&mut self) {
        self.take_back_rng();
        self.start_match_quietly();
    }

    /// Le `rand()` du match fini rendu au jeu.
    fn take_back_rng(&mut self) {
        if let Some(m) = self.game_match.take() {
            self.rng = m.rng.clone();
        }
    }

    /// Quitte la partie pour le titre, où le menu garde le mode choisi : la
    /// musique s'arrête (`FUN_00420bf0`), le titre relance la sienne à sa
    /// 1ʳᵉ image.
    fn quit_to_title(&mut self) {
        self.take_back_rng();
        self.stop_music();
        self.paused = false;
        self.enter(State::Title);
    }

    /// Lève toutes les gardes des boutons : un bouton tenu en changeant
    /// d'écran n'y agit qu'une fois relâché.
    fn hold_all(&mut self) {
        self.nav_held = [true; 2];
        self.act_held = [true; 2];
    }

    /// Les gardes d'un joueur retombent quand il relâche les boutons qu'elles
    /// gardent : A, B et C, puis les quatre directions.
    fn release_guards(&mut self, j: usize, input: &Buttons) {
        if !input.a && !input.b && !input.c {
            self.act_held[j] = false;
        }
        if !input.up && !input.down && !input.left && !input.right {
            self.nav_held[j] = false;
        }
    }

    /// Le curseur d'un joueur sur l'anneau des combattants, tant que son
    /// choix n'est pas validé : gauche/droite le font tourner (table
    /// d'adjacence), C bascule le mode « au hasard », qui le pose sur une
    /// sorte tirée toutes les 8 images.
    fn move_cursor(&mut self, j: usize, input: &Buttons) {
        if !self.validated[j] && !self.nav_held[j] && (input.left || input.right) {
            self.sounds.push(SE_CURSOR);
            self.fighters[j] = if input.left {
                nav_left(self.fighters[j], self.boss_unlocked)
            } else {
                nav_right(self.fighters[j], self.boss_unlocked)
            };
            self.nav_held[j] = true;
            self.counters[j] = 0;
        }
        if input.c && !self.act_held[j] && !self.validated[j] {
            self.act_held[j] = true;
            self.random_pick[j] = !self.random_pick[j];
        }
        if self.random_pick[j] && self.timer.is_multiple_of(8) {
            self.sounds.push(SE_CURSOR);
            let pick = if self.boss_unlocked {
                self.rng.below(9)
            } else {
                self.rng.below(8)
            };
            self.fighters[j] = i32::from(pick) + 1;
            self.counters[j] = 0;
        }
    }

    /// A valide le choix d'un joueur : son `kettei.suk` et la voix du
    /// combattant.
    fn validate_fighter(&mut self, j: usize, input: &Buttons) {
        if !self.act_held[j] && !self.validated[j] && input.a {
            self.validated[j] = true;
            self.sounds.push(SE_KETTEI);
            self.act_held[j] = true;
            self.random_pick[j] = false;
            self.sounds.push(VOICE[(self.fighters[j] - 1) as usize]);
        }
    }

    /// Les disques décoratifs des sélections : ils avancent, un nouveau part
    /// toutes les 10 images.
    fn selection_decor(&mut self) {
        self.decor.update();
        if self.timer.is_multiple_of(10) {
            self.decor.launch(&self.rng, 10.0, 0x28);
        }
    }

    /// Sélection des combattants d'ARCADE (`FUN_0041e710`) : le curseur du
    /// joueur 0 ([`World::move_cursor`]), A valide, B quitte le mode « au
    /// hasard » ou revient au titre. Un choix validé est définitif.
    fn update_charsel(&mut self, input: &Buttons) {
        self.counters[0] += 1;
        self.release_guards(0, input);
        self.selection_decor();
        self.move_cursor(0, input);
        if !self.act_held[0] && !self.validated[0] {
            self.validate_fighter(0, input);
            if self.validated[0] && self.ready.is_none() {
                self.ready = Some(0);
            }
        }
        if input.b && !self.act_held[0] && self.ready.is_none() {
            self.act_held[0] = true;
            if self.random_pick[0] {
                self.random_pick[0] = false;
            } else {
                self.back_to_title();
            }
        }
    }

    /// Sélection VERSUS (`FUN_0041f960`) : chaque joueur mène son curseur
    /// ([`World::move_cursor`]) et valide avec A ; B annule son choix, quitte
    /// son mode « au hasard », ou revient au titre. Dès qu'un combattant est
    /// validé, son joueur fait défiler les stages avec haut/bas (les six,
    /// puis « au hasard ») et confirme avec A. Les deux combattants validés
    /// et le stage confirmé, la sélection se termine 40 images plus tard.
    fn update_versus_select(&mut self, input: &[Buttons; 2]) {
        for c in &mut self.counters {
            *c += 1;
        }
        self.selection_decor();
        for (j, b) in input.iter().enumerate() {
            self.release_guards(j, b);
        }
        for (j, b) in input.iter().enumerate() {
            self.move_cursor(j, b);
        }
        for (j, b) in input.iter().enumerate() {
            self.validate_fighter(j, b);
        }
        for (j, b) in input.iter().enumerate() {
            if b.b && !self.act_held[j] && self.ready.is_none() {
                self.act_held[j] = true;
                if self.validated[j] {
                    self.validated[j] = false;
                    self.stage_confirmed = false;
                } else if self.random_pick[j] {
                    self.random_pick[j] = false;
                } else {
                    self.validated = [false; 2];
                    self.stage_confirmed = false;
                    self.back_to_title();
                    return;
                }
            }
        }
        for (j, b) in input.iter().enumerate() {
            if !self.validated[j] || self.nav_held[j] || self.stage_confirmed {
                continue;
            }
            let step = if b.up {
                RANDOM_STAGE
            } else if b.down {
                1
            } else {
                continue;
            };
            self.sounds.push(SE_CURSOR);
            self.nav_held[j] = true;
            self.stage = (self.stage + step) % (RANDOM_STAGE + 1);
        }
        for (j, b) in input.iter().enumerate() {
            if !self.act_held[j] && self.validated[j] && !self.stage_confirmed && b.a {
                self.stage_confirmed = true;
                self.sounds.push(SE_KETTEI);
            }
        }
        if self.validated == [true; 2] && self.stage_confirmed && self.ready.is_none() {
            self.ready = Some(0);
        }
    }

    /// B à une sélection, sans choix à défaire : retour à l'écran-titre. La
    /// musique s'arrête (`FUN_00420bf0`), le titre relance la sienne à sa
    /// 1ʳᵉ image.
    fn back_to_title(&mut self) {
        self.stop_music();
        self.enter(State::Title);
    }

    fn enter(&mut self, state: State) {
        self.state = state;
        self.timer = 0;
    }

    /// Le menu MODE SELECT (`FUN_0041e310`, puis la suite de l'état 3) : les
    /// deux joueurs font tourner la sélection avec haut/bas (avec bouclage)
    /// et la valident avec A, sauf ARCADE, que seul le joueur 0 valide. Pour
    /// ARCADE, valider ouvre le sous-menu de la difficulté, que seul le
    /// joueur 0 mène : haut/bas y choisissent l'option, A mène à la sélection
    /// des combattants, B revient au menu.
    fn update_menu(&mut self, input: &[Buttons; 2]) {
        for (j, b) in input.iter().enumerate() {
            if !b.a && !b.b {
                self.act_held[j] = false;
            }
            if !b.up && !b.down {
                self.nav_held[j] = false;
            }
        }
        if !self.menu_validated {
            for (j, b) in input.iter().enumerate() {
                if let Some(step) = self.menu_step(j, b) {
                    self.menu = (self.menu + step).rem_euclid(3);
                }
            }
            for (j, b) in input.iter().enumerate() {
                if b.a && !self.act_held[j] && (j == 0 || self.menu != ARCADE) {
                    // L'original joue kettei.suk sauf pour EXIT.
                    if self.menu != EXIT {
                        self.sounds.push(SE_KETTEI);
                    }
                    self.act_held[j] = true;
                    self.menu_validated = true;
                }
            }
        } else {
            let b = &input[0];
            if let Some(step) = self.menu_step(0, b) {
                self.arcade_option = (self.arcade_option + step).rem_euclid(3);
            }
            if b.a && !self.act_held[0] {
                self.act_held[0] = true;
                self.sounds.push(SE_KETTEI);
                // ARCADE → sélection des combattants (état 4).
                self.open_selection(false);
                return;
            }
            if b.b && !self.act_held[0] {
                self.act_held[0] = true;
                self.menu_validated = false;
            }
        }
        if self.menu_validated {
            match self.menu {
                EXIT => self.quit = true,
                VERSUS => self.open_selection(true),
                _ => {}
            }
        }
    }

    /// Le pas d'un joueur dans un menu vertical (−1 vers le haut, +1 vers le
    /// bas), avec son son ; None sans appui nouveau.
    fn menu_step(&mut self, j: usize, input: &Buttons) -> Option<i32> {
        if self.nav_held[j] {
            return None;
        }
        let step = if input.up {
            -1
        } else if input.down {
            1
        } else {
            return None;
        };
        self.sounds.push(SE_CURSOR);
        self.nav_held[j] = true;
        Some(step)
    }

    /// Ouvre la sélection d'ARCADE (état 4) ou de VERSUS (état 0xC) : la
    /// musique du titre s'arrête (`FUN_00420bf0`), la sélection lance la
    /// sienne à sa 30ᵉ image ; les curseurs repartent des premiers
    /// combattants, et un bouton tenu n'y agit qu'une fois relâché.
    fn open_selection(&mut self, versus: bool) {
        self.menu_validated = false;
        self.stop_music();
        self.versus = versus;
        self.enter(if versus {
            State::VersusSelect
        } else {
            State::CharSelect
        });
        self.fighters = FIRST_FIGHTERS;
        self.validated = [false; 2];
        self.random_pick = [false; 2];
        self.stage_confirmed = false;
        self.ready = None;
        self.counters = [0; 2];
        self.paused = false;
        self.start_held = [false; 2];
        self.hold_all();
        if !versus {
            self.arcade = Arcade::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use port_kit::rollback::{Rollback, World as _};

    /// Deux copies en ligne, du titre à la fin d'un match, avec des paquets en
    /// retard, dans le désordre ou perdus.
    #[test]
    fn deux_copies_en_ligne_restent_les_memes() {
        let mut sides = [0, 1].map(|me| Rollback::new(World::new(false), me));
        let hands = Rng::new(3);
        let mut way: Vec<(u32, usize, Vec<u8>)> = Vec::new();
        let mut held = [0; 2];
        let mut fought = false;
        for now in 0..12_000 {
            for me in 0..2 {
                // Le menu VERSUS, puis les combattants et le stage validés ;
                // ensuite, des touches au hasard, sans Start.
                held[me] = match (now, me) {
                    (280..285, 0) => Buttons { down: true, ..Buttons::default() }.bits(),
                    (300..305, 0) | (380..385, _) | (400..405, 0) => Buttons { a: true, ..Buttons::default() }.bits(),
                    (700.., _) if now % 6 == 0 => (hands.next_u15() & hands.next_u15()) as u8 & 0x7f,
                    (700.., _) => held[me],
                    _ => 0,
                };
                for (_, _, data) in way.extract_if(.., |p| p.0 <= now && p.1 == me) {
                    sides[me].read(&data);
                }
                sides[me].tick(held[me]);
                if hands.below(10) != 0 {
                    way.push((now + 3 + u32::from(hands.below(5)), 1 - me, sides[me].write()));
                }
                assert!(!sides[me].apart(), "tour {now}");
                fought |= sides[me].world().state == State::Match;
            }
        }
        assert!(fought && sides.iter().all(|s| s.replayed() > 1000 && s.frame() > 11_000));
        // La partie avance de la même façon sans réseau.
        let mut alone = World::new(false);
        let mut same = alone.clone();
        for _ in 0..300 {
            assert_eq!(alone.step([0; 2]), same.step([0; 2]));
        }
        assert_eq!(alone.fingerprint(), same.fingerprint());
    }

    /// L'anneau de la sélection fait le tour des combattants offerts, et les
    /// deux sens se défont l'un l'autre.
    #[test]
    fn l_anneau_passe_par_le_boss_une_fois_debloque() {
        for (boss, count) in [(false, 8), (true, 9)] {
            let mut seen = Vec::new();
            let mut c = 1;
            loop {
                seen.push(c);
                let next = nav_right(c, boss);
                assert_eq!(nav_left(next, boss), c);
                c = next;
                if c == 1 {
                    break;
                }
            }
            assert_eq!((seen.len(), seen.contains(&9)), (count, boss));
        }
    }
}
