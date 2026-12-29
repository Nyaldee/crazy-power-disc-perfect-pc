//! Le corps de la sorte 5 : `FUN_00643410` (joueur 0), `FUN_0064a2c0`
//! (joueur 1), et sa traînée, `FUN_00646e30` et `FUN_0064dce0`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 5.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_00409e70`, `FUN_00409ee0`) :
/// ses feuilles `H`, et les troisième et quatrième de jet, que le jeu lui
/// prête.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "H_00.ghp",
        1 => "H_01.ghp",
        2 => "J_02.ghp",
        3 => "J_03.ghp",
        10 => "H_10.ghp",
        0x0f => "CUT_IN_H.ghp",
        0x14 => "H_00_2.ghp",
        0x15 => "H_01_2.ghp",
        0x16 => "J_02_2.ghp",
        0x17 => "J_03_2.ghp",
        0x1e => "H_10_2.ghp",
        0x23 => "CUT_IN_H_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_00643410` par `Tools/gen_body_sprites.py`.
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
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 38.0;
            top = (y + z) - 96.0;
            right = left + 75.0;
            bottom = top + 108.0;
            cycle = substate % 0x21;
            if cycle < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 76.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xb {
                u0 = 76.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 152.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xf {
                u0 = 152.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 228.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 228.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 304.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x17 {
                u0 = 304.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.8e+02 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x1b {
                u0 = 3.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 456.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if 0x1a < cycle {
                u0 = 456.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 532.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 44.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 549.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 637.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 637.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 725.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 725.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 813.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 813.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 901.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 901.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 989.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 87.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 43.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 5.5e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 638.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 638.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 726.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 726.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 814.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 814.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 902.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 902.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.9e+02 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 88.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 25.0;
            top = (y + z) - 1e+02;
            right = left + 5e+01;
            bottom = top + 126.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 9e+01 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 141.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 141.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 192.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 243.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 243.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 294.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 294.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 345.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 345.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 24.0;
            top = (y + z) - 9e+01;
            right = left + 48.0;
            bottom = top + 113.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 449.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 449.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 498.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 547.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 547.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 596.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 596.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 645.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 645.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 694.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 26.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u0 = 915.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u1 = 979.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 5e+01;
            top = (y + z) - 9e+01;
            right = left + 89.0;
            bottom = top + 102.0;
            u0 = 7e+02 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u1 = 7.9e+02 / sheet_w;
            v1 = 213.0 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u0 = 7.9e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 852.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u0 = 852.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 914.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u1 = 789.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 851.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u1 = 851.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 913.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u1 = 914.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u0 = 978.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u1 = -1.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 132.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 0.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 133.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 532.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 665.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 266.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 399.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u1 = 398.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 531.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 399.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 532.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u1 = 132.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 265.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 133.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 266.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = -1.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 91.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 0.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 92.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 184.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 276.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 92.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 184.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 8e+01;
            top = (y + z) - 1.1e+02;
            right = left + 179.0;
            bottom = top + 156.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 0;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 1.8e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 1.8e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 3.6e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 3.6e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 5.4e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 5.4e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 7.2e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.8e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 1.8e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 3.6e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 3.6e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 5.4e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 5.4e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 7.2e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if 0x21 < substate {
                u0 = 7.2e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 9e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            }
        }
        40 | 70 | 110 | 140 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 74.0;
            top = (y + z) - 115.0;
            right = left + 1.5e+02;
            bottom = top + 132.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 151.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 7 {
                u0 = 151.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 302.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 9 {
                u0 = 302.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 453.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 453.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 604.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 151.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 151.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 302.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 302.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 453.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 453.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 604.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 604.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 755.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            }
        }
        42 | 100 => {
            left = x - 66.0;
            top = (y + z) - 95.0;
            right = left + 1.6e+02;
            bottom = top + 1.3e+02;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 0;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 161.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 7 {
                u0 = 161.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 322.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 322.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 483.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 644.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 161.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 161.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 322.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 322.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 483.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 644.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 644.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 805.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            }
        }
        43 | 101 => {
            top = (y + z) - 116.0;
            right = (x - 96.0) + 211.0;
            bottom = top + 149.0;
            if substate < 0xf {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 212.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 10 {
                u0 = 212.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 424.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 424.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 636.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 848.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 212.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x13 {
                u0 = 212.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 424.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x20 {
                u0 = 424.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x24 {
                u0 = 636.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 848.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if 0x23 < substate {
                top = (y + z) - 116.0;
                right = (x - 96.0) + 171.0;
                bottom = top + 149.0;
                u0 = 848.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1.02e+03 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            }
            left = x - 96.0;
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 1;
            }
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 137.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 138.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 7 {
                u0 = 138.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 276.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 9 {
                u0 = 276.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 414.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 138.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 138.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 276.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 276.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 414.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 552.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 6.9e+02 / sheet_w;
                v1 = 272.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 4e+01;
            top = (y + z) - 8e+01;
            right = left + 81.0;
            bottom = top + 97.0;
            u0 = 4.2e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 502.0 / sheet_w;
            v1 = 98.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 4e+01;
            top = (y + z) - 9e+01;
            right = left + 81.0;
            bottom = top + 101.0;
            if substate < 3 {
                u0 = 8.4e+02 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 922.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 922.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 1004.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 8.4e+02 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 922.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 46.0;
            top = (y + z) - 92.0;
            right = left + 83.0;
            bottom = top + 1e+02;
            cycle = substate % 0x14;
            if cycle < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 84.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 84.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 168.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 168.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 252.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 252.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if 0xf < cycle {
                u0 = 336.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 4.2e+02 / sheet_w;
                v1 = 101.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 0.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 92.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 32.0;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 64.0 + left;
            bottom = (1.0 - z * 0.005) * 93.0 + top;
            u0 = 5.1e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 575.0 / sheet_w;
            v1 = 94.0 / sheet_h;
            sheet = 10;
        }
        59 => {
            if substate < 8 {
                left = x - 37.0;
                top = (y + z) - 7e+01;
                right = left + 74.0;
                bottom = top + 85.0;
                u0 = 6e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 675.0 / sheet_w;
                v1 = 86.0 / sheet_h;
            } else if 7 < substate {
                left = x - 4e+01;
                top = (y + z) - 8e+01;
                right = left + 81.0;
                bottom = top + 97.0;
                u0 = 4.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 502.0 / sheet_w;
                v1 = 98.0 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 121.0 + left;
            bottom = (1.0 - z * 0.005) * 111.0 + top;
            if substate < 4 {
                u0 = 2.8e+02 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 402.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 7 {
                u0 = 402.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 524.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 524.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 646.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 646.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 768.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 768.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 8.9e+02 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 0;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 68.0;
            top = (y + z) - (1.0 - z * 0.005) * 5e+01;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 75.0 + top;
            if substate < 3 {
                u0 = 136.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate == 3 {
                u0 = 0.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 7 {
                u0 = 136.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if 10 < substate {
                u0 = 136.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            }
            sheet = 0;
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
        200 => {
            left = x - 5e+01;
            top = (y + z) - 118.0;
            right = left + 108.0;
            bottom = top + 135.0;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 7 {
                u0 = 109.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if 6 < substate {
                u0 = 218.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 327.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            }
            sheet = 1;
        }
        201 => {
            left = x - 3e+01;
            top = (y + z) - 6e+01;
            right = left + 57.0;
            bottom = top + 81.0;
            u0 = 9.4e+02 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 998.0 / sheet_w;
            v1 = 452.0 / sheet_h;
            sheet = 0;
        }
        202 => {
            left = x - 27.0;
            top = (y + z) - 1e+02;
            right = left + 53.0;
            bottom = top + 117.0;
            if substate < 4 {
                u0 = 8.1e+02 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 864.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if substate < 7 {
                u0 = 864.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 918.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 6 < substate {
                u0 = 918.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 972.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 0;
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

/// Transcrit de `FUN_0064a2c0` par `Tools/gen_body_sprites.py`.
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
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 37.0;
            top = (y + z) - 96.0;
            right = left + 75.0;
            bottom = top + 108.0;
            cycle = substate % 0x21;
            if cycle < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 75.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xb {
                u1 = 75.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 151.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xf {
                u1 = 151.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 227.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 227.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 303.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x17 {
                u1 = 303.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 379.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x1b {
                u1 = 379.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 455.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if 0x1a < cycle {
                u1 = 455.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 531.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 44.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 549.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 637.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 637.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 725.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 725.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 813.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 813.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 901.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 901.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 989.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 87.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 43.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 5.5e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 638.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 638.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 726.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 726.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 814.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 814.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 902.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 902.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.9e+02 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 88.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 25.0;
            top = (y + z) - 1e+02;
            right = left + 5e+01;
            bottom = top + 126.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 89.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 1.4e+02 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 1.4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 191.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 242.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 242.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 293.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 293.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 344.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 344.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 24.0;
            top = (y + z) - 9e+01;
            right = left + 48.0;
            bottom = top + 113.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 399.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 448.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 448.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 497.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 546.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 546.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 595.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 595.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 644.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 644.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 693.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u1 = 915.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u0 = 979.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 39.0;
            top = (y + z) - 9e+01;
            right = left + 89.0;
            bottom = top + 102.0;
            u1 = 699.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u0 = 789.0 / sheet_w;
            v1 = 213.0 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 3e+01;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u1 = 789.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 851.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u1 = 851.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 913.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 3e+01;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u0 = 7.9e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 852.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u0 = 852.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 914.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 26.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u0 = 915.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u1 = 979.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u1 = -1.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 132.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 0.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 131.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u1 = 531.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 664.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u1 = 265.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 398.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u1 = 398.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 531.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 399.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 532.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = 132.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 265.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 9 {
                    u0 = 133.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 266.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 8 < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = -1.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 91.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 0.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 92.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = 183.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 275.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = 91.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 183.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 99.0;
            top = (y + z) - 1.1e+02;
            right = left + 179.0;
            bottom = top + 156.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 20;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 179.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 179.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 359.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 359.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 539.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 539.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 719.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 179.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 179.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 359.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 359.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 539.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = 539.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 719.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if 0x21 < substate {
                u1 = 719.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 899.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            }
        }
        40 | 70 | 110 | 140 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 76.0;
            top = (y + z) - 115.0;
            right = left + 1.5e+02;
            bottom = top + 132.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 1.5e+02 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 7 {
                u1 = 1.5e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 301.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 9 {
                u1 = 301.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 452.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 452.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 603.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 1.5e+02 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 1.5e+02 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 301.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 301.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 452.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 452.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 603.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 603.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 754.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            }
        }
        42 | 100 => {
            left = x - 94.0;
            top = (y + z) - 95.0;
            right = left + 1.6e+02;
            bottom = top + 1.3e+02;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 20;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 1.6e+02 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 7 {
                u1 = 1.6e+02 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 321.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 321.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 482.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 643.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 1.6e+02 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 1.6e+02 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 321.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 321.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 482.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 643.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 643.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 804.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            }
        }
        43 | 101 => {
            left = x - 115.0;
            top = (y + z) - 116.0;
            right = left + 211.0;
            bottom = top + 149.0;
            if substate < 0xf {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 211.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 10 {
                u1 = 211.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 423.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 423.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 635.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 847.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 211.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x13 {
                u1 = 211.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 423.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x20 {
                u1 = 423.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x24 {
                u1 = 635.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 847.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if 0x23 < substate {
                left = x - 96.0;
                top = (y + z) - 116.0;
                right = left + 171.0;
                bottom = top + 149.0;
                u1 = 847.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1019.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 21;
            }
            left = x - (1.0 - z * 0.005) * 67.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 137.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 137.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 7 {
                u1 = 137.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 275.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 9 {
                u1 = 275.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 413.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 137.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 137.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 275.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 275.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 413.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 551.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 689.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 41.0;
            top = (y + z) - 8e+01;
            right = left + 81.0;
            bottom = top + 97.0;
            u1 = 419.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 501.0 / sheet_w;
            v1 = 98.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 41.0;
            top = (y + z) - 9e+01;
            right = left + 81.0;
            bottom = top + 101.0;
            if substate < 3 {
                u1 = 839.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 921.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 921.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 1003.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if 0xc < substate {
                u1 = 839.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 921.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 37.0;
            top = (y + z) - 92.0;
            right = left + 83.0;
            bottom = top + 1e+02;
            cycle = substate % 0x14;
            if cycle < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 83.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 83.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 167.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 167.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 251.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 251.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if 0xf < cycle {
                u1 = 335.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 419.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = -1.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 91.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 32.0;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 64.0 + left;
            bottom = (1.0 - z * 0.005) * 93.0 + top;
            u1 = 509.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 574.0 / sheet_w;
            v1 = 94.0 / sheet_h;
            sheet = 30;
        }
        59 => {
            if substate < 8 {
                left = x - 37.0;
                top = (y + z) - 7e+01;
                right = left + 74.0;
                bottom = top + 85.0;
                u1 = 599.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 674.0 / sheet_w;
                v1 = 86.0 / sheet_h;
            } else if 7 < substate {
                left = x - 41.0;
                top = (y + z) - 8e+01;
                right = left + 81.0;
                bottom = top + 97.0;
                u1 = 419.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 501.0 / sheet_w;
                v1 = 98.0 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 61.0;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 121.0 + left;
            bottom = (1.0 - z * 0.005) * 111.0 + top;
            if substate < 4 {
                u1 = 279.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 401.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 7 {
                u1 = 401.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 523.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 523.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 645.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 645.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 767.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 767.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 889.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 20;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 67.0;
            top = (y + z) - (1.0 - z * 0.005) * 5e+01;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 75.0 + top;
            if substate < 3 {
                u1 = 135.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate == 3 {
                u1 = -1.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 7 {
                u1 = 135.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if 10 < substate {
                u1 = 135.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            }
            sheet = 20;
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
        200 => {
            left = x - 58.0;
            top = (y + z) - 118.0;
            right = left + 108.0;
            bottom = top + 135.0;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 7 {
                u1 = 108.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if 6 < substate {
                u1 = 217.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 326.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            }
            sheet = 21;
        }
        201 => {
            left = x - 27.0;
            top = (y + z) - 6e+01;
            right = left + 57.0;
            bottom = top + 81.0;
            u1 = 939.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 997.0 / sheet_w;
            v1 = 452.0 / sheet_h;
            sheet = 20;
        }
        202 => {
            left = x - 26.0;
            top = (y + z) - 1e+02;
            right = left + 53.0;
            bottom = top + 117.0;
            if substate < 4 {
                u1 = 809.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 863.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if substate < 7 {
                u1 = 863.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 917.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 6 < substate {
                u1 = 917.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 971.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 20;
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

/// Transcrit de `FUN_00646e30` par `Tools/gen_body_sprites.py`.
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
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 38.0;
            top = (y + z) - 96.0;
            right = left + 75.0;
            bottom = top + 108.0;
            cycle = substate % 0x21;
            if cycle < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 76.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xb {
                u0 = 76.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 152.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xf {
                u0 = 152.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 228.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 228.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 304.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x17 {
                u0 = 304.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.8e+02 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x1b {
                u0 = 3.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 456.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if 0x1a < cycle {
                u0 = 456.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 532.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 44.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 549.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 637.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 637.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 725.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 725.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 813.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 813.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 901.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 901.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 989.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 87.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 43.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 5.5e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 638.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 638.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 726.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 726.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 814.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 814.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 902.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 902.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.9e+02 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 88.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 25.0;
            top = (y + z) - 1e+02;
            right = left + 5e+01;
            bottom = top + 126.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 9e+01 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 141.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 141.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 192.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 243.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 243.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 294.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 294.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 345.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 345.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 24.0;
            top = (y + z) - 9e+01;
            right = left + 48.0;
            bottom = top + 113.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 449.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 449.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 498.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 547.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 547.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 596.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 596.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 645.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 645.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 694.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 26.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u0 = 915.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u1 = 979.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 5e+01;
            top = (y + z) - 9e+01;
            right = left + 89.0;
            bottom = top + 102.0;
            u0 = 7e+02 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u1 = 7.9e+02 / sheet_w;
            v1 = 213.0 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u0 = 7.9e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 852.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u0 = 852.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 914.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u1 = 789.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 851.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u1 = 851.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 913.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u1 = 914.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u0 = 978.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = -1.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 132.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 0.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 133.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 532.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 665.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 266.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 399.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = 398.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 531.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 399.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 532.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = 132.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 265.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u0 = 7e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 7.9e+02 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 133.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 266.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = -1.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 91.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 0.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 92.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 184.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 276.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 92.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 184.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 8e+01;
            top = (y + z) - 1.1e+02;
            right = left + 179.0;
            bottom = top + 156.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 0;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 1.8e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 1.8e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 3.6e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 3.6e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 5.4e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 5.4e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 7.2e+02 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.8e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 1.8e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 3.6e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 3.6e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 5.4e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 5.4e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 7.2e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if 0x21 < substate {
                u0 = 7.2e+02 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 9e+02 / sheet_w;
                v1 = 862.0 / sheet_h;
            }
        }
        40 | 70 | 110 | 140 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 74.0;
            top = (y + z) - 115.0;
            right = left + 1.5e+02;
            bottom = top + 132.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 151.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 7 {
                u0 = 151.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 302.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 9 {
                u0 = 302.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 453.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 453.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 604.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 151.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 151.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 302.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 302.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 453.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 453.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 604.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 604.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u1 = 755.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            }
        }
        42 | 100 => {
            left = x - 66.0;
            top = (y + z) - 95.0;
            right = left + 1.6e+02;
            bottom = top + 1.3e+02;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 0;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 161.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 7 {
                u0 = 161.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 322.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 322.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 483.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 644.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 161.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 161.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 322.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 322.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 483.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 644.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 644.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 805.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            }
        }
        43 | 101 => {
            top = (y + z) - 116.0;
            right = (x - 96.0) + 211.0;
            bottom = top + 149.0;
            if substate < 0xf {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 212.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 10 {
                u0 = 212.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 424.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 424.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 636.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u1 = 848.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 212.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x13 {
                u0 = 212.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 424.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x20 {
                u0 = 424.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x24 {
                u0 = 636.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 848.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if 0x23 < substate {
                top = (y + z) - 116.0;
                right = (x - 96.0) + 171.0;
                bottom = top + 149.0;
                u0 = 848.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1.02e+03 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            }
            left = x - 96.0;
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 1;
            }
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 137.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 138.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 7 {
                u0 = 138.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 276.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 9 {
                u0 = 276.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 414.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 138.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 138.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 276.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 276.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 414.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 552.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u1 = 6.9e+02 / sheet_w;
                v1 = 272.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 4e+01;
            top = (y + z) - 8e+01;
            right = left + 81.0;
            bottom = top + 97.0;
            u0 = 4.2e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 502.0 / sheet_w;
            v1 = 98.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 4e+01;
            top = (y + z) - 9e+01;
            right = left + 81.0;
            bottom = top + 101.0;
            if substate < 3 {
                u0 = 8.4e+02 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 922.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 922.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 1004.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 8.4e+02 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 922.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 46.0;
            top = (y + z) - 92.0;
            right = left + 83.0;
            bottom = top + 1e+02;
            cycle = substate % 0x14;
            if cycle < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 84.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 84.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 168.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 168.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 252.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 252.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if 0xf < cycle {
                u0 = 336.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 4.2e+02 / sheet_w;
                v1 = 101.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 0.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 92.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 32.0;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 64.0 + left;
            bottom = (1.0 - z * 0.005) * 93.0 + top;
            u0 = 5.1e+02 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 575.0 / sheet_w;
            v1 = 94.0 / sheet_h;
            sheet = 10;
        }
        59 => {
            if substate < 8 {
                left = x - 37.0;
                top = (y + z) - 7e+01;
                right = left + 74.0;
                bottom = top + 85.0;
                u0 = 6e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 675.0 / sheet_w;
                v1 = 86.0 / sheet_h;
            } else if 7 < substate {
                left = x - 4e+01;
                top = (y + z) - 8e+01;
                right = left + 81.0;
                bottom = top + 97.0;
                u0 = 4.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 502.0 / sheet_w;
                v1 = 98.0 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 121.0 + left;
            bottom = (1.0 - z * 0.005) * 111.0 + top;
            if substate < 4 {
                u0 = 2.8e+02 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 402.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 7 {
                u0 = 402.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 524.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 524.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 646.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 646.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 768.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 768.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u1 = 8.9e+02 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 0;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 68.0;
            top = (y + z) - (1.0 - z * 0.005) * 5e+01;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 75.0 + top;
            if substate < 3 {
                u0 = 136.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate == 3 {
                u0 = 0.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 7 {
                u0 = 136.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 136.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if 10 < substate {
                u0 = 136.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            }
            sheet = 0;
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
        200 => {
            left = x - 5e+01;
            top = (y + z) - 118.0;
            right = left + 108.0;
            bottom = top + 135.0;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 7 {
                u0 = 109.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if 6 < substate {
                u0 = 218.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u1 = 327.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            }
            sheet = 1;
        }
        201 => {
            left = x - 3e+01;
            top = (y + z) - 6e+01;
            right = left + 57.0;
            bottom = top + 81.0;
            u0 = 9.4e+02 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 998.0 / sheet_w;
            v1 = 452.0 / sheet_h;
            sheet = 0;
        }
        202 => {
            left = x - 27.0;
            top = (y + z) - 1e+02;
            right = left + 53.0;
            bottom = top + 117.0;
            if substate < 4 {
                u0 = 8.1e+02 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 864.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if substate < 7 {
                u0 = 864.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 918.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 6 < substate {
                u0 = 918.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u1 = 972.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 0;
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

/// Transcrit de `FUN_0064dce0` par `Tools/gen_body_sprites.py`.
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
    let mut right: f32 = 0.0;
    let mut sheet: u8 = 0;
    let mut top: f32 = 0.0;
    let mut u0: f32 = 0.0;
    let mut u1: f32 = 0.0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    match state {
        0 => {
            left = x - 37.0;
            top = (y + z) - 96.0;
            right = left + 75.0;
            bottom = top + 108.0;
            cycle = substate % 0x21;
            if cycle < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 75.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xb {
                u1 = 75.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 151.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0xf {
                u1 = 151.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 227.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 227.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 303.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x17 {
                u1 = 303.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 379.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if cycle < 0x1b {
                u1 = 379.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 455.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            } else if 0x1a < cycle {
                u1 = 455.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 531.0 / sheet_w;
                v1 = 109.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 44.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 549.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 637.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 637.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 725.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 725.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 813.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 813.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 901.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 901.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 989.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 87.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 43.0;
            top = (y + z) - 94.0;
            right = left + 87.0;
            bottom = top + 106.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u0 = 5.5e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 638.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 8 {
                u0 = 638.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 726.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 726.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 814.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 814.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 902.0 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 902.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.9e+02 / sheet_w;
                v1 = 107.0 / sheet_h;
            } else if 0x13 < cycle {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 88.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 25.0;
            top = (y + z) - 1e+02;
            right = left + 5e+01;
            bottom = top + 126.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 89.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 1.4e+02 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 1.4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 191.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 242.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 242.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 293.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 293.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 344.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 344.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 237.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 24.0;
            top = (y + z) - 9e+01;
            right = left + 48.0;
            bottom = top + 113.0;
            cycle = substate % 0x18;
            if cycle < 4 {
                u1 = 399.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 448.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 448.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 497.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 546.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 546.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 595.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 595.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 644.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            } else if 0x13 < cycle {
                u1 = 644.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 693.0 / sheet_w;
                v1 = 224.0 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u1 = 915.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u0 = 979.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 39.0;
            top = (y + z) - 9e+01;
            right = left + 89.0;
            bottom = top + 102.0;
            u1 = 699.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u0 = 789.0 / sheet_w;
            v1 = 213.0 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 3e+01;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u1 = 789.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 851.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u1 = 851.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 913.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 3e+01;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 61.0 + left;
            bottom = (1.0 - z * 0.005) * 106.0 + top;
            if substate < 2 {
                left = x - 45.0;
                top = (y + z) - 85.0;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u0 = 7.9e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 852.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            } else if 8 < substate {
                u0 = 852.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 914.0 / sheet_w;
                v1 = 217.0 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 26.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 101.0 + top;
            u0 = 915.0 / sheet_w;
            v0 = 1.1e+02 / sheet_h;
            u1 = 979.0 / sheet_w;
            v1 = 212.0 / sheet_h;
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = -1.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 132.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 0.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 131.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = 531.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 664.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = 265.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 398.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = 398.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 531.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 399.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 532.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 62.0;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u1 = 132.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 265.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u1 = 664.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u0 = 797.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 39.0;
                top = (y + z) - 9e+01;
                right = left + 89.0;
                bottom = top + 102.0;
                u1 = 699.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 789.0 / sheet_w;
                v1 = 213.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 7e+01;
                top = (y + z) - 66.0;
                right = left + 132.0;
                bottom = top + 128.0;
                if substate < 0xf {
                    u0 = 133.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 266.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                } else if 0xe < substate {
                    u0 = 665.0 / sheet_w;
                    v0 = 2.4e+02 / sheet_h;
                    u1 = 798.0 / sheet_w;
                    v1 = 369.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = -1.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 91.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 5e+01) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u0 = 0.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u1 = 92.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = 183.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 275.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = 91.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 183.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 99.0;
            top = (y + z) - 1.1e+02;
            right = left + 179.0;
            bottom = top + 156.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 20;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 179.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 179.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 359.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 359.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 539.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 539.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 719.0 / sheet_w;
                v1 = 407.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 179.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 179.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 359.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 359.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 539.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = 539.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 719.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            } else if 0x21 < substate {
                u1 = 719.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 899.0 / sheet_w;
                v1 = 862.0 / sheet_h;
            }
        }
        40 | 70 | 110 | 140 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 76.0;
            top = (y + z) - 115.0;
            right = left + 1.5e+02;
            bottom = top + 132.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 1.5e+02 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 7 {
                u1 = 1.5e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 301.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 9 {
                u1 = 301.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 452.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 452.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 603.0 / sheet_w;
                v1 = 243.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 1.5e+02 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 1.5e+02 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 301.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 301.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 452.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 452.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 603.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 603.0 / sheet_w;
                v0 = 5.7e+02 / sheet_h;
                u0 = 754.0 / sheet_w;
                v1 = 703.0 / sheet_h;
            }
        }
        42 | 100 => {
            left = x - 94.0;
            top = (y + z) - 95.0;
            right = left + 1.6e+02;
            bottom = top + 1.3e+02;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 20;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 1.6e+02 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 7 {
                u1 = 1.6e+02 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 321.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 321.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 482.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 643.0 / sheet_w;
                v1 = 541.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 1.6e+02 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 1.6e+02 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 321.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 321.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 482.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 643.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 643.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 804.0 / sheet_w;
                v1 = 996.0 / sheet_h;
            }
        }
        43 | 101 => {
            left = x - 115.0;
            top = (y + z) - 116.0;
            right = left + 211.0;
            bottom = top + 149.0;
            if substate < 0xf {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 211.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 10 {
                u1 = 211.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 423.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 423.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 635.0 / sheet_w;
                v0 = 545.0 / sheet_h;
                u0 = 847.0 / sheet_w;
                v1 = 695.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 211.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x13 {
                u1 = 211.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 423.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x20 {
                u1 = 423.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if substate < 0x24 {
                u1 = 635.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 847.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            } else if 0x23 < substate {
                left = x - 96.0;
                top = (y + z) - 116.0;
                right = left + 171.0;
                bottom = top + 149.0;
                u1 = 847.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1019.0 / sheet_w;
                v1 = 1.5e+02 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 21;
            }
            left = x - (1.0 - z * 0.005) * 67.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 137.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 137.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 7 {
                u1 = 137.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 275.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 9 {
                u1 = 275.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 413.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 822.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 137.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 137.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 275.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 275.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 413.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 551.0 / sheet_w;
                v0 = 1.5e+02 / sheet_h;
                u0 = 689.0 / sheet_w;
                v1 = 272.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 41.0;
            top = (y + z) - 8e+01;
            right = left + 81.0;
            bottom = top + 97.0;
            u1 = 419.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 501.0 / sheet_w;
            v1 = 98.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 41.0;
            top = (y + z) - 9e+01;
            right = left + 81.0;
            bottom = top + 101.0;
            if substate < 3 {
                u1 = 839.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 921.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 921.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 1003.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            } else if 0xc < substate {
                u1 = 839.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 921.0 / sheet_w;
                v1 = 342.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 37.0;
            top = (y + z) - 92.0;
            right = left + 83.0;
            bottom = top + 1e+02;
            cycle = substate % 0x14;
            if cycle < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 83.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 8 {
                u1 = 83.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 167.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 167.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 251.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 251.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            } else if 0xf < cycle {
                u1 = 335.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 419.0 / sheet_w;
                v1 = 101.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = (x - 41.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 91.0;
            bottom = top + 112.0;
            u1 = -1.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 91.0 / sheet_w;
            v1 = 483.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 32.0;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 64.0 + left;
            bottom = (1.0 - z * 0.005) * 93.0 + top;
            u1 = 509.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 574.0 / sheet_w;
            v1 = 94.0 / sheet_h;
            sheet = 30;
        }
        59 => {
            if substate < 8 {
                left = x - 37.0;
                top = (y + z) - 7e+01;
                right = left + 74.0;
                bottom = top + 85.0;
                u1 = 599.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 674.0 / sheet_w;
                v1 = 86.0 / sheet_h;
            } else if 7 < substate {
                left = x - 41.0;
                top = (y + z) - 8e+01;
                right = left + 81.0;
                bottom = top + 97.0;
                u1 = 419.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 501.0 / sheet_w;
                v1 = 98.0 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 61.0;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 121.0 + left;
            bottom = (1.0 - z * 0.005) * 111.0 + top;
            if substate < 4 {
                u1 = 279.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 401.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 7 {
                u1 = 401.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 523.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 523.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 645.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 645.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 767.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 767.0 / sheet_w;
                v0 = 3.7e+02 / sheet_h;
                u0 = 889.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 20;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 67.0;
            top = (y + z) - (1.0 - z * 0.005) * 5e+01;
            right = (1.0 - z * 0.005) * 135.0 + left;
            bottom = (1.0 - z * 0.005) * 75.0 + top;
            if substate < 3 {
                u1 = 135.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate == 3 {
                u1 = -1.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 7 {
                u1 = 135.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 135.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            } else if 10 < substate {
                u1 = 135.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 566.0 / sheet_h;
            }
            sheet = 20;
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
        200 => {
            left = x - 58.0;
            top = (y + z) - 118.0;
            right = left + 108.0;
            bottom = top + 135.0;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 7 {
                u1 = 108.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if 6 < substate {
                u1 = 217.0 / sheet_w;
                v0 = 2.9e+02 / sheet_h;
                u0 = 326.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            }
            sheet = 21;
        }
        201 => {
            left = x - 27.0;
            top = (y + z) - 6e+01;
            right = left + 57.0;
            bottom = top + 81.0;
            u1 = 939.0 / sheet_w;
            v0 = 3.7e+02 / sheet_h;
            u0 = 997.0 / sheet_w;
            v1 = 452.0 / sheet_h;
            sheet = 20;
        }
        202 => {
            left = x - 26.0;
            top = (y + z) - 1e+02;
            right = left + 53.0;
            bottom = top + 117.0;
            if substate < 4 {
                u1 = 809.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 863.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if substate < 7 {
                u1 = 863.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 917.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 6 < substate {
                u1 = 917.0 / sheet_w;
                v0 = 865.0 / sheet_h;
                u0 = 971.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 20;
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
