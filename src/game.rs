//! Le jeu autour de la partie ([`World`]) : ses fichiers, ses sons, et le
//! dessin de chaque écran, porté de `FUN_00419540` — sous-rectangles des
//! atlas, positions et fondus relevés dans `decompiled/` (voir
//! `docs/moteur.md`).
//!
//! Les images du jeu (`cpdp_data/*.ghp`) sont des atlas 2048×1024 : on en
//! dessine toujours un sous-rectangle, jamais l'atlas entier.

use std::collections::HashMap;
use std::sync::Arc;

use crate::audio::{self, Audio, Pcm};
use crate::data::Assets;
use crate::game_sprites::GameSprite;
use crate::gfx::Gfx;
use crate::input::Buttons;
use crate::matchview::View;
use crate::progress::Progress;
use crate::render::{Blend, Renderer, SCREEN};
use crate::rng::Rng;
use crate::screens::{self, ScreenView};
use crate::sheets::Sheets;
use crate::sound;
use crate::world::{ARCADE, Music, State, VERSUS, World};

pub struct Game {
    assets: Assets,
    gfx: Gfx,
    audio: Audio,
    /// Sons décodés, mis en cache par nom de fichier `.suk`.
    pcm_cache: HashMap<String, Arc<Pcm>>,
    /// La partie à montrer.
    world: World,
    /// La musique qui joue.
    music: Music,
    /// Ce que le dessin du match garde d'une image à l'autre.
    match_view: View,
    /// Ce qui reste d'une partie à l'autre : le boss débloqué.
    pub progress: Progress,
    /// Demande de fermeture ; lue par la fenêtre.
    pub quit: bool,
}

impl Game {
    pub fn new(assets: Assets, audio: Audio, progress: Progress) -> Game {
        Game {
            assets,
            gfx: Gfx::new(),
            audio,
            pcm_cache: HashMap::new(),
            world: World::new(progress.boss_unlocked()),
            music: Music::default(),
            match_view: View::new(),
            progress,
            quit: false,
        }
    }

    /// Un son `.suk` décodé (en cache). None s'il manque ou est illisible.
    fn pcm(&mut self, name: &str) -> Option<Arc<Pcm>> {
        if let Some(p) = self.pcm_cache.get(name) {
            return Some(p.clone());
        }
        let bytes = self.assets.ogg(name).ok()?;
        let pcm = Arc::new(audio::decode(bytes)?);
        self.pcm_cache.insert(name.to_string(), pcm.clone());
        Some(pcm)
    }

    /// Une image de jeu (60 Hz), avec les boutons tenus cette image par chaque
    /// joueur.
    pub fn update(&mut self, input: &[Buttons; 2]) {
        let effects = self.world.frame(input);
        self.quit |= self.world.quit;
        if self.world.boss_unlocked && !self.progress.boss_unlocked() {
            self.progress.unlock_boss();
        }
        self.play(&effects);
    }

    /// Montre la partie jouée en ligne, et joue ses bruitages. C'est une
    /// copie : le dessin, qui tire dans son `rand()`, ne change pas la partie.
    pub fn show(&mut self, world: World, effects: &[u32]) {
        self.world = world;
        self.play(effects);
    }

    /// Revient au début, après une partie en ligne.
    pub fn restart(&mut self) {
        self.world = World::new(self.progress.boss_unlocked());
        self.play(&[]);
    }

    /// Joue les bruitages demandés (la table de `FUN_00830960`) et met la
    /// musique à celle de la partie.
    fn play(&mut self, effects: &[u32]) {
        for pcm in effects.iter().filter_map(|&id| self.pcm(sound::file(id)?)).collect::<Vec<_>>() {
            self.audio.play_effect(pcm);
        }
        if self.music != self.world.music {
            self.music = self.world.music;
            self.audio.stop_music();
            let id = self.music.id;
            if let Some((id, pcm)) = id.and_then(|id| Some((id, self.pcm(sound::file(id)?)?))) {
                self.audio.play_music(pcm, sound::music_loops(id));
            }
        }
    }

    pub fn draw(&mut self, r: &mut Renderer) {
        match self.world.state {
            State::Boot => {}
            State::Logo => self.draw_logo(r),
            State::Title => self.draw_title(r),
            State::CharSelect => self.draw_screen(r, screens::select),
            State::VersusSelect => self.draw_screen(r, screens::versus_select),
            State::Intro => self.draw_screen(r, screens::intro),
            State::Versus => self.draw_screen(r, screens::versus),
            State::Match => {
                if let Some(m) = &self.world.game_match {
                    crate::matchview::draw(
                        r,
                        &mut self.gfx,
                        &mut self.assets,
                        m,
                        &mut self.match_view,
                    );
                }
                // La pause (`FUN_00878240`, `FUN_00878610`, l'option), par-dessus.
                if self.world.paused {
                    let choice = self.world.choice;
                    self.draw_menu(r, |size, rng| screens::pause(choice, size, rng));
                }
            }
            State::Ending => {
                let (timer, credits) = (self.world.timer as i32, &self.world.credits);
                let Some(sh) = Sheets::load(r, &mut self.gfx, &mut self.assets, &screens::SLOTS)
                else {
                    return;
                };
                let list = screens::ending(timer, credits, &|slot| sh.size(slot));
                sh.draw(r, &list);
            }
            State::Continue => {
                let choice = self.world.choice;
                self.draw_menu(r, |size, rng| screens::continue_screen(choice, size, rng));
            }
        }
    }

    /// La pause ou l'écran d'après défaite, qui tirent sur le `rand()` du match
    /// en cours ou, sans match, sur celui du jeu.
    fn draw_menu(
        &mut self,
        r: &mut Renderer,
        sprites: impl FnOnce(&dyn Fn(u8) -> [f32; 2], &Rng) -> Vec<GameSprite>,
    ) {
        let Some(sh) = Sheets::load(r, &mut self.gfx, &mut self.assets, &screens::SLOTS) else {
            return;
        };
        let rng = self.world.game_match.as_ref().map_or(&self.world.rng, |m| &m.rng);
        let list = sprites(&|slot| sh.size(slot), rng);
        sh.draw(r, &list);
    }

    /// Logo (état 1) : une couche additive en fond, puis la bande du logo
    /// « PRESENTED BY DONGURI GAMES » qui disparaît en fondu après la 160e
    /// frame. Sous-rectangles de `SYSTEM_02` et positions relevés de
    /// `FUN_00878b10` / `FUN_00878f10`.
    fn draw_logo(&mut self, r: &mut Renderer) {
        let Ok(s) = self.gfx.sprite(r, &mut self.assets, "SYSTEM_02.ghp") else {
            return;
        };
        // Couche additive (FUN_00878f10) : source (0,69)-(320,293) étirée.
        s.blit(
            r,
            [0.0, 69.0, 320.0, 293.0],
            [0.0, 17.0, 640.0, 446.0],
            [1.0; 4],
            Blend::Add,
        );
        // Bande du logo (FUN_00878b10) : source (0,0)-(641,67) ; fondu
        // (alpha = 1 jusqu'à la frame 160, puis 1 − (t−160)·0.025).
        let alpha = if self.world.timer < 161 {
            1.0
        } else {
            (1.0 - (self.world.timer - 160) as f32 * 0.025).max(0.0)
        };
        s.blit(
            r,
            [0.0, 0.0, 641.0, 67.0],
            [0.0, 206.0, 640.0, 68.0],
            [1.0, 1.0, 1.0, alpha],
            Blend::Normal,
        );
    }

    /// Écran-titre (état 3) : le fond `SYSTEM_01` plein écran, puis la version
    /// surlignée de l'option choisie dessinée par-dessus (comme
    /// `FUN_00877100` + `FUN_008774d0`). Les options atténuées sont déjà dans
    /// le fond ; la brillante vient de la zone de l'atlas sous le titre.
    fn draw_title(&mut self, r: &mut Renderer) {
        let Ok(s) = self.gfx.sprite(r, &mut self.assets, "SYSTEM_01.ghp") else {
            return;
        };
        s.blit(
            r,
            [0.0, 0.0, 641.0, 481.0],
            [0.0, 0.0, SCREEN.0, SCREEN.1],
            [1.0; 4],
            Blend::Normal,
        );
        // Option surlignée : (source dans l'atlas) → (position à l'écran).
        let (src, dst) = match self.world.menu {
            ARCADE => ([0.0, 481.0, 324.0, 507.0], [157.0, 362.0, 323.0, 25.0]),
            VERSUS => ([0.0, 507.0, 324.0, 533.0], [158.0, 386.0, 323.0, 25.0]),
            _ => ([0.0, 533.0, 324.0, 559.0], [159.0, 409.0, 323.0, 25.0]),
        };
        // Additive (`SRCBLEND = SRCALPHA`, `DESTBLEND = ONE`) : le fond noir
        // de la bande n'ajoute rien.
        let color = self.flicker();
        s.blit(r, src, dst, color, Blend::Add);
        // Le sous-menu ARCADE (`FUN_008779a0`, `FUN_00877d70`) : son cadre en
        // alpha normal, puis l'option choisie, additive et clignotante comme
        // celle du menu.
        if self.world.menu_validated && self.world.menu == ARCADE {
            s.blit(
                r,
                [0.0, 631.0, 329.0, 717.0],
                [156.0, 346.0, 328.0, 85.0],
                [1.0; 4],
                Blend::Normal,
            );
            let (src, dst) = match self.world.arcade_option {
                0 => ([0.0, 559.0, 316.0, 583.0], [161.0, 362.0, 315.0, 23.0]),
                1 => ([0.0, 583.0, 316.0, 607.0], [162.0, 386.0, 315.0, 23.0]),
                _ => ([0.0, 607.0, 316.0, 631.0], [161.0, 410.0, 315.0, 23.0]),
            };
            let color = self.flicker();
            s.blit(r, src, dst, color, Blend::Add);
        }
    }

    /// Le clignotement d'une option surlignée : pleine, ou à 0,6 d'opacité, au
    /// hasard à chaque image (`1 − (rand() % 2)·0,4`).
    fn flicker(&mut self) -> [f32; 4] {
        let dim = (self.world.rng.next_u15() % 2) as f32 * 0.4;
        [1.0, 1.0, 1.0, 1.0 - dim]
    }

    /// Un des écrans entre le menu et le match ([`crate::screens`]).
    fn draw_screen(&mut self, r: &mut Renderer, sprites: screens::Compose) {
        let Some(sh) = Sheets::load(r, &mut self.gfx, &mut self.assets, &screens::SLOTS) else {
            return;
        };
        let view = ScreenView {
            timer: self.world.timer as i32,
            counters: self.world.counters,
            fighters: self.world.fighters,
            validated: self.world.validated,
            char9_unlocked: self.world.boss_unlocked,
            stage: self.world.stage,
            stage_confirmed: self.world.stage_confirmed,
            beaten: self.world.arcade.beaten,
            decor: &self.world.decor,
            rng: &self.world.rng,
        };
        let list = sprites(&view, &|slot| sh.size(slot));
        sh.draw(r, &list);
    }
}
