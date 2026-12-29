//! Bibliothèque du portage de Crazy Power Disc Perfect, que le binaire
//! (`main.rs`) assemble : l'accès aux données du jeu et leur décodage, le
//! son, les entrées, le rendu, les écrans ([`game`]), le moteur du match
//! ([`engine`]) et son dessin ([`matchview`]).

pub mod audio;
pub mod bmp;
pub mod body;
pub mod data;
pub mod disc;
pub mod disc_frames;
pub mod effects_view;
pub mod engine;
pub mod game;
pub mod game_sprites;
pub mod gauge_panel;
pub mod gfx;
pub mod input;
pub mod matchview;
pub mod overlays_view;
pub mod particles;
pub mod progress;
pub mod render;
pub mod rng;
pub mod screens;
pub mod sheets;
pub mod sound;
pub mod stage_view;
pub mod world;
