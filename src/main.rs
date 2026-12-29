//! « Crazy Power Disc Perfect » (PC, DONGURI, 2006) : portage moderne non
//! officiel.
//!
//! Le jeu d'origine est un jeu de combat au disque volant en Direct3D 9. Ce
//! portage rejoue la même logique, réécrite en Rust d'après l'exécutable
//! (décompilé avec Ghidra, voir Tools/), en lisant la copie du joueur
//! (dossier `cpdp_data`), par-dessus une fenêtre OpenGL cross-platform.
//!
//! Aucun fichier du jeu n'est inclus dans ce dépôt : le joueur fournit sa
//! propre copie (voir README.md).
//!
//! Ici, la fenêtre, les entrées et la boucle à 60 images par seconde ; le jeu
//! lui-même est dans la bibliothèque (docs/moteur.md).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use miniquad::*;
use port_kit::clock::Pace;
use port_kit::lobby::Way;
use port_kit::online::{Online, Turn};
use port_kit::pad::{Buttons as Pad, Pads};
use port_kit::snapshot::Snapshot;
use port_kit::window::{Fullscreen, stay_awake, viewport};
use port_kit::{crash, original};

use crazy_power_disc_perfect_pc::audio::Audio;
use crazy_power_disc_perfect_pc::data::Assets;
use crazy_power_disc_perfect_pc::game::Game;
use crazy_power_disc_perfect_pc::input::Buttons;
use crazy_power_disc_perfect_pc::progress::Progress;
use crazy_power_disc_perfect_pc::render::{Renderer, SCREEN};
use crazy_power_disc_perfect_pc::world::World;

/// Le titre d'origine, à la barre de la fenêtre.
const TITLE: &str = "クレイジーパワーディスク パーフェクト";
/// Le titre des messages au joueur.
const NAME: &str = "Crazy Power Disc Perfect";
/// Le jeu et sa version, en ligne : seuls les mêmes se rencontrent.
const ONLINE: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
/// L'image dumpée en debug par défaut (CPDP_DUMP).
#[cfg(debug_assertions)]
const DEFAULT_IMAGE: &str = "SYSTEM_00.ghp";
/// Une image du jeu (60 Hz).
const FRAME: f64 = 1.0 / 60.0;
/// L'écran logique est en 4:3.
const ASPECT: f32 = SCREEN.0 / SCREEN.1;

struct App {
    renderer: Renderer,
    game: Game,
    pads: Pads,
    /// Les boutons tenus au clavier, pour chaque joueur (la manette est
    /// interrogée chaque image).
    held: [Buttons; 2],
    pace: Pace,
    fullscreen: Fullscreen,
    /// Le mode de test (variables CPDP_*).
    test: Option<Snapshot>,
    /// La partie en ligne (F2, ou la ligne de commande).
    online: Online<World>,
}

impl App {
    fn new(assets: Assets, progress: Progress, test: Option<Snapshot>, fullscreen: Fullscreen) -> App {
        let audio = if test.is_some() { Audio::silent() } else { Audio::new() };
        let mut online = Online::new(NAME, ONLINE, |settings| World::new(settings == [1]));
        if let Some(way) = Way::from_args(std::env::args().skip(1)) {
            online.open(Some(way), &progress.save, vec![progress.boss_unlocked().into()]);
        }
        App {
            renderer: Renderer::screen(),
            game: Game::new(assets, audio, progress),
            pads: Pads::new(),
            held: [Buttons::default(); 2],
            pace: Pace::new(),
            fullscreen,
            test,
            online,
        }
    }

    /// Les boutons logiques de chaque joueur cette image : son clavier tenu
    /// et sa manette (la première branchée pour le joueur 1, la deuxième pour
    /// le joueur 2 ; A, B et X pour A, B, C, Start pour Start). Start+Select,
    /// sur n'importe quelle manette, quitte.
    fn buttons(&mut self) -> [Buttons; 2] {
        let pads = self.pads.poll();
        if pads.iter().any(Pad::quit) {
            self.game.quit = true;
        }
        let mut players = self.held;
        for (b, p) in players.iter_mut().zip(&pads) {
            b.up |= p.up;
            b.down |= p.down;
            b.left |= p.left;
            b.right |= p.right;
            b.a |= p.a;
            b.b |= p.b;
            b.c |= p.x;
            b.start |= p.start;
        }
        players
    }

    fn quit(&mut self) {
        self.online.leave();
        window::order_quit();
    }

    /// Une image : en ligne si l'autre joueur est là, avec mes boutons, ceux du
    /// joueur 1 quelle que soit ma place ; sinon ici, à un ou deux joueurs.
    fn frame(&mut self, buttons: [Buttons; 2]) {
        match self.online.tick(buttons[0].bits(), &mut self.game.progress.save) {
            Turn::Alone => self.game.update(&buttons),
            Turn::Played(effects) => {
                let Some(world) = self.online.game().map(|game| game.world().clone()) else { return };
                if world.quit {
                    // EXIT quitte la partie en ligne, pas le jeu de l'autre.
                    self.online.leave();
                    self.game.restart();
                } else {
                    self.game.show(world, &effects);
                }
            }
            Turn::Over => self.game.restart(),
        }
    }

    /// Les boutons des commandes d'un test : up, down, left, right, a, b, c ou
    /// start pour le joueur 1, « p2. » devant pour le joueur 2.
    fn commands(commands: &[String]) -> [Buttons; 2] {
        let mut players = [Buttons::default(); 2];
        for command in commands {
            let (player, name) = command.strip_prefix("p2.").map_or((0, command.as_str()), |name| (1, name));
            let b = &mut players[player];
            match name {
                "up" => b.up = true,
                "down" => b.down = true,
                "left" => b.left = true,
                "right" => b.right = true,
                "a" => b.a = true,
                "b" => b.b = true,
                "c" => b.c = true,
                "start" => b.start = true,
                _ => {}
            }
        }
        players
    }

    /// Le bouton logique d'une touche du clavier (None si aucune). Joueur 1 :
    /// les flèches, Z (ou Entrée), X (ou Retour arrière) et C pour A, B, C,
    /// Espace pour Start. Joueur 2 : W, A, S, D, puis J, K, L pour A, B, C, I
    /// pour Start.
    fn button(&mut self, key: KeyCode) -> Option<&mut bool> {
        let [p1, p2] = &mut self.held;
        Some(match key {
            KeyCode::Up => &mut p1.up,
            KeyCode::Down => &mut p1.down,
            KeyCode::Left => &mut p1.left,
            KeyCode::Right => &mut p1.right,
            KeyCode::Enter | KeyCode::KpEnter | KeyCode::Z => &mut p1.a,
            KeyCode::X | KeyCode::Backspace => &mut p1.b,
            KeyCode::C => &mut p1.c,
            KeyCode::Space => &mut p1.start,
            KeyCode::W => &mut p2.up,
            KeyCode::S => &mut p2.down,
            KeyCode::A => &mut p2.left,
            KeyCode::D => &mut p2.right,
            KeyCode::J => &mut p2.a,
            KeyCode::K => &mut p2.b,
            KeyCode::L => &mut p2.c,
            KeyCode::I => &mut p2.start,
            _ => return None,
        })
    }
}

impl EventHandler for App {
    fn update(&mut self) {
        if let Some(test) = &mut self.test {
            let buttons = App::commands(&test.step());
            self.frame(buttons);
            return;
        }
        stay_awake();
        // La manette est interrogée une fois par image, comme le clavier.
        let buttons = self.buttons();
        // Cadence fixe : une image de logique par 1/60 s.
        for _ in 0..self.pace.frames(FRAME) {
            self.frame(buttons);
        }
        if self.game.quit {
            self.quit();
        }
    }

    fn draw(&mut self) {
        self.renderer.frame(viewport(ASPECT), |r| self.game.draw(r));
        if self.test.as_ref().is_some_and(Snapshot::shoot) {
            if let Some(game) = self.online.game() {
                println!("en ligne : {} images, {} rejouées", game.frame(), game.replayed());
            }
            std::process::exit(0);
        }
    }

    /// Alt+Entrée ou F11 : fenêtre ou plein écran sans bordure. F2 : jouer en
    /// ligne. Échap quitte.
    /// Les autres touches alimentent les boutons logiques.
    fn key_down_event(&mut self, key: KeyCode, mods: KeyMods, repeat: bool) {
        if repeat {
            return;
        }
        if key == KeyCode::Escape {
            self.quit();
            return;
        }
        if key == KeyCode::F2 {
            let boss = vec![self.game.progress.boss_unlocked().into()];
            self.online.open(None, &self.game.progress.save, boss);
            return;
        }
        if self.fullscreen.key(key, mods) {
            self.game.progress.save.set_borderless(self.fullscreen.on());
            return;
        }
        if let Some(b) = self.button(key) {
            *b = true;
        }
    }

    /// La fenêtre se ferme.
    fn quit_requested_event(&mut self) {
        self.online.leave();
    }

    fn key_up_event(&mut self, key: KeyCode, _mods: KeyMods) {
        if let Some(b) = self.button(key) {
            *b = false;
        }
    }
}

fn main() {
    let mut progress = Progress::load();
    let test = Snapshot::from_env("CPDP");
    if test.is_some() {
        progress.save = progress.save.detached();
    } else {
        crash::report(NAME, env!("CARGO_PKG_VERSION"), &progress.save);
    }
    let Some(assets) = original::open(NAME, "bin", &mut progress.save, open_game) else { return };

    // Debug : CPDP_DUMP=<fichier.png> décode une image (CPDP_IMAGE, défaut
    // SYSTEM_00.ghp) et quitte — vérifie la chaîne de données sans ouvrir de
    // fenêtre.
    #[cfg(debug_assertions)]
    if let Ok(dump) = std::env::var("CPDP_DUMP") {
        let mut assets = assets;
        let name = std::env::var("CPDP_IMAGE").unwrap_or_else(|_| DEFAULT_IMAGE.to_string());
        let img = match assets.image(&name) {
            Ok(img) => img,
            Err(e) => return port_kit::message::error(NAME, &format!("Could not load {name}: {e}")),
        };
        let png = port_kit::png::encode(img.width, img.height, &img.rgba);
        std::fs::write(&dump, png).expect("écriture du PNG");
        println!("{name} : {}x{} -> {dump}", img.width, img.height);
        return;
    }

    let conf = conf::Conf {
        window_title: TITLE.to_string(),
        window_width: 960,
        window_height: 720,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    };
    let fullscreen = test.is_none() && progress.save.borderless();
    port_kit::window::start(conf, fullscreen, move |fullscreen| Box::new(App::new(assets, progress, test, fullscreen)));
}

/// Le jeu du joueur : la première image CD `.bin` qui le contient, au chemin
/// donné dans la sauvegarde, à côté de l'exécutable ou (en debug) à la racine
/// du dépôt ; sinon un message pour lui. Le contenu suffit à le reconnaître :
/// aucune marque à retenir.
fn open_game(path: &str, _known: &str) -> Result<(Assets, String), String> {
    let dev = cfg!(debug_assertions).then_some(env!("CARGO_MANIFEST_DIR"));
    let mut unreadable = None;
    for bin in original::find(path, "bin", dev) {
        match Assets::open(&bin) {
            Ok(assets) => return Ok((assets, String::new())),
            Err(e) => unreadable = unreadable.or(Some(format!("Could not read {}:\n{e}", bin.display()))),
        }
    }
    Err(unreadable.unwrap_or_else(|| {
        "Game disc image not found.\n\nPut your own copy of the game's CD image (a \".bin\" file) next to this executable (see README).".to_string()
    }))
}
