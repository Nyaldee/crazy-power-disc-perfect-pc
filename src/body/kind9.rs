//! Le corps de la sorte 9, le boss : `FUN_007c8450` (joueur 0),
//! `FUN_007d2260` (joueur 1), et sa traînée, `FUN_007cd600` et
//! `FUN_007d7410`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 9.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_0040a250`, `FUN_0040a2c0`) :
/// ses feuilles `B2`.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "B2_00.ghp",
        1 => "B2_01.ghp",
        2 => "B2_02.ghp",
        3 => "B2_03.ghp",
        4 => "B2_04.ghp",
        5 => "B2_05.ghp",
        10 => "B2_10.ghp",
        0x0f => "CUT_IN_B2.ghp",
        0x14 => "B2_00_2.ghp",
        0x15 => "B2_01_2.ghp",
        0x16 => "B2_02_2.ghp",
        0x17 => "B2_03_2.ghp",
        0x18 => "B2_04_2.ghp",
        0x19 => "B2_05_2.ghp",
        0x1e => "B2_10_2.ghp",
        0x23 => "CUT_IN_B2_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_007c8450` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    clippy::manual_range_contains,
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
    let mut edge: f32 = 0.0;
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
            left = (x - 81.5) + 1e+01;
            top = (y + z) - 1.5e+02;
            right = left + 163.0;
            bottom = top + 192.0;
            cycle = substate % 0x6c;
            v1 = 386.5;
            v0 = 193.5;
            if cycle < 0x42 {
                v1 = 193.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if cycle < 10 {
                u0 = 0.5 / sheet_w;
                u1 = 164.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 164.5 / sheet_w;
                u1 = 328.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 328.5 / sheet_w;
                u1 = 492.5 / sheet_w;
            } else if cycle < 0x2a {
                u0 = 492.5 / sheet_w;
                u1 = 656.5 / sheet_w;
            } else if cycle < 0x36 {
                u0 = 656.5 / sheet_w;
                u1 = 820.5 / sheet_w;
            } else if cycle < 0x42 {
                u0 = 820.5 / sheet_w;
                u1 = 984.5 / sheet_w;
            } else if cycle < 0x4e {
                u0 = 0.5 / sheet_w;
                u1 = 164.5 / sheet_w;
            } else if cycle < 0x58 {
                u0 = 164.5 / sheet_w;
                u1 = 328.5 / sheet_w;
            } else if cycle < 0x62 {
                u0 = 328.5 / sheet_w;
                u1 = 492.5 / sheet_w;
            } else {
                u0 = 492.5 / sheet_w;
                u1 = 656.5 / sheet_w;
            }
            sheet = 0;
        }
        1 => {
            left = (x - 71.5) - 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 0.5 / sheet_w;
                u0 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 144.5 / sheet_w;
                u0 = 288.5 / sheet_w;
            } else {
                u1 = 288.5 / sheet_w;
                u0 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 0;
        }
        2 => {
            left = (x - 71.5) + 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 0.5 / sheet_w;
                u1 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 144.5 / sheet_w;
                u1 = 288.5 / sheet_w;
            } else {
                u0 = 288.5 / sheet_w;
                u1 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 0;
        }
        3 => {
            left = x - 71.0;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 192.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 0.5 / sheet_w;
                u1 = 143.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 143.5 / sheet_w;
                u1 = 286.5 / sheet_w;
            } else {
                u0 = 286.5 / sheet_w;
                u1 = 429.5 / sheet_w;
            }
            v0 = 522.5 / sheet_h;
            v1 = 715.5 / sheet_h;
            sheet = 0;
        }
        4 => {
            left = (x - 70.5) + 1e+01;
            top = (y + z) - 1e+02;
            right = left + 141.0;
            bottom = top + 155.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 432.5 / sheet_w;
                u1 = 574.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 574.5 / sheet_w;
                u1 = 716.5 / sheet_w;
            } else {
                u0 = 716.5 / sheet_w;
                u1 = 858.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 542.5 / sheet_h;
            sheet = 0;
        }
        5 => {
            left = (x - 72.5) - 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 429.5 / sheet_w;
                u0 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 575.5 / sheet_w;
                u0 = 721.5 / sheet_w;
            } else {
                u1 = 721.5 / sheet_w;
                u0 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 0;
        }
        6 => {
            left = (x - 72.5) + 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 429.5 / sheet_w;
                u1 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 575.5 / sheet_w;
                u1 = 721.5 / sheet_w;
            } else {
                u0 = 721.5 / sheet_w;
                u1 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 0;
        }
        7 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u1 = 867.5 / sheet_w;
            u0 = 1001.5 / sheet_w;
            sheet = 0;
        }
        8 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u1 = 1001.5 / sheet_w;
            u0 = 867.5 / sheet_w;
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 71.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u0 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u1 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 64.5;
            top = (y + z) - 135.0;
            right = left + 129.0;
            bottom = top + 171.0;
            u0 = 656.5 / sheet_w;
            v0 = 193.5 / sheet_h;
            u1 = 786.5 / sheet_w;
            v1 = 365.5 / sheet_h;
            sheet = 0;
        }
        11 | 14 | 15 | 172 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 579.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 727.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 0;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 91.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u1 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u0 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 0;
        }
        21 => {
            sheet = 1;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        22 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        23 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 219.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 438.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        24 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 438.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        25 => {
            sheet = 1;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        26 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        27 => {
            sheet = 1;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        28 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        30 => {
            left = ((x - 99.5) - jitter_x) - 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u1 = 219.5 / sheet_w;
            u0 = 419.5 / sheet_w;
            sheet = 1;
        }
        31 => {
            left = ((x - 99.5) - jitter_x) + 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u0 = 219.5 / sheet_w;
            u1 = 419.5 / sheet_w;
            sheet = 1;
        }
        32 => {
            left = ((x - 61.0) - jitter_x) + 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 1;
            u0 = 712.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u1 = 835.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        33 => {
            left = ((x - 61.0) - jitter_x) + 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 1;
            u0 = 835.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u1 = 958.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        39 | 41 | 111 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 153.0;
                bottom = top + 154.0;
                sheet = 10;
            } else {
                left = (x - 111.5) + 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 2;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 154.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 9 {
                u0 = 154.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 308.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 308.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 462.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 462.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 616.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 476.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 700.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 700.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 924.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 224.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x1b {
                u0 = 224.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 448.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 448.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 672.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 896.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            }
        }
        40 | 70 | 110 | 150 | 171 => {
            if substate < 0xb {
                left = (x - 69.5) + 12.0;
                top = (y + z) - 146.0;
                right = left + 139.0;
                bottom = top + 192.0;
                sheet = 10;
            } else {
                left = (x - 119.0) + 55.0;
                top = (y + z) - 1.6e+02;
                right = left + 238.0;
                bottom = top + 201.0;
                sheet = 2;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 140.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 7 {
                u0 = 140.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 280.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 9 {
                u0 = 280.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 420.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 420.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 560.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 239.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 239.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 478.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 478.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 717.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 717.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 956.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 0.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 239.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            } else if 0x14 < substate {
                u0 = 239.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 478.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 67.5) + 5.0;
                top = (y + z) - 144.0;
                right = left + 135.0;
                bottom = top + 181.0;
                sheet = 10;
            } else {
                left = (x - 104.0) + 1e+01;
                top = (y + z) - 2e+02;
                right = left + 208.0;
                bottom = top + 252.0;
                sheet = 2;
            }
            if substate < 6 {
                u0 = 616.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 752.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 10 {
                u0 = 752.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 888.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 616.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u1 = 752.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 752.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u1 = 888.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 209.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 209.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 418.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 418.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 627.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 627.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 836.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 209.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 3;
            } else if 0x20 < substate {
                u0 = 209.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 418.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 3;
            }
        }
        43 => {
            if substate < 0x10 {
                left = (x - 87.0) + 5.0;
                top = (y + z) - 151.0;
                right = left + 174.0;
                bottom = top + 199.0;
                sheet = 10;
            } else {
                left = (x - 112.0) + 2e+01;
                top = (y + z) - 1.4e+02;
                right = left + 224.0;
                bottom = top + 175.0;
                sheet = 3;
            }
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 175.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 9 {
                u0 = 175.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 350.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 350.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 525.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 525.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 700.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 643.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 643.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 868.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 0.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 225.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 225.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 450.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 450.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 675.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 675.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 900.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 123 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 61.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
                right = (1.0 - z * 0.005) * 142.0 + left;
                bottom = (1.0 - z * 0.005) * 1.7e+02 + top;
                sheet = 10;
            } else {
                left = x - (1.0 - z * 0.005) * 89.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.3e+02;
                right = (1.0 - z * 0.005) * 218.0 + left;
                bottom = (1.0 - z * 0.005) * 176.0 + top;
                sheet = 3;
            }
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 143.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 7 {
                u0 = 143.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 286.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 10 {
                u0 = 286.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 429.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 429.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 572.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 219.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 438.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 438.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x13 {
                u0 = 657.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 876.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x17 {
                u0 = 0.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            } else if 0x16 < substate {
                u0 = 219.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u1 = 438.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 76.0;
            top = (y + z) - 115.0;
            right = left + 152.0;
            bottom = top + 137.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 153.5 / sheet_w;
            v1 = 138.5 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = (x - 88.5) + 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v1 = 1013.5;
            v0 = 802.5;
            if substate < 9 {
                v1 = 802.5;
                v0 = 591.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                u1 = 178.5 / sheet_w;
            } else if substate < 6 {
                u0 = 178.5 / sheet_w;
                u1 = 356.5 / sheet_w;
            } else if substate < 7 {
                u0 = 356.5 / sheet_w;
                u1 = 534.5 / sheet_w;
            } else if substate < 8 {
                u0 = 534.5 / sheet_w;
                u1 = 712.5 / sheet_w;
            } else if substate < 9 {
                u0 = 712.5 / sheet_w;
                u1 = 890.5 / sheet_w;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                u1 = 178.5 / sheet_w;
            } else if substate < 0x12 {
                u0 = 178.5 / sheet_w;
                u1 = 356.5 / sheet_w;
            } else if substate < 0x17 {
                u0 = 356.5 / sheet_w;
                u1 = 534.5 / sheet_w;
            } else if 0x16 < substate {
                u0 = 534.5 / sheet_w;
                u1 = 712.5 / sheet_w;
            }
            sheet = 1;
        }
        51 => {
            left = x - 62.0;
            top = (y + z) - 1.5e+02;
            right = left + 124.0;
            bottom = top + 193.0;
            sheet = 10;
            cycle = substate % 0x2d;
            v0 = 0.5 / sheet_h;
            v1 = 194.5 / sheet_h;
            if (cycle < 5) || (0x27 < cycle) {
                u0 = 153.5 / sheet_w;
                u1 = 278.5 / sheet_w;
            } else if (cycle < 10) || (0x22 < cycle) {
                u0 = 278.5 / sheet_w;
                u1 = 403.5 / sheet_w;
            } else if (cycle < 0xf) || (0x1d < cycle) {
                u0 = 403.5 / sheet_w;
                u1 = 528.5 / sheet_w;
            } else if (cycle < 0x14) || (0x18 < cycle) {
                u0 = 528.5 / sheet_w;
                u1 = 653.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 653.5 / sheet_w;
                u1 = 778.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 88.5) + 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v0 = 802.5 / sheet_h;
            v1 = 1013.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 178.5 / sheet_w;
            sheet = 1;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.5e+02;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 166.0 + top;
            u0 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 102.5;
            top = (y + z) - 8e+01;
            right = left + 205.0;
            bottom = top + 138.0;
            sheet = 10;
            if substate < 6 {
                v0 = 558.5 / sheet_h;
                v1 = 698.5 / sheet_h;
            } else if substate < 0xc {
                v0 = 698.5 / sheet_h;
                v1 = 837.5 / sheet_h;
            } else {
                v0 = 837.5 / sheet_h;
                v1 = 976.5 / sheet_h;
            }
            u1 = 946.5 / sheet_w;
            u0 = 739.5 / sheet_w;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v1 = 591.5;
            v0 = 404.5;
            if substate < 0x11 {
                v1 = 404.5;
                v0 = 217.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 4 {
                u0 = 219.5 / sheet_w;
                u1 = 419.5 / sheet_w;
            } else if substate < 7 {
                u0 = 419.5 / sheet_w;
                u1 = 619.5 / sheet_w;
            } else if substate < 0xc {
                u0 = 619.5 / sheet_w;
                u1 = 819.5 / sheet_w;
            } else if substate < 0x11 {
                u0 = 819.5 / sheet_w;
                u1 = 1019.5 / sheet_w;
            } else if substate < 0x16 {
                u0 = 219.5 / sheet_w;
                u1 = 419.5 / sheet_w;
            } else {
                u0 = 419.5 / sheet_w;
                u1 = 619.5 / sheet_w;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 3 {
                u0 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate == 3 {
                u0 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 7 {
                u0 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if 10 < substate {
                u0 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            }
            sheet = 1;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 99.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.6e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u0 = 219.5 / sheet_w;
            u1 = 419.5 / sheet_w;
            sheet = 1;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        100 | 160 => {
            left = x - (1.0 - z * 0.005) * 79.0;
            right = (1.0 - z * 0.005) * 158.0 + left;
            sheet = 4;
            if substate < 0xc {
                top = (y + z) - (1.0 - z * 0.005) * 1.7e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else if substate < 0x10 {
                top = (y + z) - (1.0 - z * 0.005) * 2.2e+02;
                bottom = (1.0 - z * 0.005) * 283.0 + top;
                left = x - (1.0 - z * 0.005) * 153.0;
                right = (1.0 - z * 0.005) * 256.0 + left;
                sheet = 5;
            } else if substate < 0x1d {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 684.5 / sheet_h;
                v1 = 909.5 / sheet_h;
            }
            if substate < 6 {
                u0 = 149.5 / sheet_w;
                u1 = 308.5 / sheet_w;
            } else if substate < 10 {
                u0 = 308.5 / sheet_w;
                u1 = 467.5 / sheet_w;
            } else if substate < 0xc {
                u0 = 467.5 / sheet_w;
                u1 = 626.5 / sheet_w;
            } else if substate < 0xe {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u0 = 0.5 / sheet_w;
                u1 = 257.5 / sheet_w;
            } else if substate < 0xf {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u0 = 257.5 / sheet_w;
                u1 = 514.5 / sheet_w;
            } else if substate < 0x10 {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u0 = 514.5 / sheet_w;
                u1 = 771.5 / sheet_w;
            } else if substate < 0x1a {
                u0 = 626.5 / sheet_w;
                u1 = 785.5 / sheet_w;
            } else if substate < 0x1d {
                u0 = 785.5 / sheet_w;
                u1 = 944.5 / sheet_w;
            } else if substate < 0x20 {
                u0 = 0.5 / sheet_w;
                u1 = 159.5 / sheet_w;
            } else {
                u0 = 159.5 / sheet_w;
                u1 = 318.5 / sheet_w;
            }
        }
        120 | 122 => {
            left = x - (1.0 - z * 0.005) * (6e+01 - (substate * 10) as f32);
            top = (y + z) - (1.0 - z * 0.005) * ((substate * 0x1e) as f32 + 1.5e+02);
            right = (1.0 - z * 0.005) * (1.2e+02 - (substate * 0x14) as f32) + left;
            bottom = (1.0 - z * 0.005) * ((substate * 0x19) as f32 + 166.0) + top;
            u0 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 10;
        }
        121 => {
            left = 0.0;
            top = 0.0;
            right = 1.0;
            bottom = 1.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 1.5 / sheet_w;
            v1 = 1.5 / sheet_h;
            sheet = 10;
        }
        130 | 131 => {
            if (substate < 8) || (0xd < substate) {
                left = x - (1.0 - z * 0.005) * 78.5;
                top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
                right = (1.0 - z * 0.005) * 157.0 + left;
                bottom = (1.0 - z * 0.005) * 1.9e+02 + top;
            } else if substate < 0xe {
                left = x - (1.0 - z * 0.005) * 84.5;
                top = (y + z) - (1.0 - z * 0.005) * 193.0;
                right = (1.0 - z * 0.005) * 239.0 + left;
                bottom = (1.0 - z * 0.005) * 243.0 + top;
            }
            sheet = 5;
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 158.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 6 {
                u0 = 158.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 316.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 8 {
                u0 = 316.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 474.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 240.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 240.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 480.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 480.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 720.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 720.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 960.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 474.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 632.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 632.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 790.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 790.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 948.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x1b {
                u0 = 0.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u1 = 158.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else if substate < 0x1e {
                u0 = 158.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u1 = 316.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else {
                u0 = 316.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u1 = 474.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            }
        }
        140 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 165.0;
                bottom = top + 174.0;
                sheet = 4;
                v0 = 681.5 / sheet_h;
                v1 = 856.5 / sheet_h;
            } else {
                left = (x - 111.5) + 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 2;
                if substate < 0x12 {
                    v0 = 202.5 / sheet_h;
                    v1 = 462.5 / sheet_h;
                } else {
                    v0 = 462.5 / sheet_h;
                    v1 = 722.5 / sheet_h;
                }
            }
            if substate < 5 {
                u0 = 318.5 / sheet_w;
                u1 = 484.5 / sheet_w;
            } else if substate < 9 {
                u0 = 484.5 / sheet_w;
                u1 = 650.5 / sheet_w;
            } else if substate < 0xd {
                u0 = 650.5 / sheet_w;
                u1 = 816.5 / sheet_w;
            } else if substate < 0x10 {
                u0 = 816.5 / sheet_w;
                u1 = 982.5 / sheet_w;
            } else if substate < 0x11 {
                u0 = 476.5 / sheet_w;
                u1 = 700.5 / sheet_w;
            } else if substate < 0x12 {
                u0 = 700.5 / sheet_w;
                u1 = 924.5 / sheet_w;
            } else if substate < 0x15 {
                u0 = 0.5 / sheet_w;
                u1 = 224.5 / sheet_w;
            } else if substate < 0x1b {
                u0 = 224.5 / sheet_w;
                u1 = 448.5 / sheet_w;
            } else if substate < 0x21 {
                u0 = 448.5 / sheet_w;
                u1 = 672.5 / sheet_w;
            } else if 0x20 < substate {
                u0 = 672.5 / sheet_w;
                u1 = 896.5 / sheet_w;
            }
        }
        170 => {
            edge = (x - 69.5) + 12.0;
            left = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = (y + z) - 146.0;
            top = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = left + 139.0;
            right = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = top + 192.0;
            bottom = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            sheet = 10;
            u0 = 0.5 / sheet_w;
            v0 = 194.5 / sheet_h;
            u1 = 140.5 / sheet_w;
            v1 = 387.5 / sheet_h;
        }
        200 => {
            left = x - 61.0;
            top = (y + z) - 155.0;
            right = left + 122.0;
            bottom = top + 212.0;
            u0 = 0.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u1 = 123.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 3;
        }
        201 => {
            left = x - 61.0;
            top = (y + z) - 1.5e+02;
            right = left + 122.0;
            bottom = top + 212.0;
            u0 = 123.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u1 = 246.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 3;
        }
        202 => {
            left = x - 74.0;
            top = (y + z) - 1.6e+02;
            right = left + 148.0;
            bottom = top + 227.0;
            v1 = 456.5;
            v0 = 228.5;
            if substate < 0x31 {
                v1 = 228.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 0xc {
                u0 = 0.5 / sheet_w;
                u1 = 149.5 / sheet_w;
            } else if substate < 0x11 {
                u0 = 149.5 / sheet_w;
                u1 = 298.5 / sheet_w;
            } else if substate < 0x16 {
                u0 = 298.5 / sheet_w;
                u1 = 447.5 / sheet_w;
            } else if substate < 0x1b {
                u0 = 447.5 / sheet_w;
                u1 = 596.5 / sheet_w;
            } else if substate < 0x22 {
                u0 = 596.5 / sheet_w;
                u1 = 754.5 / sheet_w;
            } else if substate < 0x31 {
                u0 = 754.5 / sheet_w;
                u1 = 894.5 / sheet_w;
            } else if substate < 0x36 {
                u0 = 0.5 / sheet_w;
                u1 = 149.5 / sheet_w;
            } else if substate < 0x39 {
                u0 = 149.5 / sheet_w;
                u1 = 298.5 / sheet_w;
            } else if substate < 0x3b {
                u0 = 298.5 / sheet_w;
                u1 = 447.5 / sheet_w;
            } else if substate < 0x3d {
                u0 = 447.5 / sheet_w;
                u1 = 596.5 / sheet_w;
            } else if substate < 0x3f {
                u0 = 596.5 / sheet_w;
                u1 = 754.5 / sheet_w;
            } else {
                cycle = substate % 3;
                if cycle == 1 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u0 = 596.5 / sheet_w;
                    u1 = 754.5 / sheet_w;
                } else if cycle == 2 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u0 = 754.5 / sheet_w;
                    u1 = 894.5 / sheet_w;
                } else {
                    v0 = 456.5 / sheet_h;
                    v1 = 684.5 / sheet_h;
                    u0 = 0.5 / sheet_w;
                    u1 = 149.5 / sheet_w;
                }
            }
            sheet = 4;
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

/// Transcrit de `FUN_007d2260` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    clippy::manual_range_contains,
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
    let mut edge: f32 = 0.0;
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
            left = (x - 81.5) - 1e+01;
            top = (y + z) - 1.5e+02;
            right = left + 163.0;
            bottom = top + 192.0;
            cycle = substate % 0x6c;
            v1 = 386.5;
            v0 = 193.5;
            if cycle < 0x42 {
                v1 = 193.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if cycle < 10 {
                u1 = 0.5 / sheet_w;
                u0 = 164.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 164.5 / sheet_w;
                u0 = 328.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 328.5 / sheet_w;
                u0 = 492.5 / sheet_w;
            } else if cycle < 0x2a {
                u1 = 492.5 / sheet_w;
                u0 = 656.5 / sheet_w;
            } else if cycle < 0x36 {
                u1 = 656.5 / sheet_w;
                u0 = 820.5 / sheet_w;
            } else if cycle < 0x42 {
                u1 = 820.5 / sheet_w;
                u0 = 984.5 / sheet_w;
            } else if cycle < 0x4e {
                u1 = 0.5 / sheet_w;
                u0 = 164.5 / sheet_w;
            } else if cycle < 0x58 {
                u1 = 164.5 / sheet_w;
                u0 = 328.5 / sheet_w;
            } else if cycle < 0x62 {
                u1 = 328.5 / sheet_w;
                u0 = 492.5 / sheet_w;
            } else {
                u1 = 492.5 / sheet_w;
                u0 = 656.5 / sheet_w;
            }
            sheet = 20;
        }
        1 => {
            left = (x - 71.5) - 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 0.5 / sheet_w;
                u0 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 144.5 / sheet_w;
                u0 = 288.5 / sheet_w;
            } else {
                u1 = 288.5 / sheet_w;
                u0 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 20;
        }
        2 => {
            left = (x - 71.5) + 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 0.5 / sheet_w;
                u1 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 144.5 / sheet_w;
                u1 = 288.5 / sheet_w;
            } else {
                u0 = 288.5 / sheet_w;
                u1 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 20;
        }
        3 => {
            left = x - 71.0;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 192.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 0.5 / sheet_w;
                u0 = 143.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 143.5 / sheet_w;
                u0 = 286.5 / sheet_w;
            } else {
                u1 = 286.5 / sheet_w;
                u0 = 429.5 / sheet_w;
            }
            v0 = 522.5 / sheet_h;
            v1 = 715.5 / sheet_h;
            sheet = 20;
        }
        4 => {
            left = (x - 70.5) - 1e+01;
            top = (y + z) - 1e+02;
            right = left + 141.0;
            bottom = top + 155.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 432.5 / sheet_w;
                u0 = 574.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 574.5 / sheet_w;
                u0 = 716.5 / sheet_w;
            } else {
                u1 = 716.5 / sheet_w;
                u0 = 858.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 542.5 / sheet_h;
            sheet = 20;
        }
        5 => {
            left = (x - 72.5) - 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 429.5 / sheet_w;
                u0 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 575.5 / sheet_w;
                u0 = 721.5 / sheet_w;
            } else {
                u1 = 721.5 / sheet_w;
                u0 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 20;
        }
        6 => {
            left = (x - 72.5) + 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 429.5 / sheet_w;
                u1 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 575.5 / sheet_w;
                u1 = 721.5 / sheet_w;
            } else {
                u0 = 721.5 / sheet_w;
                u1 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 20;
        }
        7 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u0 = 1001.5 / sheet_w;
            u1 = 867.5 / sheet_w;
            sheet = 20;
        }
        8 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u0 = 867.5 / sheet_w;
            u1 = 1001.5 / sheet_w;
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 91.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u1 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u0 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 64.5;
            top = (y + z) - 135.0;
            right = left + 129.0;
            bottom = top + 171.0;
            u1 = 656.5 / sheet_w;
            v0 = 193.5 / sheet_h;
            u0 = 786.5 / sheet_w;
            v1 = 365.5 / sheet_h;
            sheet = 20;
        }
        11 | 14 | 15 | 172 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 579.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 727.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 20;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 71.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u0 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u1 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 20;
        }
        21 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        22 => {
            sheet = 21;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        23 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 219.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 438.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        24 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 438.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        25 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        26 => {
            sheet = 21;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        27 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        28 => {
            sheet = 21;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0xf {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        30 => {
            left = ((x - 99.5) - jitter_x) + 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u0 = 219.5 / sheet_w;
            u1 = 419.5 / sheet_w;
            sheet = 21;
        }
        31 => {
            left = ((x - 99.5) - jitter_x) - 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u1 = 219.5 / sheet_w;
            u0 = 419.5 / sheet_w;
            sheet = 21;
        }
        32 => {
            left = ((x - 61.0) - jitter_x) - 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 21;
            u1 = 712.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u0 = 835.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        33 => {
            left = ((x - 61.0) - jitter_x) - 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 21;
            u1 = 835.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u0 = 958.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        39 | 41 | 111 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 153.0;
                bottom = top + 154.0;
                sheet = 30;
            } else {
                left = (x - 111.5) - 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 22;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 154.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 9 {
                u1 = 154.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 308.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 308.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 462.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 462.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 616.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 476.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 700.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 700.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 924.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 224.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x1b {
                u1 = 224.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 448.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 448.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 672.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 896.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            }
        }
        40 | 70 | 110 | 150 | 171 => {
            if substate < 0xb {
                left = (x - 69.5) - 12.0;
                top = (y + z) - 146.0;
                right = left + 139.0;
                bottom = top + 192.0;
                sheet = 30;
            } else {
                left = (x - 119.0) - 55.0;
                top = (y + z) - 1.6e+02;
                right = left + 238.0;
                bottom = top + 201.0;
                sheet = 22;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 140.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 7 {
                u1 = 140.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 280.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 9 {
                u1 = 280.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 420.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 420.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 560.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 239.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 239.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 478.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 478.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 717.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 717.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 956.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 0.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 239.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            } else if 0x14 < substate {
                u1 = 239.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 478.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 67.5) - 5.0;
                top = (y + z) - 144.0;
                right = left + 135.0;
                bottom = top + 181.0;
                sheet = 30;
            } else {
                left = (x - 104.0) - 1e+01;
                top = (y + z) - 2e+02;
                right = left + 208.0;
                bottom = top + 252.0;
                sheet = 22;
            }
            if substate < 6 {
                u1 = 616.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 752.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 10 {
                u1 = 752.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 888.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 616.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u0 = 752.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 752.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u0 = 888.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 209.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 209.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 418.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 418.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 627.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 627.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 836.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 209.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 23;
            } else if 0x20 < substate {
                u1 = 209.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 418.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 23;
            }
        }
        43 => {
            if substate < 0x10 {
                left = (x - 87.0) - 5.0;
                top = (y + z) - 151.0;
                right = left + 174.0;
                bottom = top + 199.0;
                sheet = 30;
            } else {
                left = (x - 112.0) - 2e+01;
                top = (y + z) - 1.4e+02;
                right = left + 224.0;
                bottom = top + 175.0;
                sheet = 23;
            }
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 175.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 9 {
                u1 = 175.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 350.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 350.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 525.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 525.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 700.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 643.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 643.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 868.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 0.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 225.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 225.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 450.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 450.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 675.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 675.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 900.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 123 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 81.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
                right = (1.0 - z * 0.005) * 142.0 + left;
                bottom = (1.0 - z * 0.005) * 1.7e+02 + top;
                sheet = 30;
            } else {
                left = x - (1.0 - z * 0.005) * 129.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.3e+02;
                right = (1.0 - z * 0.005) * 218.0 + left;
                bottom = (1.0 - z * 0.005) * 176.0 + top;
                sheet = 23;
            }
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 143.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 7 {
                u1 = 143.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 286.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 10 {
                u1 = 286.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 429.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 429.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 572.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 0.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 219.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 438.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 438.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x13 {
                u1 = 657.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 876.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x17 {
                u1 = 0.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            } else if 0x16 < substate {
                u1 = 219.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u0 = 438.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 76.0;
            top = (y + z) - 115.0;
            right = left + 152.0;
            bottom = top + 137.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 153.5 / sheet_w;
            v1 = 138.5 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = (x - 88.5) - 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v1 = 1013.5;
            v0 = 802.5;
            if substate < 9 {
                v1 = 802.5;
                v0 = 591.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                u0 = 178.5 / sheet_w;
            } else if substate < 6 {
                u1 = 178.5 / sheet_w;
                u0 = 356.5 / sheet_w;
            } else if substate < 7 {
                u1 = 356.5 / sheet_w;
                u0 = 534.5 / sheet_w;
            } else if substate < 8 {
                u1 = 534.5 / sheet_w;
                u0 = 712.5 / sheet_w;
            } else if substate < 9 {
                u1 = 712.5 / sheet_w;
                u0 = 890.5 / sheet_w;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                u0 = 178.5 / sheet_w;
            } else if substate < 0x12 {
                u1 = 178.5 / sheet_w;
                u0 = 356.5 / sheet_w;
            } else if substate < 0x17 {
                u1 = 356.5 / sheet_w;
                u0 = 534.5 / sheet_w;
            } else if 0x16 < substate {
                u1 = 534.5 / sheet_w;
                u0 = 712.5 / sheet_w;
            }
            sheet = 21;
        }
        51 => {
            left = x - 62.0;
            top = (y + z) - 1.5e+02;
            right = left + 124.0;
            bottom = top + 193.0;
            sheet = 30;
            cycle = substate % 0x2d;
            v0 = 0.5 / sheet_h;
            v1 = 194.5 / sheet_h;
            if (cycle < 5) || (0x27 < cycle) {
                u1 = 153.5 / sheet_w;
                u0 = 278.5 / sheet_w;
            } else if (cycle < 10) || (0x22 < cycle) {
                u1 = 278.5 / sheet_w;
                u0 = 403.5 / sheet_w;
            } else if (cycle < 0xf) || (0x1d < cycle) {
                u1 = 403.5 / sheet_w;
                u0 = 528.5 / sheet_w;
            } else if (cycle < 0x14) || (0x18 < cycle) {
                u1 = 528.5 / sheet_w;
                u0 = 653.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 653.5 / sheet_w;
                u0 = 778.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 88.5) - 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v0 = 802.5 / sheet_h;
            v1 = 1013.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 178.5 / sheet_w;
            sheet = 21;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.5e+02;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 166.0 + top;
            u1 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 102.5;
            top = (y + z) - 8e+01;
            right = left + 205.0;
            bottom = top + 138.0;
            sheet = 30;
            if substate < 6 {
                v0 = 558.5 / sheet_h;
                v1 = 698.5 / sheet_h;
            } else if substate < 0xc {
                v0 = 698.5 / sheet_h;
                v1 = 837.5 / sheet_h;
            } else {
                v0 = 837.5 / sheet_h;
                v1 = 976.5 / sheet_h;
            }
            u0 = 946.5 / sheet_w;
            u1 = 739.5 / sheet_w;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v1 = 591.5;
            v0 = 404.5;
            if substate < 0x11 {
                v1 = 404.5;
                v0 = 217.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 4 {
                u1 = 219.5 / sheet_w;
                u0 = 419.5 / sheet_w;
            } else if substate < 7 {
                u1 = 419.5 / sheet_w;
                u0 = 619.5 / sheet_w;
            } else if substate < 0xc {
                u1 = 619.5 / sheet_w;
                u0 = 819.5 / sheet_w;
            } else if substate < 0x11 {
                u1 = 819.5 / sheet_w;
                u0 = 1019.5 / sheet_w;
            } else if substate < 0x16 {
                u1 = 219.5 / sheet_w;
                u0 = 419.5 / sheet_w;
            } else {
                u1 = 419.5 / sheet_w;
                u0 = 619.5 / sheet_w;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 3 {
                u1 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate == 3 {
                u1 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 7 {
                u1 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if 10 < substate {
                u1 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            }
            sheet = 21;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 99.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.6e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u1 = 219.5 / sheet_w;
            u0 = 419.5 / sheet_w;
            sheet = 21;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        100 | 160 => {
            left = x - (1.0 - z * 0.005) * 79.0;
            right = (1.0 - z * 0.005) * 158.0 + left;
            sheet = 24;
            if substate < 0xc {
                top = (y + z) - (1.0 - z * 0.005) * 1.7e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else if substate < 0x10 {
                top = (y + z) - (1.0 - z * 0.005) * 2.2e+02;
                bottom = (1.0 - z * 0.005) * 283.0 + top;
                left = x - (1.0 - z * 0.005) * 153.0;
                right = (1.0 - z * 0.005) * 256.0 + left;
                sheet = 25;
            } else if substate < 0x1d {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 684.5 / sheet_h;
                v1 = 909.5 / sheet_h;
            }
            if substate < 6 {
                u1 = 149.5 / sheet_w;
                u0 = 308.5 / sheet_w;
            } else if substate < 10 {
                u1 = 308.5 / sheet_w;
                u0 = 467.5 / sheet_w;
            } else if substate < 0xc {
                u1 = 467.5 / sheet_w;
                u0 = 626.5 / sheet_w;
            } else if substate < 0xe {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u1 = 0.5 / sheet_w;
                u0 = 257.5 / sheet_w;
            } else if substate < 0xf {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u1 = 257.5 / sheet_w;
                u0 = 514.5 / sheet_w;
            } else if substate < 0x10 {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u1 = 514.5 / sheet_w;
                u0 = 771.5 / sheet_w;
            } else if substate < 0x1a {
                u1 = 626.5 / sheet_w;
                u0 = 785.5 / sheet_w;
            } else if substate < 0x1d {
                u1 = 785.5 / sheet_w;
                u0 = 944.5 / sheet_w;
            } else if substate < 0x20 {
                u1 = 0.5 / sheet_w;
                u0 = 159.5 / sheet_w;
            } else {
                u1 = 159.5 / sheet_w;
                u0 = 318.5 / sheet_w;
            }
        }
        120 | 122 => {
            left = x - (1.0 - z * 0.005) * (6e+01 - (substate * 10) as f32);
            top = (y + z) - (1.0 - z * 0.005) * ((substate * 0x1e) as f32 + 1.5e+02);
            right = (1.0 - z * 0.005) * (1.2e+02 - (substate * 0x14) as f32) + left;
            bottom = (1.0 - z * 0.005) * ((substate * 0x19) as f32 + 166.0) + top;
            u1 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 30;
        }
        121 => {
            left = 0.0;
            top = 0.0;
            right = 1.0;
            bottom = 1.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 1.5 / sheet_w;
            v1 = 1.5 / sheet_h;
            sheet = 30;
        }
        130 | 131 => {
            if (substate < 8) || (0xd < substate) {
                left = x - (1.0 - z * 0.005) * 78.5;
                top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
                right = (1.0 - z * 0.005) * 157.0 + left;
                bottom = (1.0 - z * 0.005) * 1.9e+02 + top;
            } else if substate < 0xe {
                left = x - (1.0 - z * 0.005) * 84.5;
                top = (y + z) - (1.0 - z * 0.005) * 193.0;
                right = (1.0 - z * 0.005) * 239.0 + left;
                bottom = (1.0 - z * 0.005) * 243.0 + top;
            }
            sheet = 25;
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 158.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 6 {
                u1 = 158.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 316.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 8 {
                u1 = 316.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 474.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 240.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 240.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 480.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 480.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 720.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 720.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 960.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 474.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 632.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 632.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 790.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 790.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 948.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x1b {
                u1 = 0.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u0 = 158.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else if substate < 0x1e {
                u1 = 158.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u0 = 316.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else {
                u1 = 316.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u0 = 474.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            }
        }
        140 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 165.0;
                bottom = top + 174.0;
                sheet = 24;
                v0 = 681.5 / sheet_h;
                v1 = 856.5 / sheet_h;
            } else {
                left = (x - 111.5) - 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 22;
                if substate < 0x12 {
                    v0 = 202.5 / sheet_h;
                    v1 = 462.5 / sheet_h;
                } else {
                    v0 = 462.5 / sheet_h;
                    v1 = 722.5 / sheet_h;
                }
            }
            if substate < 5 {
                u1 = 318.5 / sheet_w;
                u0 = 484.5 / sheet_w;
            } else if substate < 9 {
                u1 = 484.5 / sheet_w;
                u0 = 650.5 / sheet_w;
            } else if substate < 0xd {
                u1 = 650.5 / sheet_w;
                u0 = 816.5 / sheet_w;
            } else if substate < 0x10 {
                u1 = 816.5 / sheet_w;
                u0 = 982.5 / sheet_w;
            } else if substate < 0x11 {
                u1 = 476.5 / sheet_w;
                u0 = 700.5 / sheet_w;
            } else if substate < 0x12 {
                u1 = 700.5 / sheet_w;
                u0 = 924.5 / sheet_w;
            } else if substate < 0x15 {
                u1 = 0.5 / sheet_w;
                u0 = 224.5 / sheet_w;
            } else if substate < 0x1b {
                u1 = 224.5 / sheet_w;
                u0 = 448.5 / sheet_w;
            } else if substate < 0x21 {
                u1 = 448.5 / sheet_w;
                u0 = 672.5 / sheet_w;
            } else if 0x20 < substate {
                u1 = 672.5 / sheet_w;
                u0 = 896.5 / sheet_w;
            }
        }
        170 => {
            edge = (x - 69.5) - 12.0;
            left = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = (y + z) - 146.0;
            top = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = left + 139.0;
            right = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = top + 192.0;
            bottom = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            sheet = 30;
            u1 = 0.5 / sheet_w;
            v0 = 194.5 / sheet_h;
            u0 = 140.5 / sheet_w;
            v1 = 387.5 / sheet_h;
        }
        200 => {
            left = x - 61.0;
            top = (y + z) - 155.0;
            right = left + 122.0;
            bottom = top + 212.0;
            u1 = 0.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u0 = 123.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 23;
        }
        201 => {
            left = x - 61.0;
            top = (y + z) - 1.5e+02;
            right = left + 122.0;
            bottom = top + 212.0;
            u1 = 123.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u0 = 246.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 23;
        }
        202 => {
            left = x - 74.0;
            top = (y + z) - 1.6e+02;
            right = left + 148.0;
            bottom = top + 227.0;
            v1 = 456.5;
            v0 = 228.5;
            if substate < 0x31 {
                v1 = 228.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 0xc {
                u1 = 0.5 / sheet_w;
                u0 = 149.5 / sheet_w;
            } else if substate < 0x11 {
                u1 = 149.5 / sheet_w;
                u0 = 298.5 / sheet_w;
            } else if substate < 0x16 {
                u1 = 298.5 / sheet_w;
                u0 = 447.5 / sheet_w;
            } else if substate < 0x1b {
                u1 = 447.5 / sheet_w;
                u0 = 596.5 / sheet_w;
            } else if substate < 0x22 {
                u1 = 596.5 / sheet_w;
                u0 = 754.5 / sheet_w;
            } else if substate < 0x31 {
                u1 = 754.5 / sheet_w;
                u0 = 894.5 / sheet_w;
            } else if substate < 0x36 {
                u1 = 0.5 / sheet_w;
                u0 = 149.5 / sheet_w;
            } else if substate < 0x39 {
                u1 = 149.5 / sheet_w;
                u0 = 298.5 / sheet_w;
            } else if substate < 0x3b {
                u1 = 298.5 / sheet_w;
                u0 = 447.5 / sheet_w;
            } else if substate < 0x3d {
                u1 = 447.5 / sheet_w;
                u0 = 596.5 / sheet_w;
            } else if substate < 0x3f {
                u1 = 596.5 / sheet_w;
                u0 = 754.5 / sheet_w;
            } else {
                cycle = substate % 3;
                if cycle == 1 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u1 = 596.5 / sheet_w;
                    u0 = 754.5 / sheet_w;
                } else if cycle == 2 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u1 = 754.5 / sheet_w;
                    u0 = 894.5 / sheet_w;
                } else {
                    v0 = 456.5 / sheet_h;
                    v1 = 684.5 / sheet_h;
                    u1 = 0.5 / sheet_w;
                    u0 = 149.5 / sheet_w;
                }
            }
            sheet = 24;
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

/// Transcrit de `FUN_007cd600` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    unused_assignments
)]
pub fn trail_p0(
    x: f32,
    y: f32,
    z: f32,
    substate: i32,
    state: i32,
    mut fade: f32,
    rng: &Rng,
    sheet_size: [f32; 2],
) -> Option<BodyFrame> {
    let jitter_x = f32::from(rng.next_u15() % 10);
    let jitter_y = f32::from(rng.next_u15() % 10);
    let [sheet_w, sheet_h] = sheet_size;
    let mut bottom: f32 = 0.0;
    let mut cycle: i32 = 0;
    let mut edge: f32 = 0.0;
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
            left = (x - 81.5) + 1e+01;
            top = (y + z) - 1.5e+02;
            right = left + 163.0;
            bottom = top + 192.0;
            cycle = substate % 0x6c;
            v1 = 386.5;
            v0 = 193.5;
            if cycle < 0x42 {
                v1 = 193.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if cycle < 10 {
                u0 = 0.5 / sheet_w;
                u1 = 164.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 164.5 / sheet_w;
                u1 = 328.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 328.5 / sheet_w;
                u1 = 492.5 / sheet_w;
            } else if cycle < 0x2a {
                u0 = 492.5 / sheet_w;
                u1 = 656.5 / sheet_w;
            } else if cycle < 0x36 {
                u0 = 656.5 / sheet_w;
                u1 = 820.5 / sheet_w;
            } else if cycle < 0x42 {
                u0 = 820.5 / sheet_w;
                u1 = 984.5 / sheet_w;
            } else if cycle < 0x4e {
                u0 = 0.5 / sheet_w;
                u1 = 164.5 / sheet_w;
            } else if cycle < 0x58 {
                u0 = 164.5 / sheet_w;
                u1 = 328.5 / sheet_w;
            } else if cycle < 0x62 {
                u0 = 328.5 / sheet_w;
                u1 = 492.5 / sheet_w;
            } else {
                u0 = 492.5 / sheet_w;
                u1 = 656.5 / sheet_w;
            }
            sheet = 0;
        }
        1 => {
            left = (x - 71.5) - 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 0.5 / sheet_w;
                u0 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 144.5 / sheet_w;
                u0 = 288.5 / sheet_w;
            } else {
                u1 = 288.5 / sheet_w;
                u0 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 0;
        }
        2 => {
            left = (x - 71.5) + 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 0.5 / sheet_w;
                u1 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 144.5 / sheet_w;
                u1 = 288.5 / sheet_w;
            } else {
                u0 = 288.5 / sheet_w;
                u1 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 0;
        }
        3 => {
            left = x - 71.0;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 192.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 0.5 / sheet_w;
                u1 = 143.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 143.5 / sheet_w;
                u1 = 286.5 / sheet_w;
            } else {
                u0 = 286.5 / sheet_w;
                u1 = 429.5 / sheet_w;
            }
            v0 = 522.5 / sheet_h;
            v1 = 715.5 / sheet_h;
            sheet = 0;
        }
        4 => {
            left = (x - 70.5) + 1e+01;
            top = (y + z) - 1e+02;
            right = left + 141.0;
            bottom = top + 155.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 432.5 / sheet_w;
                u1 = 574.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 574.5 / sheet_w;
                u1 = 716.5 / sheet_w;
            } else {
                u0 = 716.5 / sheet_w;
                u1 = 858.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 542.5 / sheet_h;
            sheet = 0;
        }
        5 => {
            left = (x - 72.5) - 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 429.5 / sheet_w;
                u0 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 575.5 / sheet_w;
                u0 = 721.5 / sheet_w;
            } else {
                u1 = 721.5 / sheet_w;
                u0 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 0;
        }
        6 => {
            left = (x - 72.5) + 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 429.5 / sheet_w;
                u1 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 575.5 / sheet_w;
                u1 = 721.5 / sheet_w;
            } else {
                u0 = 721.5 / sheet_w;
                u1 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 0;
        }
        7 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u1 = 867.5 / sheet_w;
            u0 = 1001.5 / sheet_w;
            sheet = 0;
        }
        8 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u1 = 1001.5 / sheet_w;
            u0 = 867.5 / sheet_w;
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 71.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u0 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u1 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 64.5;
            top = (y + z) - 135.0;
            right = left + 129.0;
            bottom = top + 171.0;
            u0 = 656.5 / sheet_w;
            v0 = 193.5 / sheet_h;
            u1 = 786.5 / sheet_w;
            v1 = 365.5 / sheet_h;
            sheet = 0;
        }
        11 | 14 | 15 | 172 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 579.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 727.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 0;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 91.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u1 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u0 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 0;
        }
        21 => {
            sheet = 1;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        22 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        23 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 219.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 438.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        24 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 438.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        25 => {
            sheet = 1;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        26 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        27 => {
            sheet = 1;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        28 => {
            sheet = 1;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u0 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 0;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 0;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        30 => {
            left = ((x - 99.5) - jitter_x) - 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u1 = 219.5 / sheet_w;
            u0 = 419.5 / sheet_w;
            sheet = 1;
        }
        31 => {
            left = ((x - 99.5) - jitter_x) + 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u0 = 219.5 / sheet_w;
            u1 = 419.5 / sheet_w;
            sheet = 1;
        }
        32 => {
            left = ((x - 61.0) - jitter_x) + 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 1;
            u0 = 712.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u1 = 835.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        33 => {
            left = ((x - 61.0) - jitter_x) + 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 1;
            u0 = 835.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u1 = 958.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        39 | 41 | 111 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 153.0;
                bottom = top + 154.0;
                sheet = 10;
            } else {
                left = (x - 111.5) + 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 2;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 154.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 9 {
                u0 = 154.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 308.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 308.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 462.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 462.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u1 = 616.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 476.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 700.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 700.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 924.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 224.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x1b {
                u0 = 224.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 448.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 448.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 672.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 896.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            }
        }
        40 | 70 | 110 | 150 | 171 => {
            if substate < 0xb {
                left = (x - 69.5) + 12.0;
                top = (y + z) - 146.0;
                right = left + 139.0;
                bottom = top + 192.0;
                sheet = 10;
            } else {
                left = (x - 119.0) + 55.0;
                top = (y + z) - 1.6e+02;
                right = left + 238.0;
                bottom = top + 201.0;
                sheet = 2;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 140.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 7 {
                u0 = 140.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 280.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 9 {
                u0 = 280.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 420.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 420.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 560.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 239.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 239.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 478.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 478.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 717.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 717.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 956.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 0.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 239.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            } else if 0x14 < substate {
                u0 = 239.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u1 = 478.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 67.5) + 5.0;
                top = (y + z) - 144.0;
                right = left + 135.0;
                bottom = top + 181.0;
                sheet = 10;
            } else {
                left = (x - 104.0) + 1e+01;
                top = (y + z) - 2e+02;
                right = left + 208.0;
                bottom = top + 252.0;
                sheet = 2;
            }
            if substate < 6 {
                u0 = 616.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 752.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 10 {
                u0 = 752.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u1 = 888.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 616.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u1 = 752.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 752.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u1 = 888.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 209.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 209.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 418.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 418.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 627.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 627.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u1 = 836.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 209.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 3;
            } else if 0x20 < substate {
                u0 = 209.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 418.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 3;
            }
        }
        43 => {
            if substate < 0x10 {
                left = (x - 87.0) + 5.0;
                top = (y + z) - 151.0;
                right = left + 174.0;
                bottom = top + 199.0;
                sheet = 10;
            } else {
                left = (x - 112.0) + 2e+01;
                top = (y + z) - 1.4e+02;
                right = left + 224.0;
                bottom = top + 175.0;
                sheet = 3;
            }
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 175.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 9 {
                u0 = 175.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 350.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 350.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 525.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 525.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 700.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 643.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 643.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 868.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 0.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 225.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 225.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 450.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 450.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 675.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 675.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u1 = 900.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 123 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 61.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
                right = (1.0 - z * 0.005) * 142.0 + left;
                bottom = (1.0 - z * 0.005) * 1.7e+02 + top;
                sheet = 10;
            } else {
                left = x - (1.0 - z * 0.005) * 89.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.3e+02;
                right = (1.0 - z * 0.005) * 218.0 + left;
                bottom = (1.0 - z * 0.005) * 176.0 + top;
                sheet = 3;
            }
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 143.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 7 {
                u0 = 143.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 286.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 10 {
                u0 = 286.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 429.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 429.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u1 = 572.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 219.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 438.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 438.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x13 {
                u0 = 657.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u1 = 876.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x17 {
                u0 = 0.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            } else if 0x16 < substate {
                u0 = 219.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u1 = 438.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 76.0;
            top = (y + z) - 115.0;
            right = left + 152.0;
            bottom = top + 137.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 153.5 / sheet_w;
            v1 = 138.5 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = (x - 88.5) + 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v1 = 1013.5;
            v0 = 802.5;
            if substate < 9 {
                v1 = 802.5;
                v0 = 591.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                u1 = 178.5 / sheet_w;
            } else if substate < 6 {
                u0 = 178.5 / sheet_w;
                u1 = 356.5 / sheet_w;
            } else if substate < 7 {
                u0 = 356.5 / sheet_w;
                u1 = 534.5 / sheet_w;
            } else if substate < 8 {
                u0 = 534.5 / sheet_w;
                u1 = 712.5 / sheet_w;
            } else if substate < 9 {
                u0 = 712.5 / sheet_w;
                u1 = 890.5 / sheet_w;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                u1 = 178.5 / sheet_w;
            } else if substate < 0x12 {
                u0 = 178.5 / sheet_w;
                u1 = 356.5 / sheet_w;
            } else if substate < 0x17 {
                u0 = 356.5 / sheet_w;
                u1 = 534.5 / sheet_w;
            } else if 0x16 < substate {
                u0 = 534.5 / sheet_w;
                u1 = 712.5 / sheet_w;
            }
            sheet = 1;
        }
        51 => {
            left = x - 62.0;
            top = (y + z) - 1.5e+02;
            right = left + 124.0;
            bottom = top + 193.0;
            sheet = 10;
            cycle = substate % 0x2d;
            v0 = 0.5 / sheet_h;
            v1 = 194.5 / sheet_h;
            if (cycle < 5) || (0x27 < cycle) {
                u0 = 153.5 / sheet_w;
                u1 = 278.5 / sheet_w;
            } else if (cycle < 10) || (0x22 < cycle) {
                u0 = 278.5 / sheet_w;
                u1 = 403.5 / sheet_w;
            } else if (cycle < 0xf) || (0x1d < cycle) {
                u0 = 403.5 / sheet_w;
                u1 = 528.5 / sheet_w;
            } else if (cycle < 0x14) || (0x18 < cycle) {
                u0 = 528.5 / sheet_w;
                u1 = 653.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 653.5 / sheet_w;
                u1 = 778.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 88.5) + 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v0 = 802.5 / sheet_h;
            v1 = 1013.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 178.5 / sheet_w;
            sheet = 1;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.5e+02;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 166.0 + top;
            u0 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 102.5;
            top = (y + z) - 8e+01;
            right = left + 205.0;
            bottom = top + 138.0;
            sheet = 10;
            if substate < 6 {
                v0 = 558.5 / sheet_h;
                v1 = 698.5 / sheet_h;
            } else if substate < 0xc {
                v0 = 698.5 / sheet_h;
                v1 = 837.5 / sheet_h;
            } else {
                v0 = 837.5 / sheet_h;
                v1 = 976.5 / sheet_h;
            }
            u1 = 946.5 / sheet_w;
            u0 = 739.5 / sheet_w;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v1 = 591.5;
            v0 = 404.5;
            if substate < 0x11 {
                v1 = 404.5;
                v0 = 217.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 4 {
                u0 = 219.5 / sheet_w;
                u1 = 419.5 / sheet_w;
            } else if substate < 7 {
                u0 = 419.5 / sheet_w;
                u1 = 619.5 / sheet_w;
            } else if substate < 0xc {
                u0 = 619.5 / sheet_w;
                u1 = 819.5 / sheet_w;
            } else if substate < 0x11 {
                u0 = 819.5 / sheet_w;
                u1 = 1019.5 / sheet_w;
            } else if substate < 0x16 {
                u0 = 219.5 / sheet_w;
                u1 = 419.5 / sheet_w;
            } else {
                u0 = 419.5 / sheet_w;
                u1 = 619.5 / sheet_w;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 3 {
                u0 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate == 3 {
                u0 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 7 {
                u0 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if 10 < substate {
                u0 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u1 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            }
            sheet = 1;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 99.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.6e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u0 = 219.5 / sheet_w;
            u1 = 419.5 / sheet_w;
            sheet = 1;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        100 | 160 => {
            left = x - (1.0 - z * 0.005) * 79.0;
            right = (1.0 - z * 0.005) * 158.0 + left;
            sheet = 4;
            if substate < 0xc {
                top = (y + z) - (1.0 - z * 0.005) * 1.7e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else if substate < 0x10 {
                top = (y + z) - (1.0 - z * 0.005) * 2.2e+02;
                bottom = (1.0 - z * 0.005) * 283.0 + top;
                left = x - (1.0 - z * 0.005) * 153.0;
                right = (1.0 - z * 0.005) * 256.0 + left;
                sheet = 5;
            } else if substate < 0x1d {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 684.5 / sheet_h;
                v1 = 909.5 / sheet_h;
            }
            if substate < 6 {
                u0 = 149.5 / sheet_w;
                u1 = 308.5 / sheet_w;
            } else if substate < 10 {
                u0 = 308.5 / sheet_w;
                u1 = 467.5 / sheet_w;
            } else if substate < 0xc {
                u0 = 467.5 / sheet_w;
                u1 = 626.5 / sheet_w;
            } else if substate < 0xe {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u0 = 0.5 / sheet_w;
                u1 = 257.5 / sheet_w;
            } else if substate < 0xf {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u0 = 257.5 / sheet_w;
                u1 = 514.5 / sheet_w;
            } else if substate < 0x10 {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u0 = 514.5 / sheet_w;
                u1 = 771.5 / sheet_w;
            } else if substate < 0x1a {
                u0 = 626.5 / sheet_w;
                u1 = 785.5 / sheet_w;
            } else if substate < 0x1d {
                u0 = 785.5 / sheet_w;
                u1 = 944.5 / sheet_w;
            } else if substate < 0x20 {
                u0 = 0.5 / sheet_w;
                u1 = 159.5 / sheet_w;
            } else {
                u0 = 159.5 / sheet_w;
                u1 = 318.5 / sheet_w;
            }
        }
        120 | 122 => {
            left = x - (1.0 - z * 0.005) * (6e+01 - (substate * 10) as f32);
            top = (y + z) - (1.0 - z * 0.005) * ((substate * 0x1e) as f32 + 1.5e+02);
            right = (1.0 - z * 0.005) * (1.2e+02 - (substate * 0x14) as f32) + left;
            bottom = (1.0 - z * 0.005) * ((substate * 0x19) as f32 + 166.0) + top;
            u0 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 10;
        }
        121 => {
            left = 0.0;
            top = 0.0;
            right = 1.0;
            bottom = 1.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 1.5 / sheet_w;
            v1 = 1.5 / sheet_h;
            sheet = 10;
        }
        130 | 131 => {
            if (substate < 8) || (0xd < substate) {
                left = x - (1.0 - z * 0.005) * 78.5;
                top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
                right = (1.0 - z * 0.005) * 157.0 + left;
                bottom = (1.0 - z * 0.005) * 1.9e+02 + top;
            } else if substate < 0xe {
                left = x - (1.0 - z * 0.005) * 84.5;
                top = (y + z) - (1.0 - z * 0.005) * 193.0;
                right = (1.0 - z * 0.005) * 239.0 + left;
                bottom = (1.0 - z * 0.005) * 243.0 + top;
            }
            sheet = 5;
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 158.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 6 {
                u0 = 158.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 316.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 8 {
                u0 = 316.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 474.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 240.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 240.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 480.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 480.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 720.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 720.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u1 = 960.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 474.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 632.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 632.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 790.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 790.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u1 = 948.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x1b {
                u0 = 0.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u1 = 158.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else if substate < 0x1e {
                u0 = 158.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u1 = 316.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else {
                u0 = 316.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u1 = 474.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            }
        }
        140 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 165.0;
                bottom = top + 174.0;
                sheet = 4;
                v0 = 681.5 / sheet_h;
                v1 = 856.5 / sheet_h;
            } else {
                left = (x - 111.5) + 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 2;
                if substate < 0x12 {
                    v0 = 202.5 / sheet_h;
                    v1 = 462.5 / sheet_h;
                } else {
                    v0 = 462.5 / sheet_h;
                    v1 = 722.5 / sheet_h;
                }
            }
            if substate < 5 {
                u0 = 318.5 / sheet_w;
                u1 = 484.5 / sheet_w;
            } else if substate < 9 {
                u0 = 484.5 / sheet_w;
                u1 = 650.5 / sheet_w;
            } else if substate < 0xd {
                u0 = 650.5 / sheet_w;
                u1 = 816.5 / sheet_w;
            } else if substate < 0x10 {
                u0 = 816.5 / sheet_w;
                u1 = 982.5 / sheet_w;
            } else if substate < 0x11 {
                u0 = 476.5 / sheet_w;
                u1 = 700.5 / sheet_w;
            } else if substate < 0x12 {
                u0 = 700.5 / sheet_w;
                u1 = 924.5 / sheet_w;
            } else if substate < 0x15 {
                u0 = 0.5 / sheet_w;
                u1 = 224.5 / sheet_w;
            } else if substate < 0x1b {
                u0 = 224.5 / sheet_w;
                u1 = 448.5 / sheet_w;
            } else if substate < 0x21 {
                u0 = 448.5 / sheet_w;
                u1 = 672.5 / sheet_w;
            } else if 0x20 < substate {
                u0 = 672.5 / sheet_w;
                u1 = 896.5 / sheet_w;
            }
        }
        170 => {
            edge = (x - 69.5) + 12.0;
            left = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = (y + z) - 146.0;
            top = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = left + 139.0;
            right = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = top + 192.0;
            bottom = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            sheet = 10;
            u0 = 0.5 / sheet_w;
            v0 = 194.5 / sheet_h;
            u1 = 140.5 / sheet_w;
            v1 = 387.5 / sheet_h;
        }
        200 => {
            left = x - 61.0;
            top = (y + z) - 155.0;
            right = left + 122.0;
            bottom = top + 212.0;
            u0 = 0.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u1 = 123.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 3;
        }
        201 => {
            left = x - 61.0;
            top = (y + z) - 1.5e+02;
            right = left + 122.0;
            bottom = top + 212.0;
            u0 = 123.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u1 = 246.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 3;
        }
        202 => {
            left = x - 74.0;
            top = (y + z) - 1.6e+02;
            right = left + 148.0;
            bottom = top + 227.0;
            v1 = 456.5;
            v0 = 228.5;
            if substate < 0x31 {
                v1 = 228.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 0xc {
                u0 = 0.5 / sheet_w;
                u1 = 149.5 / sheet_w;
            } else if substate < 0x11 {
                u0 = 149.5 / sheet_w;
                u1 = 298.5 / sheet_w;
            } else if substate < 0x16 {
                u0 = 298.5 / sheet_w;
                u1 = 447.5 / sheet_w;
            } else if substate < 0x1b {
                u0 = 447.5 / sheet_w;
                u1 = 596.5 / sheet_w;
            } else if substate < 0x22 {
                u0 = 596.5 / sheet_w;
                u1 = 754.5 / sheet_w;
            } else if substate < 0x31 {
                u0 = 754.5 / sheet_w;
                u1 = 894.5 / sheet_w;
            } else if substate < 0x36 {
                u0 = 0.5 / sheet_w;
                u1 = 149.5 / sheet_w;
            } else if substate < 0x39 {
                u0 = 149.5 / sheet_w;
                u1 = 298.5 / sheet_w;
            } else if substate < 0x3b {
                u0 = 298.5 / sheet_w;
                u1 = 447.5 / sheet_w;
            } else if substate < 0x3d {
                u0 = 447.5 / sheet_w;
                u1 = 596.5 / sheet_w;
            } else if substate < 0x3f {
                u0 = 596.5 / sheet_w;
                u1 = 754.5 / sheet_w;
            } else {
                cycle = substate % 3;
                if cycle == 1 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u0 = 596.5 / sheet_w;
                    u1 = 754.5 / sheet_w;
                } else if cycle == 2 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u0 = 754.5 / sheet_w;
                    u1 = 894.5 / sheet_w;
                } else {
                    v0 = 456.5 / sheet_h;
                    v1 = 684.5 / sheet_h;
                    u0 = 0.5 / sheet_w;
                    u1 = 149.5 / sheet_w;
                }
            }
            sheet = 4;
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

/// Transcrit de `FUN_007d7410` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
    clippy::if_same_then_else,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    unused_assignments
)]
pub fn trail_p1(
    x: f32,
    y: f32,
    z: f32,
    substate: i32,
    state: i32,
    mut fade: f32,
    rng: &Rng,
    sheet_size: [f32; 2],
) -> Option<BodyFrame> {
    let jitter_x = f32::from(rng.next_u15() % 10);
    let jitter_y = f32::from(rng.next_u15() % 10);
    let [sheet_w, sheet_h] = sheet_size;
    let mut bottom: f32 = 0.0;
    let mut cycle: i32 = 0;
    let mut edge: f32 = 0.0;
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
            left = (x - 81.5) - 1e+01;
            top = (y + z) - 1.5e+02;
            right = left + 163.0;
            bottom = top + 192.0;
            cycle = substate % 0x6c;
            v1 = 386.5;
            v0 = 193.5;
            if cycle < 0x42 {
                v1 = 193.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if cycle < 10 {
                u1 = 0.5 / sheet_w;
                u0 = 164.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 164.5 / sheet_w;
                u0 = 328.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 328.5 / sheet_w;
                u0 = 492.5 / sheet_w;
            } else if cycle < 0x2a {
                u1 = 492.5 / sheet_w;
                u0 = 656.5 / sheet_w;
            } else if cycle < 0x36 {
                u1 = 656.5 / sheet_w;
                u0 = 820.5 / sheet_w;
            } else if cycle < 0x42 {
                u1 = 820.5 / sheet_w;
                u0 = 984.5 / sheet_w;
            } else if cycle < 0x4e {
                u1 = 0.5 / sheet_w;
                u0 = 164.5 / sheet_w;
            } else if cycle < 0x58 {
                u1 = 164.5 / sheet_w;
                u0 = 328.5 / sheet_w;
            } else if cycle < 0x62 {
                u1 = 328.5 / sheet_w;
                u0 = 492.5 / sheet_w;
            } else {
                u1 = 492.5 / sheet_w;
                u0 = 656.5 / sheet_w;
            }
            sheet = 20;
        }
        1 => {
            left = (x - 71.5) - 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 0.5 / sheet_w;
                u0 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 144.5 / sheet_w;
                u0 = 288.5 / sheet_w;
            } else {
                u1 = 288.5 / sheet_w;
                u0 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 20;
        }
        2 => {
            left = (x - 71.5) + 1e+01;
            top = (y + z) - 115.0;
            right = left + 143.0;
            bottom = top + 135.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 0.5 / sheet_w;
                u1 = 144.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 144.5 / sheet_w;
                u1 = 288.5 / sheet_w;
            } else {
                u0 = 288.5 / sheet_w;
                u1 = 432.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 522.5 / sheet_h;
            sheet = 20;
        }
        3 => {
            left = x - 71.0;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 192.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 0.5 / sheet_w;
                u0 = 143.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 143.5 / sheet_w;
                u0 = 286.5 / sheet_w;
            } else {
                u1 = 286.5 / sheet_w;
                u0 = 429.5 / sheet_w;
            }
            v0 = 522.5 / sheet_h;
            v1 = 715.5 / sheet_h;
            sheet = 20;
        }
        4 => {
            left = (x - 70.5) - 1e+01;
            top = (y + z) - 1e+02;
            right = left + 141.0;
            bottom = top + 155.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 432.5 / sheet_w;
                u0 = 574.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 574.5 / sheet_w;
                u0 = 716.5 / sheet_w;
            } else {
                u1 = 716.5 / sheet_w;
                u0 = 858.5 / sheet_w;
            }
            v0 = 386.5 / sheet_h;
            v1 = 542.5 / sheet_h;
            sheet = 20;
        }
        5 => {
            left = (x - 72.5) - 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u1 = 429.5 / sheet_w;
                u0 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u1 = 575.5 / sheet_w;
                u0 = 721.5 / sheet_w;
            } else {
                u1 = 721.5 / sheet_w;
                u0 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 20;
        }
        6 => {
            left = (x - 72.5) + 1e+01;
            top = (y + z) - 125.0;
            right = left + 145.0;
            bottom = top + 182.0;
            cycle = substate % 6;
            if cycle < 2 {
                u0 = 429.5 / sheet_w;
                u1 = 575.5 / sheet_w;
            } else if cycle < 4 {
                u0 = 575.5 / sheet_w;
                u1 = 721.5 / sheet_w;
            } else {
                u0 = 721.5 / sheet_w;
                u1 = 867.5 / sheet_w;
            }
            v0 = 542.5 / sheet_h;
            v1 = 725.5 / sheet_h;
            sheet = 20;
        }
        7 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u0 = 1001.5 / sheet_w;
            u1 = 867.5 / sheet_w;
            sheet = 20;
        }
        8 => {
            left = x - 66.5;
            top = (y + z) - 1e+02;
            right = left + 133.0;
            bottom = top + 144.0;
            cycle = substate % 6;
            if cycle < 2 {
                v0 = 193.5 / sheet_h;
                v1 = 338.5 / sheet_h;
            } else if cycle < 4 {
                v0 = 338.5 / sheet_h;
                v1 = 483.5 / sheet_h;
            } else {
                v0 = 483.5 / sheet_h;
                v1 = 628.5 / sheet_h;
            }
            u0 = 867.5 / sheet_w;
            u1 = 1001.5 / sheet_w;
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 91.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u1 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u0 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 64.5;
            top = (y + z) - 135.0;
            right = left + 129.0;
            bottom = top + 171.0;
            u1 = 656.5 / sheet_w;
            v0 = 193.5 / sheet_h;
            u0 = 786.5 / sheet_w;
            v1 = 365.5 / sheet_h;
            sheet = 20;
        }
        11 | 14 | 15 | 172 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 579.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 727.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 20;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u0 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 73.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 147.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 727.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 875.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 875.5 / sheet_w;
                v0 = 725.5 / sheet_h;
                u1 = 1023.5 / sheet_w;
                v1 = 895.5 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 71.5;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 163.0 + left;
            bottom = (1.0 - z * 0.005) * 169.0 + top;
            u0 = 415.5 / sheet_w;
            v0 = 725.5 / sheet_h;
            u1 = 579.5 / sheet_w;
            v1 = 895.5 / sheet_h;
            sheet = 20;
        }
        21 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        22 => {
            sheet = 21;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        23 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 219.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 438.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        24 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 438.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        25 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        26 => {
            sheet = 21;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 876.5 / sheet_w;
                v1 = 217.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        27 => {
            sheet = 21;
            left = (x - 109.0) - 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u1 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u1 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u0 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u1 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        28 => {
            sheet = 21;
            left = (x - 109.0) + 15.0;
            top = (y + z) - 1.3e+02;
            right = left + 218.0;
            bottom = top + 216.0;
            if substate < 2 {
                left = x - 64.5;
                top = (y + z) - 135.0;
                right = left + 129.0;
                bottom = top + 171.0;
                u1 = 656.5 / sheet_w;
                v0 = 193.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 365.5 / sheet_h;
                sheet = 20;
            } else if substate < 10 {
                u0 = 0.5 / sheet_w;
                v0 = 217.5 / sheet_h;
                u1 = 219.5 / sheet_w;
                v1 = 434.5 / sheet_h;
            } else if 9 < substate {
                sheet = 20;
                left = x - 94.5;
                top = (y + z) - 8e+01;
                right = left + 189.0;
                bottom = top + 133.0;
                if substate < 0xd {
                    u0 = 0.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else if substate < 0x10 {
                    u0 = 190.5 / sheet_w;
                    v0 = 715.5 / sheet_h;
                    u1 = 380.5 / sheet_w;
                    v1 = 849.5 / sheet_h;
                } else {
                    u0 = 0.5 / sheet_w;
                    v0 = 849.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 983.5 / sheet_h;
                }
            }
        }
        30 => {
            left = ((x - 99.5) - jitter_x) + 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u0 = 219.5 / sheet_w;
            u1 = 419.5 / sheet_w;
            sheet = 21;
        }
        31 => {
            left = ((x - 99.5) - jitter_x) - 2e+01;
            top = ((y + z) - 1.6e+02) - jitter_y;
            right = left + 199.0;
            bottom = top + 186.0;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u1 = 219.5 / sheet_w;
            u0 = 419.5 / sheet_w;
            sheet = 21;
        }
        32 => {
            left = ((x - 61.0) - jitter_x) - 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 21;
            u1 = 712.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u0 = 835.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        33 => {
            left = ((x - 61.0) - jitter_x) - 1e+01;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 122.0;
            bottom = top + 155.0;
            sheet = 21;
            u1 = 835.5 / sheet_w;
            v0 = 802.5 / sheet_h;
            u0 = 958.5 / sheet_w;
            v1 = 958.5 / sheet_h;
        }
        39 | 41 | 111 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 153.0;
                bottom = top + 154.0;
                sheet = 30;
            } else {
                left = (x - 111.5) - 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 22;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 154.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 9 {
                u1 = 154.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 308.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 308.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 462.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 462.5 / sheet_w;
                v0 = 387.5 / sheet_h;
                u0 = 616.5 / sheet_w;
                v1 = 542.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 476.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 700.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 700.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 924.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 224.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x1b {
                u1 = 224.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 448.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 448.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 672.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 896.5 / sheet_w;
                v1 = 722.5 / sheet_h;
            }
        }
        40 | 70 | 110 | 150 | 171 => {
            if substate < 0xb {
                left = (x - 69.5) - 12.0;
                top = (y + z) - 146.0;
                right = left + 139.0;
                bottom = top + 192.0;
                sheet = 30;
            } else {
                left = (x - 119.0) - 55.0;
                top = (y + z) - 1.6e+02;
                right = left + 238.0;
                bottom = top + 201.0;
                sheet = 22;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 140.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 7 {
                u1 = 140.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 280.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 9 {
                u1 = 280.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 420.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 420.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 560.5 / sheet_w;
                v1 = 387.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 239.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 239.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 478.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 478.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 717.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 717.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 956.5 / sheet_w;
                v1 = 202.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 0.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 239.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            } else if 0x14 < substate {
                u1 = 239.5 / sheet_w;
                v0 = 202.5 / sheet_h;
                u0 = 478.5 / sheet_w;
                v1 = 404.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 67.5) - 5.0;
                top = (y + z) - 144.0;
                right = left + 135.0;
                bottom = top + 181.0;
                sheet = 30;
            } else {
                left = (x - 104.0) - 1e+01;
                top = (y + z) - 2e+02;
                right = left + 208.0;
                bottom = top + 252.0;
                sheet = 22;
            }
            if substate < 6 {
                u1 = 616.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 752.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 10 {
                u1 = 752.5 / sheet_w;
                v0 = 194.5 / sheet_h;
                u0 = 888.5 / sheet_w;
                v1 = 376.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 616.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u0 = 752.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 752.5 / sheet_w;
                v0 = 376.5 / sheet_h;
                u0 = 888.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 209.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 209.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 418.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 418.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 627.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 627.5 / sheet_w;
                v0 = 722.5 / sheet_h;
                u0 = 836.5 / sheet_w;
                v1 = 975.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 209.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 23;
            } else if 0x20 < substate {
                u1 = 209.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 418.5 / sheet_w;
                v1 = 253.5 / sheet_h;
                sheet = 23;
            }
        }
        43 => {
            if substate < 0x10 {
                left = (x - 87.0) - 5.0;
                top = (y + z) - 151.0;
                right = left + 174.0;
                bottom = top + 199.0;
                sheet = 30;
            } else {
                left = (x - 112.0) - 2e+01;
                top = (y + z) - 1.4e+02;
                right = left + 224.0;
                bottom = top + 175.0;
                sheet = 23;
            }
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 175.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 9 {
                u1 = 175.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 350.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 350.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 525.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 525.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 700.5 / sheet_w;
                v1 = 758.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 643.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 643.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 868.5 / sheet_w;
                v1 = 176.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 0.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 225.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 225.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 450.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 450.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 675.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 675.5 / sheet_w;
                v0 = 253.5 / sheet_h;
                u0 = 900.5 / sheet_w;
                v1 = 429.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 123 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 81.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
                right = (1.0 - z * 0.005) * 142.0 + left;
                bottom = (1.0 - z * 0.005) * 1.7e+02 + top;
                sheet = 30;
            } else {
                left = x - (1.0 - z * 0.005) * 129.0;
                top = (y + z) - (1.0 - z * 0.005) * 1.3e+02;
                right = (1.0 - z * 0.005) * 218.0 + left;
                bottom = (1.0 - z * 0.005) * 176.0 + top;
                sheet = 23;
            }
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 143.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 7 {
                u1 = 143.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 286.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 10 {
                u1 = 286.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 429.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 429.5 / sheet_w;
                v0 = 758.5 / sheet_h;
                u0 = 572.5 / sheet_w;
                v1 = 929.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 0.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 219.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 438.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 438.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x13 {
                u1 = 657.5 / sheet_w;
                v0 = 429.5 / sheet_h;
                u0 = 876.5 / sheet_w;
                v1 = 606.5 / sheet_h;
            } else if substate < 0x17 {
                u1 = 0.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u0 = 219.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            } else if 0x16 < substate {
                u1 = 219.5 / sheet_w;
                v0 = 606.5 / sheet_h;
                u0 = 438.5 / sheet_w;
                v1 = 783.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 76.0;
            top = (y + z) - 115.0;
            right = left + 152.0;
            bottom = top + 137.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 153.5 / sheet_w;
            v1 = 138.5 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = (x - 88.5) - 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v1 = 1013.5;
            v0 = 802.5;
            if substate < 9 {
                v1 = 802.5;
                v0 = 591.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                u0 = 178.5 / sheet_w;
            } else if substate < 6 {
                u1 = 178.5 / sheet_w;
                u0 = 356.5 / sheet_w;
            } else if substate < 7 {
                u1 = 356.5 / sheet_w;
                u0 = 534.5 / sheet_w;
            } else if substate < 8 {
                u1 = 534.5 / sheet_w;
                u0 = 712.5 / sheet_w;
            } else if substate < 9 {
                u1 = 712.5 / sheet_w;
                u0 = 890.5 / sheet_w;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                u0 = 178.5 / sheet_w;
            } else if substate < 0x12 {
                u1 = 178.5 / sheet_w;
                u0 = 356.5 / sheet_w;
            } else if substate < 0x17 {
                u1 = 356.5 / sheet_w;
                u0 = 534.5 / sheet_w;
            } else if 0x16 < substate {
                u1 = 534.5 / sheet_w;
                u0 = 712.5 / sheet_w;
            }
            sheet = 21;
        }
        51 => {
            left = x - 62.0;
            top = (y + z) - 1.5e+02;
            right = left + 124.0;
            bottom = top + 193.0;
            sheet = 30;
            cycle = substate % 0x2d;
            v0 = 0.5 / sheet_h;
            v1 = 194.5 / sheet_h;
            if (cycle < 5) || (0x27 < cycle) {
                u1 = 153.5 / sheet_w;
                u0 = 278.5 / sheet_w;
            } else if (cycle < 10) || (0x22 < cycle) {
                u1 = 278.5 / sheet_w;
                u0 = 403.5 / sheet_w;
            } else if (cycle < 0xf) || (0x1d < cycle) {
                u1 = 403.5 / sheet_w;
                u0 = 528.5 / sheet_w;
            } else if (cycle < 0x14) || (0x18 < cycle) {
                u1 = 528.5 / sheet_w;
                u0 = 653.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 653.5 / sheet_w;
                u0 = 778.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 88.5) - 13.0;
            top = (y + z) - 168.0;
            right = left + 177.0;
            bottom = top + 2.1e+02;
            v0 = 802.5 / sheet_h;
            v1 = 1013.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 178.5 / sheet_w;
            sheet = 21;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.5e+02;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 166.0 + top;
            u1 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 102.5;
            top = (y + z) - 8e+01;
            right = left + 205.0;
            bottom = top + 138.0;
            sheet = 30;
            if substate < 6 {
                v0 = 558.5 / sheet_h;
                v1 = 698.5 / sheet_h;
            } else if substate < 0xc {
                v0 = 698.5 / sheet_h;
                v1 = 837.5 / sheet_h;
            } else {
                v0 = 837.5 / sheet_h;
                v1 = 976.5 / sheet_h;
            }
            u0 = 946.5 / sheet_w;
            u1 = 739.5 / sheet_w;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v1 = 591.5;
            v0 = 404.5;
            if substate < 0x11 {
                v1 = 404.5;
                v0 = 217.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 4 {
                u1 = 219.5 / sheet_w;
                u0 = 419.5 / sheet_w;
            } else if substate < 7 {
                u1 = 419.5 / sheet_w;
                u0 = 619.5 / sheet_w;
            } else if substate < 0xc {
                u1 = 619.5 / sheet_w;
                u0 = 819.5 / sheet_w;
            } else if substate < 0x11 {
                u1 = 819.5 / sheet_w;
                u0 = 1019.5 / sheet_w;
            } else if substate < 0x16 {
                u1 = 219.5 / sheet_w;
                u0 = 419.5 / sheet_w;
            } else {
                u1 = 419.5 / sheet_w;
                u0 = 619.5 / sheet_w;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 99.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 3 {
                u1 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate == 3 {
                u1 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 7 {
                u1 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 819.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 1019.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            } else if 10 < substate {
                u1 = 619.5 / sheet_w;
                v0 = 404.5 / sheet_h;
                u0 = 819.5 / sheet_w;
                v1 = 531.5 / sheet_h;
            }
            sheet = 21;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 99.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.6e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 199.0 + left;
            bottom = (1.0 - z * 0.005) * 186.0 + top;
            v0 = 217.5 / sheet_h;
            v1 = 404.5 / sheet_h;
            u1 = 219.5 / sheet_w;
            u0 = 419.5 / sheet_w;
            sheet = 21;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        100 | 160 => {
            left = x - (1.0 - z * 0.005) * 79.0;
            right = (1.0 - z * 0.005) * 158.0 + left;
            sheet = 24;
            if substate < 0xc {
                top = (y + z) - (1.0 - z * 0.005) * 1.7e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else if substate < 0x10 {
                top = (y + z) - (1.0 - z * 0.005) * 2.2e+02;
                bottom = (1.0 - z * 0.005) * 283.0 + top;
                left = x - (1.0 - z * 0.005) * 153.0;
                right = (1.0 - z * 0.005) * 256.0 + left;
                sheet = 25;
            } else if substate < 0x1d {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 455.5 / sheet_h;
                v1 = 680.5 / sheet_h;
            } else {
                top = (y + z) - (1.0 - z * 0.005) * 1.9e+02;
                bottom = (1.0 - z * 0.005) * 224.0 + top;
                v0 = 684.5 / sheet_h;
                v1 = 909.5 / sheet_h;
            }
            if substate < 6 {
                u1 = 149.5 / sheet_w;
                u0 = 308.5 / sheet_w;
            } else if substate < 10 {
                u1 = 308.5 / sheet_w;
                u0 = 467.5 / sheet_w;
            } else if substate < 0xc {
                u1 = 467.5 / sheet_w;
                u0 = 626.5 / sheet_w;
            } else if substate < 0xe {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u1 = 0.5 / sheet_w;
                u0 = 257.5 / sheet_w;
            } else if substate < 0xf {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u1 = 257.5 / sheet_w;
                u0 = 514.5 / sheet_w;
            } else if substate < 0x10 {
                v0 = 0.5 / sheet_h;
                v1 = 284.5 / sheet_h;
                u1 = 514.5 / sheet_w;
                u0 = 771.5 / sheet_w;
            } else if substate < 0x1a {
                u1 = 626.5 / sheet_w;
                u0 = 785.5 / sheet_w;
            } else if substate < 0x1d {
                u1 = 785.5 / sheet_w;
                u0 = 944.5 / sheet_w;
            } else if substate < 0x20 {
                u1 = 0.5 / sheet_w;
                u0 = 159.5 / sheet_w;
            } else {
                u1 = 159.5 / sheet_w;
                u0 = 318.5 / sheet_w;
            }
        }
        120 | 122 => {
            left = x - (1.0 - z * 0.005) * (6e+01 - (substate * 10) as f32);
            top = (y + z) - (1.0 - z * 0.005) * ((substate * 0x1e) as f32 + 1.5e+02);
            right = (1.0 - z * 0.005) * (1.2e+02 - (substate * 0x14) as f32) + left;
            bottom = (1.0 - z * 0.005) * ((substate * 0x19) as f32 + 166.0) + top;
            u1 = 778.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 899.5 / sheet_w;
            v1 = 167.5 / sheet_h;
            sheet = 30;
        }
        121 => {
            left = 0.0;
            top = 0.0;
            right = 1.0;
            bottom = 1.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 1.5 / sheet_w;
            v1 = 1.5 / sheet_h;
            sheet = 30;
        }
        130 | 131 => {
            if (substate < 8) || (0xd < substate) {
                left = x - (1.0 - z * 0.005) * 78.5;
                top = (y + z) - (1.0 - z * 0.005) * 1.6e+02;
                right = (1.0 - z * 0.005) * 157.0 + left;
                bottom = (1.0 - z * 0.005) * 1.9e+02 + top;
            } else if substate < 0xe {
                left = x - (1.0 - z * 0.005) * 84.5;
                top = (y + z) - (1.0 - z * 0.005) * 193.0;
                right = (1.0 - z * 0.005) * 239.0 + left;
                bottom = (1.0 - z * 0.005) * 243.0 + top;
            }
            sheet = 25;
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 158.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 6 {
                u1 = 158.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 316.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 8 {
                u1 = 316.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 474.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 10 {
                u1 = 0.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 240.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 240.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 480.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 480.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 720.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 720.5 / sheet_w;
                v0 = 666.5 / sheet_h;
                u0 = 960.5 / sheet_w;
                v1 = 910.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 474.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 632.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 632.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 790.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 790.5 / sheet_w;
                v0 = 284.5 / sheet_h;
                u0 = 948.5 / sheet_w;
                v1 = 475.5 / sheet_h;
            } else if substate < 0x1b {
                u1 = 0.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u0 = 158.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else if substate < 0x1e {
                u1 = 158.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u0 = 316.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            } else {
                u1 = 316.5 / sheet_w;
                v0 = 475.5 / sheet_h;
                u0 = 474.5 / sheet_w;
                v1 = 666.5 / sheet_h;
            }
        }
        140 => {
            if substate < 0x10 {
                left = x - 76.5;
                top = (y + z) - 124.0;
                right = left + 165.0;
                bottom = top + 174.0;
                sheet = 24;
                v0 = 681.5 / sheet_h;
                v1 = 856.5 / sheet_h;
            } else {
                left = (x - 111.5) - 56.0;
                top = (y + z) - 205.0;
                right = left + 223.0;
                bottom = top + 259.0;
                sheet = 22;
                if substate < 0x12 {
                    v0 = 202.5 / sheet_h;
                    v1 = 462.5 / sheet_h;
                } else {
                    v0 = 462.5 / sheet_h;
                    v1 = 722.5 / sheet_h;
                }
            }
            if substate < 5 {
                u1 = 318.5 / sheet_w;
                u0 = 484.5 / sheet_w;
            } else if substate < 9 {
                u1 = 484.5 / sheet_w;
                u0 = 650.5 / sheet_w;
            } else if substate < 0xd {
                u1 = 650.5 / sheet_w;
                u0 = 816.5 / sheet_w;
            } else if substate < 0x10 {
                u1 = 816.5 / sheet_w;
                u0 = 982.5 / sheet_w;
            } else if substate < 0x11 {
                u1 = 476.5 / sheet_w;
                u0 = 700.5 / sheet_w;
            } else if substate < 0x12 {
                u1 = 700.5 / sheet_w;
                u0 = 924.5 / sheet_w;
            } else if substate < 0x15 {
                u1 = 0.5 / sheet_w;
                u0 = 224.5 / sheet_w;
            } else if substate < 0x1b {
                u1 = 224.5 / sheet_w;
                u0 = 448.5 / sheet_w;
            } else if substate < 0x21 {
                u1 = 448.5 / sheet_w;
                u0 = 672.5 / sheet_w;
            } else if 0x20 < substate {
                u1 = 672.5 / sheet_w;
                u0 = 896.5 / sheet_w;
            }
        }
        170 => {
            edge = (x - 69.5) - 12.0;
            left = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = (y + z) - 146.0;
            top = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = left + 139.0;
            right = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            edge = top + 192.0;
            bottom = (f32::from(rng.next_u15() % 10) + edge) - 5.0;
            sheet = 30;
            u1 = 0.5 / sheet_w;
            v0 = 194.5 / sheet_h;
            u0 = 140.5 / sheet_w;
            v1 = 387.5 / sheet_h;
        }
        200 => {
            left = x - 61.0;
            top = (y + z) - 155.0;
            right = left + 122.0;
            bottom = top + 212.0;
            u1 = 0.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u0 = 123.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 23;
        }
        201 => {
            left = x - 61.0;
            top = (y + z) - 1.5e+02;
            right = left + 122.0;
            bottom = top + 212.0;
            u1 = 123.5 / sheet_w;
            v0 = 783.5 / sheet_h;
            u0 = 246.5 / sheet_w;
            v1 = 996.5 / sheet_h;
            sheet = 23;
        }
        202 => {
            left = x - 74.0;
            top = (y + z) - 1.6e+02;
            right = left + 148.0;
            bottom = top + 227.0;
            v1 = 456.5;
            v0 = 228.5;
            if substate < 0x31 {
                v1 = 228.5;
                v0 = 0.5;
            }
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            if substate < 0xc {
                u1 = 0.5 / sheet_w;
                u0 = 149.5 / sheet_w;
            } else if substate < 0x11 {
                u1 = 149.5 / sheet_w;
                u0 = 298.5 / sheet_w;
            } else if substate < 0x16 {
                u1 = 298.5 / sheet_w;
                u0 = 447.5 / sheet_w;
            } else if substate < 0x1b {
                u1 = 447.5 / sheet_w;
                u0 = 596.5 / sheet_w;
            } else if substate < 0x22 {
                u1 = 596.5 / sheet_w;
                u0 = 754.5 / sheet_w;
            } else if substate < 0x31 {
                u1 = 754.5 / sheet_w;
                u0 = 894.5 / sheet_w;
            } else if substate < 0x36 {
                u1 = 0.5 / sheet_w;
                u0 = 149.5 / sheet_w;
            } else if substate < 0x39 {
                u1 = 149.5 / sheet_w;
                u0 = 298.5 / sheet_w;
            } else if substate < 0x3b {
                u1 = 298.5 / sheet_w;
                u0 = 447.5 / sheet_w;
            } else if substate < 0x3d {
                u1 = 447.5 / sheet_w;
                u0 = 596.5 / sheet_w;
            } else if substate < 0x3f {
                u1 = 596.5 / sheet_w;
                u0 = 754.5 / sheet_w;
            } else {
                cycle = substate % 3;
                if cycle == 1 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u1 = 596.5 / sheet_w;
                    u0 = 754.5 / sheet_w;
                } else if cycle == 2 {
                    v0 = 228.5 / sheet_h;
                    v1 = 456.5 / sheet_h;
                    u1 = 754.5 / sheet_w;
                    u0 = 894.5 / sheet_w;
                } else {
                    v0 = 456.5 / sheet_h;
                    v1 = 684.5 / sheet_h;
                    u1 = 0.5 / sheet_w;
                    u0 = 149.5 / sheet_w;
                }
            }
            sheet = 24;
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
