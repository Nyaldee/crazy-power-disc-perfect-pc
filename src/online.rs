//! Le jeu en ligne, à côté du jeu : choisit comment rejoindre l'autre joueur,
//! puis lance le jeu ; ouvre aussi un relais ([`port_kit::lobby::launch`]).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crazy_power_disc_perfect_pc::progress::Progress;

fn main() {
    port_kit::lobby::launch("Crazy Power Disc Perfect", "crazy_power_disc_perfect", &Progress::load().save);
}
