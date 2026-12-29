//! Le corps de la sorte 4 : `FUN_005e0f50` (joueur 0), `FUN_005eabd0`
//! (joueur 1), et sa traînée, `FUN_005e6050` et `FUN_005efcd0`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 4.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_00409d90`, `FUN_00409e00`) :
/// ses feuilles `T`, et la quatrième de jet, que le jeu lui prête.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "T_00.ghp",
        1 => "T_01.ghp",
        2 => "T_02.ghp",
        3 => "J_03.ghp",
        10 => "T_10.ghp",
        0x0f => "CUT_IN_T.ghp",
        0x14 => "T_00_2.ghp",
        0x15 => "T_01_2.ghp",
        0x16 => "T_02_2.ghp",
        0x17 => "J_03_2.ghp",
        0x1e => "T_10_2.ghp",
        0x23 => "CUT_IN_T_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_005e0f50` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    unused_assignments
)]
pub fn p0(
    x: f32,
    y: f32,
    z: f32,
    substate: i32,
    state: i32,
    rng: &Rng,
    sheet_size: [f32; 2],
) -> Option<BodyFrame> {
    let jitter_x = f32::from(rng.next_u15() % 10);
    let jitter_y = f32::from(rng.next_u15() % 10);
    let [sheet_w, sheet_h] = sheet_size;
    let mut bottom: f32 = 0.0;
    let mut cycle: i32 = 0;
    let mut fade: f32 = 0.0;
    let mut left: f32 = 0.0;
    let mut pick: i32 = 0;
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 45.0;
            top = (y + z) - 8e+01;
            right = left + 9e+01;
            bottom = top + 112.0;
            cycle = substate % 0x38;
            if cycle < 8 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 91.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 91.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 182.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x18 {
                u0 = 182.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 273.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x20 {
                u0 = 273.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 364.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 364.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 455.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x30 {
                u0 = 455.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 546.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if 0x2f < cycle {
                u0 = 546.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 637.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 639.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 738.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 738.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 837.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 936.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 98.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 197.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 6.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 739.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 739.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 838.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 937.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 99.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 198.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 51.0;
            top = (y + z) - 1e+02;
            right = left + 103.0;
            bottom = top + 136.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 3e+02 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 404.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 508.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 508.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 612.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 716.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 716.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 8.2e+02 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 8.2e+02 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 62.0;
            top = (y + z) - 75.0;
            right = left + 124.0;
            bottom = top + 124.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 125.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 8 {
                u0 = 125.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 2.5e+02 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0xc {
                u0 = 2.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 375.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 375.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 5e+02 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 625.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 625.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 7.5e+02 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 86.0;
            u1 = 172.0;
            if pick == 0 {
                u0 = 0.0;
                u1 = 86.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 32.0;
            top = (y + z) - 85.0;
            right = left + 64.0;
            bottom = top + 114.0;
            u0 = 7.5e+02 / sheet_w;
            v0 = 255.0 / sheet_h;
            u1 = 815.0 / sheet_w;
            v1 = 3.7e+02 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u0 = 815.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 892.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u0 = 892.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 969.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u1 = 814.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 891.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u1 = 891.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 968.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 43.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 171.0;
            u1 = 85.0;
            if pick == 0 {
                u0 = 85.0;
                u1 = -1.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 304.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 419.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 305.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 4.2e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 4.2e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 535.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 535.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 6.5e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 649.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 764.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 6.5e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 765.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 764.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 879.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 765.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 8.8e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = -1.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 1e+02 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 0.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 101.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 101.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 202.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 202.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 303.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 65.0;
            top = (y + z) - 104.0;
            right = left + 162.0;
            bottom = top + 138.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 0;
            }
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 163.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 163.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 326.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 326.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 489.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 489.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 652.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 163.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 163.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 326.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 326.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 489.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 489.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 652.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if 0x21 < substate {
                u0 = 652.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            }
        }
        40 | 70 | 100 | 129 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 7e+01;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u0 = 136.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u0 = 272.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 408.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 136.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 272.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 408.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 544.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        42 => {
            left = x - 5e+01;
            top = (y + z) - 128.0;
            right = left + 152.0;
            bottom = top + 166.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 7 {
                u0 = 153.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 306.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 459.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 153.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 306.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 459.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 612.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            }
        }
        43 => {
            left = x - 71.0;
            top = (y + z) - 9e+01;
            right = left + 1.8e+02;
            bottom = top + 133.0;
            if substate < 0xf {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 181.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 10 {
                u0 = 181.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 362.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 362.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 543.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 543.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 724.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 181.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 181.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 362.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x20 {
                u0 = 362.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 543.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x24 {
                u0 = 543.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 724.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if 0x23 < substate {
                u0 = 724.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 905.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 110 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 117.0;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 152.0 + top;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u0 = 136.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u0 = 272.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 408.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 136.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 272.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 408.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 544.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 | 128 => {
            left = x - 45.0;
            top = (y + z) - 75.0;
            right = left + 91.0;
            bottom = top + 107.0;
            u0 = 4.2e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 512.0 / sheet_w;
            v1 = 108.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 5e+01;
            top = (y + z) - 83.0;
            right = left + 89.0;
            bottom = top + 116.0;
            if substate < 3 {
                u0 = 3.1e+02 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u1 = 4e+02 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 4e+02 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u1 = 4.9e+02 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 3.1e+02 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u1 = 4e+02 / sheet_w;
                v1 = 647.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 41.0;
            top = (y + z) - 9e+01;
            right = left + 82.0;
            bottom = top + 125.0;
            cycle = substate % 0x14;
            if cycle < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 83.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 83.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 166.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 249.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 249.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if 0xf < cycle {
                u0 = 332.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 415.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            u0 = 1.9e+02 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            u1 = 305.0 / sheet_w;
            v1 = 528.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 82.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u0 = 515.0 / sheet_w;
                u1 = 598.0 / sheet_w;
            } else if cycle == 1 {
                u0 = 598.0 / sheet_w;
                u1 = 681.0 / sheet_w;
            } else {
                u0 = 681.0 / sheet_w;
                u1 = 764.0 / sheet_w;
            }
            v0 = 0.0 / sheet_h;
            v1 = 114.0 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 63.0;
            top = (y + z) - 9e+01;
            right = left + 125.0;
            bottom = top + 129.0;
            if substate < 4 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if substate < 8 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if 7 < substate {
                u0 = 896.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1012.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 63.0;
            top = (y + z) - (1.0 - z * 0.005) * 84.0;
            right = (1.0 - z * 0.005) * 126.0 + left;
            bottom = (1.0 - z * 0.005) * 104.0 + top;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 127.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 7 {
                u0 = 127.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 254.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 254.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 381.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 381.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 508.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 508.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 635.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 59.0;
            top = (y + z) - (1.0 - z * 0.005) * 4e+01;
            right = (1.0 - z * 0.005) * 118.0 + left;
            bottom = (1.0 - z * 0.005) * 84.0 + top;
            if substate < 3 {
                u0 = 759.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate == 3 {
                u0 = 6.4e+02 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 7 {
                u0 = 759.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 6.4e+02 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if 10 < substate {
                u0 = 759.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 3e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 76.0;
            bottom = top + 119.0;
            u0 = 892.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u1 = 969.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 0;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 38.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            u0 = 892.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u1 = 969.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 0;
        }
        120 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 258.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u1 = 258.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 517.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u1 = 304.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 419.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        121 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 259.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 259.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 518.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u0 = 305.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 4.2e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        122 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 1;
                u0 = 785.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 8.4e+02 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 7 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 1;
                u0 = 8.4e+02 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 895.0 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 9 {
                u0 = 4.2e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 535.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        123 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 1;
                u0 = 895.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 9.5e+02 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 7 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 1;
                u0 = 9.5e+02 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 1005.0 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 9 {
                u0 = 535.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 6.5e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        124 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u1 = -1.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 2.1e+02 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u1 = 2.1e+02 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 421.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u1 = 649.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        125 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u0 = 0.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 211.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u0 = 211.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 422.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        126 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u1 = 424.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 604.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u1 = 604.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 784.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u1 = 764.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        127 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u0 = 425.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 605.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u0 = 605.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 785.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u0 = 765.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        140 => {
            if substate < 0xe {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 7e+01;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 3 {
                left = x - 41.0;
                top = (y + z) - 9e+01;
                right = left + 82.0;
                bottom = top + 125.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 83.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 10 {
                u0 = 136.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 272.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 408.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 136.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x61 {
                pick = i32::from(rng.next_u15()) % 2;
                u0 = 408.0;
                u1 = 544.0;
                if pick == 0 {
                    u0 = 272.0;
                    u1 = 408.0;
                }
                u1 = u1 / sheet_w;
                u0 = u0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                v1 = 803.0 / sheet_h;
            } else if 0x60 < substate {
                u0 = 544.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        150 => {
            if substate < 9 {
                left = x - (1.0 - z * 0.005) * 6e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1e+02;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            } else {
                left = (x - (1.0 - z * 0.005) * 6e+01) - jitter_x;
                top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1.2e+02 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 7 {
                u0 = 1.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 2.4e+02 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 9 {
                u0 = 2.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.6e+02 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if 8 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u0 = 3.6e+02 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u1 = 4.8e+02 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 4.8e+02 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u1 = 6e+02 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else {
                    u0 = 6e+02 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u1 = 7.2e+02 / sheet_w;
                    v1 = 156.0 / sheet_h;
                }
            }
            sheet = 2;
        }
        200 => {
            left = x - 31.0;
            top = (y + z) - 85.0;
            right = left + 62.0;
            bottom = top + 123.0;
            if substate < 0x15 {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u0 = 6.8e+02 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u1 = 743.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 743.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u1 = 806.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 2 {
                    u0 = 806.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u1 = 869.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                }
            } else {
                u0 = 869.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            }
            sheet = 0;
        }
        201 => {
            left = x - 35.0;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 122.0;
            u0 = 9.6e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 1024.0 / sheet_w;
            v1 = 123.0 / sheet_h;
            sheet = 0;
        }
        202 => {
            left = x - 75.0;
            top = (y + z) - 1e+02;
            right = left + 152.0;
            bottom = top + 135.0;
            if substate < 0x15 {
                u0 = 0.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 153.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 306.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 459.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x25 {
                u0 = 612.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x27 {
                u0 = 765.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 918.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if 0x26 < substate {
                cycle = substate % 5;
                if cycle == 0 {
                    u0 = 0.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 153.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 153.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 306.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 2 {
                    u0 = 306.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 459.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 3 {
                    u0 = 459.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 612.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else {
                    u0 = 612.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 765.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                }
            }
            sheet = 1;
        }
        _ => return None,
    }
    Some(BodyFrame {
        sheet,
        quad: [left, top, right, bottom],
        uv: [u0, v0, u1, v1],
        color: [1.0, 1.0 - fade, 1.0 - fade, 1.0],
    })
}

/// Transcrit de `FUN_005eabd0` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    unused_assignments
)]
pub fn p1(
    x: f32,
    y: f32,
    z: f32,
    substate: i32,
    state: i32,
    rng: &Rng,
    sheet_size: [f32; 2],
) -> Option<BodyFrame> {
    let jitter_x = f32::from(rng.next_u15() % 10);
    let jitter_y = f32::from(rng.next_u15() % 10);
    let [sheet_w, sheet_h] = sheet_size;
    let mut bottom: f32 = 0.0;
    let mut cycle: i32 = 0;
    let mut fade: f32 = 0.0;
    let mut left: f32 = 0.0;
    let mut pick: i32 = 0;
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 45.0;
            top = (y + z) - 8e+01;
            right = left + 9e+01;
            bottom = top + 112.0;
            cycle = substate % 0x38;
            if cycle < 8 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 9e+01 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 9e+01 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 181.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x18 {
                u1 = 181.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 272.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x20 {
                u1 = 272.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 363.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 363.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 454.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x30 {
                u1 = 454.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 545.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if 0x2f < cycle {
                u1 = 545.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 636.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 639.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 738.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 738.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 837.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 936.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 98.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 197.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 6.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 739.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 739.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 838.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 937.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 99.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 198.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 52.0;
            top = (y + z) - 1e+02;
            right = left + 103.0;
            bottom = top + 136.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 299.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 403.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 403.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 507.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 507.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 611.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 715.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 715.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 819.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 819.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 62.0;
            top = (y + z) - 75.0;
            right = left + 124.0;
            bottom = top + 124.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 124.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 8 {
                u1 = 124.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 249.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0xc {
                u1 = 249.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 374.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 374.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 499.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 499.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 624.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 624.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 749.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 172.0;
            u0 = 86.0;
            if pick == 0 {
                u1 = 86.0;
                u0 = 0.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 32.0;
            top = (y + z) - 85.0;
            right = left + 64.0;
            bottom = top + 114.0;
            u1 = 749.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u0 = 814.0 / sheet_w;
            v1 = 3.7e+02 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u1 = 814.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 891.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u1 = 891.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 968.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u0 = 815.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 892.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u0 = 892.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 969.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 85.0;
            u0 = 171.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 85.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 304.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 419.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 305.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 4.2e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 419.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 534.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 534.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 649.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 649.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 764.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 6.5e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 765.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 764.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 879.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 765.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 8.8e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = -1.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 1e+02 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 0.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 101.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = 1e+02 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 201.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = 201.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 302.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 97.0;
            top = (y + z) - 104.0;
            right = left + 162.0;
            bottom = top + 138.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 20;
            }
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 162.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 162.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 325.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 325.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 488.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 488.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 651.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 162.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 162.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 325.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 325.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 488.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = 488.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 651.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if 0x21 < substate {
                u1 = 651.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            }
        }
        40 | 70 | 100 | 129 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 65.0;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u1 = 135.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u1 = 271.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 407.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 135.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 271.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 407.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 543.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        42 => {
            left = x - 102.0;
            top = (y + z) - 128.0;
            right = left + 152.0;
            bottom = top + 166.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 7 {
                u1 = 152.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 305.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 458.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 152.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 305.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 458.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 611.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            }
        }
        43 => {
            left = x - 109.0;
            top = (y + z) - 9e+01;
            right = left + 1.8e+02;
            bottom = top + 133.0;
            if substate < 0xf {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 1.8e+02 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 10 {
                u1 = 1.8e+02 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 361.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 361.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 542.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 542.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 723.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1.8e+02 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 1.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 361.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x20 {
                u1 = 361.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 542.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x24 {
                u1 = 542.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 723.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if 0x23 < substate {
                u1 = 723.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 904.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 110 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - (1.0 - z * 0.005) * 65.0;
            top = (y + z) - (1.0 - z * 0.005) * 117.0;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 152.0 + top;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u1 = 135.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u1 = 271.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 407.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 135.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 271.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 407.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 543.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 | 128 => {
            left = x - 46.0;
            top = (y + z) - 75.0;
            right = left + 91.0;
            bottom = top + 107.0;
            u1 = 419.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 511.0 / sheet_w;
            v1 = 108.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 39.0;
            top = (y + z) - 83.0;
            right = left + 89.0;
            bottom = top + 116.0;
            if substate < 3 {
                u1 = 309.0 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u0 = 399.0 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 399.0 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u0 = 489.0 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if 0xc < substate {
                u1 = 309.0 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u0 = 399.0 / sheet_w;
                v1 = 647.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 41.0;
            top = (y + z) - 9e+01;
            right = left + 82.0;
            bottom = top + 125.0;
            cycle = substate % 0x14;
            if cycle < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 82.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 82.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 165.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 248.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 248.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if 0xf < cycle {
                u1 = 331.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 414.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            u1 = 189.0 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            u0 = 304.0 / sheet_w;
            v1 = 528.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 82.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u1 = 514.0 / sheet_w;
                u0 = 597.0 / sheet_w;
            } else if cycle == 1 {
                u1 = 597.0 / sheet_w;
                u0 = 6.8e+02 / sheet_w;
            } else {
                u1 = 6.8e+02 / sheet_w;
                u0 = 763.0 / sheet_w;
            }
            v0 = 0.0 / sheet_h;
            v1 = 114.0 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 62.0;
            top = (y + z) - 9e+01;
            right = left + 125.0;
            bottom = top + 129.0;
            if substate < 4 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if substate < 8 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if 7 < substate {
                u1 = 895.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1011.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 63.0;
            top = (y + z) - (1.0 - z * 0.005) * 84.0;
            right = (1.0 - z * 0.005) * 126.0 + left;
            bottom = (1.0 - z * 0.005) * 104.0 + top;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 126.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 7 {
                u1 = 126.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 253.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 253.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 3.8e+02 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 3.8e+02 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 507.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 507.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 634.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 59.0;
            top = (y + z) - (1.0 - z * 0.005) * 4e+01;
            right = (1.0 - z * 0.005) * 118.0 + left;
            bottom = (1.0 - z * 0.005) * 84.0 + top;
            if substate < 3 {
                u1 = 758.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate == 3 {
                u1 = 639.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 7 {
                u1 = 758.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 639.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if 10 < substate {
                u1 = 758.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 46.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 76.0;
            bottom = top + 119.0;
            u1 = 891.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u0 = 968.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 20;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 38.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            u1 = 891.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u0 = 968.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 20;
        }
        120 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 21;
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 258.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 21;
                u1 = 258.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 517.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u1 = 304.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 419.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        121 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 259.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 259.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 518.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u0 = 305.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 4.2e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        122 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 21;
                u1 = 784.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 839.0 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 7 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 21;
                u1 = 839.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 894.0 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 9 {
                u1 = 419.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 534.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        123 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 21;
                u1 = 894.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 949.0 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 7 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 21;
                u1 = 949.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 1004.0 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 9 {
                u1 = 534.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 649.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        124 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u1 = -1.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 2.1e+02 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u1 = 2.1e+02 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 421.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u1 = 649.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        125 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u0 = 0.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 211.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u0 = 211.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 422.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        126 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u1 = 424.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 604.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u1 = 604.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 784.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u1 = 764.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        127 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u0 = 425.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 605.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u0 = 605.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 785.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u0 = 765.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        140 => {
            if substate < 0xe {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 65.0;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 3 {
                left = x - 41.0;
                top = (y + z) - 9e+01;
                right = left + 82.0;
                bottom = top + 125.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 82.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 10 {
                u1 = 135.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 271.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 407.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 135.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x61 {
                pick = i32::from(rng.next_u15()) % 2;
                u1 = 407.0;
                u0 = 543.0;
                if pick == 0 {
                    u1 = 271.0;
                    u0 = 407.0;
                }
                u0 = u0 / sheet_w;
                u1 = u1 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                v1 = 803.0 / sheet_h;
            } else if 0x60 < substate {
                u1 = 543.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        150 => {
            if substate < 9 {
                left = x - (1.0 - z * 0.005) * 59.0;
                top = (y + z) - (1.0 - z * 0.005) * 1e+02;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            } else {
                left = (x - (1.0 - z * 0.005) * 59.0) - jitter_x;
                top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 119.0 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 7 {
                u1 = 119.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 239.0 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 9 {
                u1 = 239.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 359.0 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if 8 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u1 = 359.0 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u0 = 479.0 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 479.0 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u0 = 599.0 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else {
                    u1 = 599.0 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u0 = 719.0 / sheet_w;
                    v1 = 156.0 / sheet_h;
                }
            }
            sheet = 22;
        }
        200 => {
            left = x - 31.0;
            top = (y + z) - 85.0;
            right = left + 62.0;
            bottom = top + 123.0;
            if substate < 0x15 {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u1 = 679.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u0 = 742.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 742.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u0 = 805.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 2 {
                    u1 = 805.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u0 = 868.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                }
            } else {
                u1 = 868.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            }
            sheet = 20;
        }
        201 => {
            left = x - 28.0;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 122.0;
            u1 = 959.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 1023.0 / sheet_w;
            v1 = 123.0 / sheet_h;
            sheet = 20;
        }
        202 => {
            left = x - 77.0;
            top = (y + z) - 1e+02;
            right = left + 152.0;
            bottom = top + 135.0;
            if substate < 0x15 {
                u1 = -1.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 152.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 305.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 458.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x25 {
                u1 = 611.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x27 {
                u1 = 764.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 917.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if 0x26 < substate {
                cycle = substate % 5;
                if cycle == 0 {
                    u1 = -1.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 152.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 152.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 305.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 2 {
                    u1 = 305.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 458.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 3 {
                    u1 = 458.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 611.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else {
                    u1 = 611.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 764.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                }
            }
            sheet = 21;
        }
        _ => return None,
    }
    Some(BodyFrame {
        sheet,
        quad: [left, top, right, bottom],
        uv: [u0, v0, u1, v1],
        color: [1.0, 1.0 - fade, 1.0 - fade, 1.0],
    })
}

/// Transcrit de `FUN_005e6050` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    clippy::too_many_arguments,
    unused_assignments
)]
pub fn trail_p0(
    x: f32,
    y: f32,
    z: f32,
    substate: i32,
    state: i32,
    fade: f32,
    rng: &Rng,
    sheet_size: [f32; 2],
) -> Option<BodyFrame> {
    let jitter_x = f32::from(rng.next_u15() % 10);
    let jitter_y = f32::from(rng.next_u15() % 10);
    let [sheet_w, sheet_h] = sheet_size;
    let mut bottom: f32 = 0.0;
    let mut cycle: i32 = 0;
    let mut left: f32 = 0.0;
    let mut pick: i32 = 0;
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 45.0;
            top = (y + z) - 8e+01;
            right = left + 9e+01;
            bottom = top + 112.0;
            cycle = substate % 0x38;
            if cycle < 8 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 91.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 91.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 182.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x18 {
                u0 = 182.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 273.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x20 {
                u0 = 273.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 364.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 364.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 455.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x30 {
                u0 = 455.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 546.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if 0x2f < cycle {
                u0 = 546.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 637.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 639.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 738.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 738.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 837.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 936.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 98.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 197.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 6.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 739.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 739.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 838.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 937.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 99.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 198.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 51.0;
            top = (y + z) - 1e+02;
            right = left + 103.0;
            bottom = top + 136.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 3e+02 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 404.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 508.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 508.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 612.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 716.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 716.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 8.2e+02 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 8.2e+02 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 62.0;
            top = (y + z) - 75.0;
            right = left + 124.0;
            bottom = top + 124.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 125.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 8 {
                u0 = 125.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 2.5e+02 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0xc {
                u0 = 2.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 375.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 375.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 5e+02 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 625.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 625.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 7.5e+02 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 86.0;
            u1 = 172.0;
            if pick == 0 {
                u0 = 0.0;
                u1 = 86.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 32.0;
            top = (y + z) - 85.0;
            right = left + 64.0;
            bottom = top + 114.0;
            u0 = 7.5e+02 / sheet_w;
            v0 = 255.0 / sheet_h;
            u1 = 815.0 / sheet_w;
            v1 = 3.7e+02 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u0 = 815.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 892.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u0 = 892.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 969.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u1 = 814.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 891.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u1 = 891.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 968.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 43.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 171.0;
            u1 = 85.0;
            if pick == 0 {
                u0 = 85.0;
                u1 = -1.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 304.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 419.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 305.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 4.2e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 4.2e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 535.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 535.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 6.5e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 649.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 764.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 6.5e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 765.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 764.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 879.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u0 = 7.5e+02 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 765.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 8.8e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 1.9e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 305.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = -1.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 1e+02 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 0.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 101.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 101.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 202.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 202.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 303.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 65.0;
            top = (y + z) - 104.0;
            right = left + 162.0;
            bottom = top + 138.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 0;
            }
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 163.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 163.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 326.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 326.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 489.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 489.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 652.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 163.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 163.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 326.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 326.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 489.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 489.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 652.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if 0x21 < substate {
                u0 = 652.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u1 = 815.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            }
        }
        40 | 70 | 100 | 129 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 7e+01;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u0 = 136.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u0 = 272.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 408.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 136.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 272.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 408.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 544.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        42 => {
            left = x - 5e+01;
            top = (y + z) - 128.0;
            right = left + 152.0;
            bottom = top + 166.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 7 {
                u0 = 153.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 306.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 459.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 153.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 306.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 459.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 612.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            }
        }
        43 => {
            left = x - 71.0;
            top = (y + z) - 9e+01;
            right = left + 1.8e+02;
            bottom = top + 133.0;
            if substate < 0xf {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 181.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 10 {
                u0 = 181.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 362.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 362.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 543.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 543.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u1 = 724.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 181.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 181.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 362.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x20 {
                u0 = 362.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 543.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x24 {
                u0 = 543.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 724.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if 0x23 < substate {
                u0 = 724.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 905.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 110 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 117.0;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 152.0 + top;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u0 = 136.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u0 = 272.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 408.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 136.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 272.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 408.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 544.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 | 128 => {
            left = x - 45.0;
            top = (y + z) - 75.0;
            right = left + 91.0;
            bottom = top + 107.0;
            u0 = 4.2e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 512.0 / sheet_w;
            v1 = 108.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 5e+01;
            top = (y + z) - 83.0;
            right = left + 89.0;
            bottom = top + 116.0;
            if substate < 3 {
                u0 = 3.1e+02 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u1 = 4e+02 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 4e+02 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u1 = 4.9e+02 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 3.1e+02 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u1 = 4e+02 / sheet_w;
                v1 = 647.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 41.0;
            top = (y + z) - 9e+01;
            right = left + 82.0;
            bottom = top + 125.0;
            cycle = substate % 0x14;
            if cycle < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 83.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 83.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 166.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 249.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 249.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if 0xf < cycle {
                u0 = 332.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 415.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            u0 = 1.9e+02 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            u1 = 305.0 / sheet_w;
            v1 = 528.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 82.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u0 = 515.0 / sheet_w;
                u1 = 598.0 / sheet_w;
            } else if cycle == 1 {
                u0 = 598.0 / sheet_w;
                u1 = 681.0 / sheet_w;
            } else {
                u0 = 681.0 / sheet_w;
                u1 = 764.0 / sheet_w;
            }
            v0 = 0.0 / sheet_h;
            v1 = 114.0 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 63.0;
            top = (y + z) - 9e+01;
            right = left + 125.0;
            bottom = top + 129.0;
            if substate < 4 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if substate < 8 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if 7 < substate {
                u0 = 896.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1012.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 63.0;
            top = (y + z) - (1.0 - z * 0.005) * 84.0;
            right = (1.0 - z * 0.005) * 126.0 + left;
            bottom = (1.0 - z * 0.005) * 104.0 + top;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 127.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 7 {
                u0 = 127.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 254.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 254.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 381.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 381.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 508.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 508.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 635.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 59.0;
            top = (y + z) - (1.0 - z * 0.005) * 4e+01;
            right = (1.0 - z * 0.005) * 118.0 + left;
            bottom = (1.0 - z * 0.005) * 84.0 + top;
            if substate < 3 {
                u0 = 759.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate == 3 {
                u0 = 6.4e+02 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 7 {
                u0 = 759.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 6.4e+02 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if 10 < substate {
                u0 = 759.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 3e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 76.0;
            bottom = top + 119.0;
            u0 = 892.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u1 = 969.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            sheet = 0;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 38.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            u0 = 892.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u1 = 969.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            sheet = 0;
        }
        120 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 258.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u1 = 258.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 517.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u1 = 304.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 419.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        121 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 259.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 259.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 518.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u0 = 305.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 4.2e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        122 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 1;
                u0 = 785.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 8.4e+02 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 7 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 1;
                u0 = 8.4e+02 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 895.0 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 9 {
                u0 = 4.2e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 535.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        123 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 1;
                u0 = 895.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 9.5e+02 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 7 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 1;
                u0 = 9.5e+02 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 1005.0 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 9 {
                u0 = 535.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 6.5e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        124 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u1 = -1.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 2.1e+02 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u1 = 2.1e+02 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 421.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u1 = 649.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        125 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u0 = 0.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 211.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 1;
                u0 = 211.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 422.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        126 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u1 = 424.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 604.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u1 = 604.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 784.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u1 = 764.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        127 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 0;
            if substate < 3 {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u0 = 425.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 605.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 1;
                u0 = 605.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 785.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u0 = 765.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u0 = 1.9e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 305.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        140 => {
            if substate < 0xe {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 7e+01;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 3 {
                left = x - 41.0;
                top = (y + z) - 9e+01;
                right = left + 82.0;
                bottom = top + 125.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 83.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 10 {
                u0 = 136.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 272.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 408.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 544.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 136.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x61 {
                pick = i32::from(rng.next_u15()) % 2;
                u0 = 408.0;
                u1 = 544.0;
                if pick == 0 {
                    u0 = 272.0;
                    u1 = 408.0;
                }
                u1 = u1 / sheet_w;
                u0 = u0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                v1 = 803.0 / sheet_h;
            } else if 0x60 < substate {
                u0 = 544.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        150 => {
            if substate < 9 {
                left = x - (1.0 - z * 0.005) * 6e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1e+02;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            } else {
                left = (x - (1.0 - z * 0.005) * 6e+01) - jitter_x;
                top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1.2e+02 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 7 {
                u0 = 1.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 2.4e+02 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 9 {
                u0 = 2.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.6e+02 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if 8 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u0 = 3.6e+02 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u1 = 4.8e+02 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 4.8e+02 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u1 = 6e+02 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else {
                    u0 = 6e+02 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u1 = 7.2e+02 / sheet_w;
                    v1 = 156.0 / sheet_h;
                }
            }
            sheet = 2;
        }
        200 => {
            left = x - 31.0;
            top = (y + z) - 85.0;
            right = left + 62.0;
            bottom = top + 123.0;
            if substate < 0x15 {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u0 = 6.8e+02 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u1 = 743.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 743.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u1 = 806.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 2 {
                    u0 = 806.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u1 = 869.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                }
            } else {
                u0 = 869.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            }
            sheet = 0;
        }
        201 => {
            left = x - 35.0;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 122.0;
            u0 = 9.6e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 1024.0 / sheet_w;
            v1 = 123.0 / sheet_h;
            sheet = 0;
        }
        202 => {
            left = x - 75.0;
            top = (y + z) - 1e+02;
            right = left + 152.0;
            bottom = top + 135.0;
            if substate < 0x15 {
                u0 = 0.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 153.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 306.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 459.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x25 {
                u0 = 612.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x27 {
                u0 = 765.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 918.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if 0x26 < substate {
                cycle = substate % 5;
                if cycle == 0 {
                    u0 = 0.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 153.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 153.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 306.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 2 {
                    u0 = 306.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 459.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 3 {
                    u0 = 459.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 612.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else {
                    u0 = 612.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u1 = 765.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                }
            }
            sheet = 1;
        }
        _ => return None,
    }
    Some(BodyFrame {
        sheet,
        quad: [left, top, right, bottom],
        uv: [u0, v0, u1, v1],
        color: [0.4, 0.4, 1.0, 1.0 - fade],
    })
}

/// Transcrit de `FUN_005efcd0` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    clippy::too_many_arguments,
    unused_assignments
)]
pub fn trail_p1(
    x: f32,
    y: f32,
    z: f32,
    substate: i32,
    state: i32,
    fade: f32,
    rng: &Rng,
    sheet_size: [f32; 2],
) -> Option<BodyFrame> {
    let jitter_x = f32::from(rng.next_u15() % 10);
    let jitter_y = f32::from(rng.next_u15() % 10);
    let [sheet_w, sheet_h] = sheet_size;
    let mut bottom: f32 = 0.0;
    let mut cycle: i32 = 0;
    let mut left: f32 = 0.0;
    let mut pick: i32 = 0;
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 45.0;
            top = (y + z) - 8e+01;
            right = left + 9e+01;
            bottom = top + 112.0;
            cycle = substate % 0x38;
            if cycle < 8 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 9e+01 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 9e+01 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 181.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x18 {
                u1 = 181.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 272.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x20 {
                u1 = 272.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 363.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 363.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 454.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if cycle < 0x30 {
                u1 = 454.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 545.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            } else if 0x2f < cycle {
                u1 = 545.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 636.0 / sheet_w;
                v1 = 113.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 639.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 738.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 738.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 837.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 936.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 98.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 197.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 49.0;
            top = (y + z) - 8e+01;
            right = left + 98.0;
            bottom = top + 95.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 6.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 739.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 739.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 838.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 937.0 / sheet_w;
                v1 = 96.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 99.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 198.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 211.0 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 52.0;
            top = (y + z) - 1e+02;
            right = left + 103.0;
            bottom = top + 136.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 299.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 403.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 403.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 507.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 507.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 611.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 715.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 715.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 819.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 819.0 / sheet_w;
                v0 = 115.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 62.0;
            top = (y + z) - 75.0;
            right = left + 124.0;
            bottom = top + 124.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 124.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 8 {
                u1 = 124.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 249.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0xc {
                u1 = 249.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 374.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 374.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 499.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 499.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 624.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 624.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 749.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 172.0;
            u0 = 86.0;
            if pick == 0 {
                u1 = 86.0;
                u0 = 0.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 32.0;
            top = (y + z) - 85.0;
            right = left + 64.0;
            bottom = top + 114.0;
            u1 = 749.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u0 = 814.0 / sheet_w;
            v1 = 3.7e+02 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u1 = 814.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 891.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u1 = 891.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 968.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
            } else if substate < 9 {
                u0 = 815.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 892.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            } else if 8 < substate {
                u0 = 892.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 969.0 / sheet_w;
                v1 = 375.0 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 85.0;
            u0 = 171.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 85.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            v1 = 502.0 / sheet_h;
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 0;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 304.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 419.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 305.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 4.2e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 419.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 534.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 534.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 649.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 649.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 764.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 6.5e+02 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 765.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u1 = 764.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 879.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 32.0;
                top = (y + z) - 85.0;
                right = left + 64.0;
                bottom = top + 114.0;
                u1 = 749.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 3.7e+02 / sheet_h;
                sheet = 20;
            } else {
                left = x - 57.0;
                top = (y + z) - 95.0;
                right = left + 114.0;
                bottom = top + 147.0;
                if substate < 0xf {
                    u0 = 765.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u1 = 8.8e+02 / sheet_w;
                    v1 = 528.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 189.0 / sheet_w;
                    v0 = 3.8e+02 / sheet_h;
                    u0 = 304.0 / sheet_w;
                    v1 = 528.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = -1.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 1e+02 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u0 = 0.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u1 = 101.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = 1e+02 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 201.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 1e+02;
            bottom = top + 97.0;
            u1 = 201.0 / sheet_w;
            v0 = 5.3e+02 / sheet_h;
            u0 = 302.0 / sheet_w;
            v1 = 628.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 97.0;
            top = (y + z) - 104.0;
            right = left + 162.0;
            bottom = top + 138.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 20;
            }
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 162.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 162.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 325.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 325.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 488.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 488.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 651.0 / sheet_w;
                v1 = 429.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 162.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 162.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 325.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 325.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 488.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = 488.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 651.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            } else if 0x21 < substate {
                u1 = 651.0 / sheet_w;
                v0 = 8.1e+02 / sheet_h;
                u0 = 814.0 / sheet_w;
                v1 = 949.0 / sheet_h;
            }
        }
        40 | 70 | 100 | 129 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 65.0;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u1 = 135.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u1 = 271.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 407.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 135.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 271.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 407.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 543.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        42 => {
            left = x - 102.0;
            top = (y + z) - 128.0;
            right = left + 152.0;
            bottom = top + 166.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 7 {
                u1 = 152.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 305.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 458.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 737.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 152.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 305.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 458.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 611.0 / sheet_w;
                v0 = 135.0 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 302.0 / sheet_h;
            }
        }
        43 => {
            left = x - 109.0;
            top = (y + z) - 9e+01;
            right = left + 1.8e+02;
            bottom = top + 133.0;
            if substate < 0xf {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 1.8e+02 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 10 {
                u1 = 1.8e+02 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 361.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 361.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 542.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 542.0 / sheet_w;
                v0 = 4.3e+02 / sheet_h;
                u0 = 723.0 / sheet_w;
                v1 = 564.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1.8e+02 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 1.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 361.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x20 {
                u1 = 361.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 542.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if substate < 0x24 {
                u1 = 542.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 723.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            } else if 0x23 < substate {
                u1 = 723.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 904.0 / sheet_w;
                v1 = 134.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 110 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - (1.0 - z * 0.005) * 65.0;
            top = (y + z) - (1.0 - z * 0.005) * 117.0;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 152.0 + top;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 7 {
                u1 = 135.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 9 {
                u1 = 271.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 407.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 135.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 271.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 407.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 543.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 | 128 => {
            left = x - 46.0;
            top = (y + z) - 75.0;
            right = left + 91.0;
            bottom = top + 107.0;
            u1 = 419.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 511.0 / sheet_w;
            v1 = 108.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 39.0;
            top = (y + z) - 83.0;
            right = left + 89.0;
            bottom = top + 116.0;
            if substate < 3 {
                u1 = 309.0 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u0 = 399.0 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 399.0 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u0 = 489.0 / sheet_w;
                v1 = 647.0 / sheet_h;
            } else if 0xc < substate {
                u1 = 309.0 / sheet_w;
                v0 = 5.3e+02 / sheet_h;
                u0 = 399.0 / sheet_w;
                v1 = 647.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 41.0;
            top = (y + z) - 9e+01;
            right = left + 82.0;
            bottom = top + 125.0;
            cycle = substate % 0x14;
            if cycle < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 82.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 82.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 165.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 248.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 248.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if 0xf < cycle {
                u1 = 331.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 414.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            u1 = 189.0 / sheet_w;
            v0 = 3.8e+02 / sheet_h;
            u0 = 304.0 / sheet_w;
            v1 = 528.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 42.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 82.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u1 = 514.0 / sheet_w;
                u0 = 597.0 / sheet_w;
            } else if cycle == 1 {
                u1 = 597.0 / sheet_w;
                u0 = 6.8e+02 / sheet_w;
            } else {
                u1 = 6.8e+02 / sheet_w;
                u0 = 763.0 / sheet_w;
            }
            v0 = 0.0 / sheet_h;
            v1 = 114.0 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 62.0;
            top = (y + z) - 9e+01;
            right = left + 125.0;
            bottom = top + 129.0;
            if substate < 4 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if substate < 8 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            } else if 7 < substate {
                u1 = 895.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1011.0 / sheet_w;
                v1 = 1.3e+02 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 63.0;
            top = (y + z) - (1.0 - z * 0.005) * 84.0;
            right = (1.0 - z * 0.005) * 126.0 + left;
            bottom = (1.0 - z * 0.005) * 104.0 + top;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 126.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 7 {
                u1 = 126.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 253.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 253.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 3.8e+02 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 3.8e+02 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 507.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 507.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 634.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 59.0;
            top = (y + z) - (1.0 - z * 0.005) * 4e+01;
            right = (1.0 - z * 0.005) * 118.0 + left;
            bottom = (1.0 - z * 0.005) * 84.0 + top;
            if substate < 3 {
                u1 = 758.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate == 3 {
                u1 = 639.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 7 {
                u1 = 758.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 639.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            } else if 10 < substate {
                u1 = 758.0 / sheet_w;
                v0 = 5.9e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 675.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 46.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 76.0;
            bottom = top + 119.0;
            u1 = 891.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u0 = 968.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            sheet = 20;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 38.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 76.0 + left;
            bottom = (1.0 - z * 0.005) * 119.0 + top;
            u1 = 891.0 / sheet_w;
            v0 = 255.0 / sheet_h;
            u0 = 968.0 / sheet_w;
            v1 = 375.0 / sheet_h;
            sheet = 20;
        }
        120 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 21;
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 258.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 38.0;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 21;
                u1 = 258.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 517.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u1 = 304.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 419.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        121 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 259.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 7 {
                left = x - 2.2e+02;
                top = (y + z) - 67.0;
                right = left + 258.0;
                bottom = top + 87.0;
                sheet = 1;
                u0 = 259.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 518.0 / sheet_w;
                v1 = 788.0 / sheet_h;
            } else if substate < 9 {
                u0 = 305.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 4.2e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        122 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 21;
                u1 = 784.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 839.0 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 7 {
                left = x - 27.0;
                top = (y + z) - 88.0;
                right = left + 54.0;
                bottom = top + 299.0;
                sheet = 21;
                u1 = 839.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 894.0 / sheet_w;
                v1 = 1e+03 / sheet_h;
            } else if substate < 9 {
                u1 = 419.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 534.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        123 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 21;
                u1 = 894.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 949.0 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 7 {
                left = x - 29.0;
                top = (y + z) - 2.1e+02;
                right = left + 58.0;
                bottom = top + 244.0;
                sheet = 21;
                u1 = 949.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 1004.0 / sheet_w;
                v1 = 945.0 / sheet_h;
            } else if substate < 9 {
                u1 = 534.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 649.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        124 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u1 = -1.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 2.1e+02 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 5e+01;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u1 = 2.1e+02 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 421.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u1 = 649.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        125 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u0 = 0.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 211.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 7 {
                left = x - 1.6e+02;
                top = (y + z) - 8e+01;
                right = left + 2.1e+02;
                bottom = top + 227.0;
                sheet = 21;
                u0 = 211.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 422.0 / sheet_w;
                v1 = 1018.0 / sheet_h;
            } else if substate < 9 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        126 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u1 = 424.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 604.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 55.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u1 = 604.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u0 = 784.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u1 = 764.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        127 => {
            left = x - 57.0;
            top = (y + z) - 95.0;
            right = left + 114.0;
            bottom = top + 147.0;
            sheet = 20;
            if substate < 3 {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if substate < 5 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u0 = 425.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 605.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 7 {
                left = x - 124.0;
                top = (y + z) - 1.5e+02;
                right = left + 179.0;
                bottom = top + 197.0;
                sheet = 21;
                u0 = 605.0 / sheet_w;
                v0 = 7.9e+02 / sheet_h;
                u1 = 785.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 9 {
                u0 = 765.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 528.0 / sheet_h;
            } else if 8 < substate {
                u1 = 189.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 304.0 / sheet_w;
                v1 = 528.0 / sheet_h;
            }
        }
        140 => {
            if substate < 0xe {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 65.0;
            top = (y + z) - 117.0;
            right = left + 135.0;
            bottom = top + 152.0;
            if substate < 3 {
                left = x - 41.0;
                top = (y + z) - 9e+01;
                right = left + 82.0;
                bottom = top + 125.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 82.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 10 {
                u1 = 135.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 271.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 407.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 543.0 / sheet_w;
                v1 = 283.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 135.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x61 {
                pick = i32::from(rng.next_u15()) % 2;
                u1 = 407.0;
                u0 = 543.0;
                if pick == 0 {
                    u1 = 271.0;
                    u0 = 407.0;
                }
                u0 = u0 / sheet_w;
                u1 = u1 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                v1 = 803.0 / sheet_h;
            } else if 0x60 < substate {
                u1 = 543.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        150 => {
            if substate < 9 {
                left = x - (1.0 - z * 0.005) * 59.0;
                top = (y + z) - (1.0 - z * 0.005) * 1e+02;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            } else {
                left = (x - (1.0 - z * 0.005) * 59.0) - jitter_x;
                top = ((y + z) - (1.0 - z * 0.005) * 1e+02) - jitter_y;
                right = (1.0 - z * 0.005) * 119.0 + left;
                bottom = (1.0 - z * 0.005) * 155.0 + top;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 119.0 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 7 {
                u1 = 119.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 239.0 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if substate < 9 {
                u1 = 239.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 359.0 / sheet_w;
                v1 = 156.0 / sheet_h;
            } else if 8 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u1 = 359.0 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u0 = 479.0 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 479.0 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u0 = 599.0 / sheet_w;
                    v1 = 156.0 / sheet_h;
                } else {
                    u1 = 599.0 / sheet_w;
                    v0 = 0.0 / sheet_h;
                    u0 = 719.0 / sheet_w;
                    v1 = 156.0 / sheet_h;
                }
            }
            sheet = 22;
        }
        200 => {
            left = x - 31.0;
            top = (y + z) - 85.0;
            right = left + 62.0;
            bottom = top + 123.0;
            if substate < 0x15 {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u1 = 679.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u0 = 742.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 742.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u0 = 805.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                } else if cycle == 2 {
                    u1 = 805.0 / sheet_w;
                    v0 = 6.5e+02 / sheet_h;
                    u0 = 868.0 / sheet_w;
                    v1 = 774.0 / sheet_h;
                }
            } else {
                u1 = 868.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            }
            sheet = 20;
        }
        201 => {
            left = x - 28.0;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 122.0;
            u1 = 959.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 1023.0 / sheet_w;
            v1 = 123.0 / sheet_h;
            sheet = 20;
        }
        202 => {
            left = x - 77.0;
            top = (y + z) - 1e+02;
            right = left + 152.0;
            bottom = top + 135.0;
            if substate < 0x15 {
                u1 = -1.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 152.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 305.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 458.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x25 {
                u1 = 611.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if substate < 0x27 {
                u1 = 764.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 917.0 / sheet_w;
                v1 = 446.0 / sheet_h;
            } else if 0x26 < substate {
                cycle = substate % 5;
                if cycle == 0 {
                    u1 = -1.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 152.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 152.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 305.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 2 {
                    u1 = 305.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 458.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else if cycle == 3 {
                    u1 = 458.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 611.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                } else {
                    u1 = 611.0 / sheet_w;
                    v0 = 446.0 / sheet_h;
                    u0 = 764.0 / sheet_w;
                    v1 = 582.0 / sheet_h;
                }
            }
            sheet = 21;
        }
        _ => return None,
    }
    Some(BodyFrame {
        sheet,
        quad: [left, top, right, bottom],
        uv: [u0, v0, u1, v1],
        color: [0.4, 0.4, 1.0, 1.0 - fade],
    })
}
