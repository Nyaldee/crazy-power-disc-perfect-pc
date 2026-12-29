//! Le corps de la sorte 8 : `FUN_00767ab0` (joueur 0), `FUN_00772040`
//! (joueur 1), et sa traînée, `FUN_0076d020` et `FUN_007775b0`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 8.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_0040a170`, `FUN_0040a1e0`) :
/// ses feuilles `A`.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0..=3 => "A_00.ghp",
        10 => "A_10.ghp",
        0x0f => "CUT_IN_A.ghp",
        0x14..=0x17 => "A_00_2.ghp",
        0x1e => "A_10_2.ghp",
        0x23 => "CUT_IN_A_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_00767ab0` par `Tools/gen_body_sprites.py`.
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
            left = x - 18.5;
            top = (y + z) - 83.0;
            right = left + 37.0;
            bottom = top + 91.0;
            cycle = substate % 0x38;
            if substate % 0xe0 < 0xa8 {
                if cycle < 8 {
                    u0 = 0.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 38.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x10 {
                    u0 = 38.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 76.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x18 {
                    u0 = 76.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 114.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x20 {
                    u0 = 114.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 152.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x28 {
                    u0 = 152.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x30 {
                    u0 = 190.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 228.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if 0x2f < cycle {
                    u0 = 228.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 266.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                }
            } else if cycle < 8 {
                u0 = 266.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 304.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 304.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 342.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x18 {
                u0 = 342.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 380.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x20 {
                u0 = 380.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 418.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 456.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x30 {
                u0 = 456.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 494.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if 0x2f < cycle {
                u0 = 494.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 532.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 75.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 75.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 24.0;
            right = left + 48.0;
            bottom = top + 91.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 49.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 49.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 98.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 98.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 147.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 147.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 196.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 196.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 245.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 245.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 294.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x23 {
                u0 = 294.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 343.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 343.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 392.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 392.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 441.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x32 {
                u0 = 441.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 490.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x37 {
                u0 = 490.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 539.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if 0x36 < cycle {
                u0 = 539.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 588.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = ((y + z) - 6e+01) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 6e+01) - ((10 - cycle / 3) as f32);
            }
            left = x - 20.5;
            right = left + 41.0;
            bottom = top + 65.0;
            if cycle < 5 {
                u0 = 532.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 574.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 616.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 616.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 658.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 658.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 700.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 700.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 742.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 742.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 784.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u0 = 708.5 / sheet_w;
                u1 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u0 = 749.5 / sheet_w;
                u1 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u0 = 790.5 / sheet_w;
                u1 = 831.5 / sheet_w;
            } else {
                u0 = 831.5 / sheet_w;
                u1 = 872.5 / sheet_w;
            }
            sheet = 0;
        }
        10 => {
            left = x - 20.5;
            top = (y + z) - 72.0;
            right = left + 41.0;
            bottom = top + 83.0;
            u0 = 784.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 826.5 / sheet_w;
            v1 = 84.5 / sheet_h;
            sheet = 0;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 25.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 51.0 + left;
            bottom = (1.0 - z * 0.005) * 88.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 826.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 878.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 0;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u1 = 708.5 / sheet_w;
                u0 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u1 = 749.5 / sheet_w;
                u0 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u1 = 790.5 / sheet_w;
                u0 = 831.5 / sheet_w;
            } else {
                u1 = 831.5 / sheet_w;
                u0 = 872.5 / sheet_w;
            }
            sheet = 0;
        }
        21 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        22 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        23 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 652.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 716.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        24 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 716.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 780.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        25 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        26 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        27 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        28 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        30 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 86.5 / sheet_w;
            sheet = 0;
        }
        31 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 86.5 / sheet_w;
            sheet = 0;
        }
        32 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 0;
            u0 = 786.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 837.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        33 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 0;
            u0 = 837.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 888.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 33.0) - 1e+01;
                top = (y + z) - 75.0;
                right = left + 66.0;
                bottom = top + 86.0;
                sheet = 10;
            } else {
                left = (x - 52.5) + 5.0;
                top = (y + z) - 1e+02;
                right = left + 105.0;
                bottom = top + 111.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 256.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 323.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 9 {
                u0 = 323.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 390.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 390.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 457.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 457.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 524.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x19 {
                u0 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        40 | 70 | 140 => {
            if substate < 0xb {
                left = (x - 31.5) - 3.0;
                top = (y + z) - 79.0;
                right = left + 63.0;
                bottom = top + 89.0;
                sheet = 10;
            } else {
                left = (x - 64.5) + 6.0;
                top = (y + z) - 86.0;
                right = left + 127.0;
                bottom = top + 94.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 64.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 7 {
                u0 = 64.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 128.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 9 {
                u0 = 124.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 188.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 188.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 252.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 128.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 128.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 256.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 256.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 384.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 384.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 512.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 512.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 640.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if 0x14 < substate {
                u0 = 640.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 768.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 44.0;
                top = (y + z) - 8e+01;
                right = left + 88.0;
                bottom = top + 92.0;
                sheet = 10;
            } else {
                left = (x - 4e+01) + 14.0;
                top = (y + z) - 85.0;
                right = left + 8e+01;
                bottom = top + 93.0;
                sheet = 0;
            }
            if substate < 6 {
                u0 = 524.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 613.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 10 {
                u0 = 613.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 702.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 702.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 791.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 791.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 880.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 81.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 81.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 162.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 162.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 243.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 243.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 324.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 324.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 405.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 405.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 486.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 486.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 567.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            }
        }
        43 | 100 => {
            if substate < 0x10 {
                left = x - 43.0;
                top = (y + z) - 8e+01;
                right = left + 86.0;
                bottom = top + 9e+01;
                sheet = 10;
            } else {
                left = x - 54.0;
                top = (y + z) - 8e+01;
                right = left + 108.0;
                bottom = top + 92.0;
                sheet = 0;
            }
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 87.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 9 {
                u0 = 87.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 174.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 174.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 261.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 261.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 348.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 109.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 109.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 218.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 218.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 327.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 327.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 436.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 436.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 545.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 545.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 654.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 654.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 763.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 32.5;
                top = (y + z) - (1.0 - z * 0.005) * 8e+01;
                right = (1.0 - z * 0.005) * 65.0 + left;
                bottom = (1.0 - z * 0.005) * 91.0 + top;
                sheet = 10;
            } else {
                left = x - (1.0 - z * 0.005) * 6e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 1;
            }
            if substate < 4 {
                u0 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 7 {
                u0 = 414.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 480.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 10 {
                u0 = 480.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 546.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x17 {
                u0 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x16 < substate {
                u0 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 32.0;
            top = (y + z) - 7e+01;
            right = left + 64.0;
            bottom = top + 81.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 65.5 / sheet_w;
            v1 = 82.5 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = (x - 26.0) - 4.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            if substate < 3 {
                u0 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 925.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 978.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if 0xc < substate {
                u0 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = (x - 24.0) - 6.0;
            top = (y + z) - 8e+01;
            right = left + 48.0;
            bottom = top + 89.0;
            sheet = 10;
            cycle = substate % 0x1e;
            v0 = 0.5 / sheet_h;
            v1 = 90.5 / sheet_h;
            if substate % 0x3c < 0x1e {
                if cycle < 5 {
                    u0 = 65.5 / sheet_w;
                    u1 = 114.5 / sheet_w;
                } else if cycle < 10 {
                    u0 = 114.5 / sheet_w;
                    u1 = 163.5 / sheet_w;
                } else if cycle < 0xf {
                    u0 = 163.5 / sheet_w;
                    u1 = 212.5 / sheet_w;
                } else if cycle < 0x14 {
                    u0 = 212.5 / sheet_w;
                    u1 = 261.5 / sheet_w;
                } else if cycle < 0x19 {
                    u0 = 261.5 / sheet_w;
                    u1 = 310.5 / sheet_w;
                } else if 0x18 < cycle {
                    u0 = 261.5 / sheet_w;
                    u1 = 310.5 / sheet_w;
                }
            } else if cycle < 5 {
                u0 = 310.5 / sheet_w;
                u1 = 359.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 359.5 / sheet_w;
                u1 = 408.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 408.5 / sheet_w;
                u1 = 457.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 457.5 / sheet_w;
                u1 = 506.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 506.5 / sheet_w;
                u1 = 555.5 / sheet_w;
            } else if 0x18 < cycle {
                u0 = 555.5 / sheet_w;
                u1 = 604.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 26.0) - 5.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            u0 = 925.5 / sheet_w;
            v0 = 92.5 / sheet_h;
            u1 = 978.5 / sheet_w;
            v1 = 182.5 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 33.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 66.0 + left;
            bottom = (1.0 - z * 0.005) * 92.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u0 = 751.5 / sheet_w;
                u1 = 818.5 / sheet_w;
            } else if cycle == 2 {
                u0 = 818.5 / sheet_w;
                u1 = 885.5 / sheet_w;
            } else {
                u0 = 885.5 / sheet_w;
                u1 = 952.5 / sheet_w;
            }
            v0 = 0.5 / sheet_h;
            v1 = 93.5 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 31.0;
            top = (y + z) - 7e+01;
            right = left + 62.0;
            bottom = top + 79.0;
            sheet = 10;
            if substate < 9 {
                u0 = 799.5 / sheet_w;
                u1 = 863.5 / sheet_w;
            } else if substate < 0xf {
                u0 = 863.5 / sheet_w;
                u1 = 926.5 / sheet_w;
            } else {
                u0 = 926.5 / sheet_w;
                u1 = 989.5 / sheet_w;
            }
            v0 = 186.5 / sheet_h;
            v1 = 267.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 42.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                u1 = 86.5 / sheet_w;
            } else if substate < 7 {
                u0 = 86.5 / sheet_w;
                u1 = 172.5 / sheet_w;
            } else if substate < 0xd {
                u0 = 172.5 / sheet_w;
                u1 = 258.5 / sheet_w;
            } else if substate < 0x13 {
                u0 = 258.5 / sheet_w;
                u1 = 344.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u0 = 344.5 / sheet_w;
                    u1 = 430.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u0 = 430.5 / sheet_w;
                    u1 = 516.5 / sheet_w;
                } else {
                    u0 = 516.5 / sheet_w;
                    u1 = 602.5 / sheet_w;
                }
            }
            sheet = 0;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 45.5;
            top = (y + z) - (1.0 - z * 0.005) * 34.0;
            right = (1.0 - z * 0.005) * 91.0 + left;
            bottom = (1.0 - z * 0.005) * 49.0 + top;
            if substate < 3 {
                u0 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate == 3 {
                u0 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 7 {
                u0 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if 10 < substate {
                u0 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            }
            sheet = 0;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 42.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 88.0) - jitter_y;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 86.5 / sheet_w;
            sheet = 0;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        110 => {
            left = (x - 22.0) + 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            u0 = 787.5;
            u1 = 832.5;
            if substate < 3 {
                u0 = 742.5;
                u1 = 787.5;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 0;
        }
        111 => {
            left = (x - 22.0) + 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            cycle = substate % 0xc;
            if cycle < 3 {
                u0 = 832.5 / sheet_w;
                u1 = 877.5 / sheet_w;
            } else if cycle < 6 {
                u0 = 877.5 / sheet_w;
                u1 = 922.5 / sheet_w;
            } else if cycle < 9 {
                u0 = 922.5 / sheet_w;
                u1 = 967.5 / sheet_w;
            } else {
                u0 = 967.5 / sheet_w;
                u1 = 1012.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 0;
        }
        112 => {
            left = (x - 22.0) + 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            sheet = 0;
            if substate < 2 {
                u0 = 832.5 / sheet_w;
                u1 = 877.5 / sheet_w;
            } else if substate < 4 {
                u0 = 877.5 / sheet_w;
                u1 = 922.5 / sheet_w;
            } else if substate < 7 {
                u0 = 787.5 / sheet_w;
                u1 = 832.5 / sheet_w;
            } else {
                u0 = 742.5 / sheet_w;
                u1 = 787.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
        }
        151 | 190 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((cycle / 3) as f32));
            } else {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((10 - (cycle + -0x1e) / 3) as f32));
            }
            left = x - (1.0 - z * 0.005) * 24.0;
            right = (1.0 - z * 0.005) * 44.0 + left;
            bottom = (1.0 - z * 0.005) * 79.0 + top;
            sheet = 0;
            cycle = substate % 0xc;
            v0 = 362.5 / sheet_h;
            v1 = 442.5 / sheet_h;
            if cycle < 3 {
                u0 = 768.5 / sheet_w;
                u1 = 813.5 / sheet_w;
            } else if cycle < 6 {
                u0 = 813.5 / sheet_w;
                u1 = 858.5 / sheet_w;
            } else if cycle < 9 {
                u0 = 858.5 / sheet_w;
                u1 = 903.5 / sheet_w;
            } else {
                u0 = 903.5 / sheet_w;
                u1 = 948.5 / sheet_w;
            }
        }
        191 | 195 | 197 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                u0 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                u0 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                u0 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                u0 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                u0 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                u0 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                u0 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                u0 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                u0 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                u0 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                u0 = 708.5 / sheet_w;
            }
            sheet = 0;
        }
        192 | 196 | 198 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                u1 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                u1 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                u1 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                u1 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                u1 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                u1 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                u1 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                u1 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                u1 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                u1 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                u1 = 708.5 / sheet_w;
            }
            sheet = 0;
        }
        193 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 24.0;
            right = (1.0 - z * 0.005) * 48.0 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 164.5 / sheet_h;
            v1 = 256.5 / sheet_h;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 49.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 49.5 / sheet_w;
                u1 = 98.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 98.5 / sheet_w;
                u1 = 147.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 147.5 / sheet_w;
                u1 = 196.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 196.5 / sheet_w;
                u1 = 245.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 245.5 / sheet_w;
                u1 = 294.5 / sheet_w;
            } else if cycle < 0x23 {
                u0 = 294.5 / sheet_w;
                u1 = 343.5 / sheet_w;
            } else if cycle < 0x28 {
                u0 = 343.5 / sheet_w;
                u1 = 392.5 / sheet_w;
            } else if cycle < 0x2d {
                u0 = 392.5 / sheet_w;
                u1 = 441.5 / sheet_w;
            } else if cycle < 0x32 {
                u0 = 441.5 / sheet_w;
                u1 = 490.5 / sheet_w;
            } else if cycle < 0x37 {
                u0 = 490.5 / sheet_w;
                u1 = 539.5 / sheet_w;
            } else if 0x36 < cycle {
                u0 = 539.5 / sheet_w;
                u1 = 588.5 / sheet_w;
            }
            sheet = 0;
        }
        194 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - (10 - cycle / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 20.5;
            right = (1.0 - z * 0.005) * 41.0 + left;
            bottom = (1.0 - z * 0.005) * 65.0 + top;
            v0 = 0.5 / sheet_h;
            v1 = 66.5 / sheet_h;
            if cycle < 5 {
                u0 = 532.5 / sheet_w;
                u1 = 574.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 574.5 / sheet_w;
                u1 = 616.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 616.5 / sheet_w;
                u1 = 658.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 658.5 / sheet_w;
                u1 = 700.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 700.5 / sheet_w;
                u1 = 742.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 742.5 / sheet_w;
                u1 = 784.5 / sheet_w;
            }
            sheet = 0;
        }
        200 => {
            left = (x - 18.5) - 1.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u0 = 924.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 961.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 0;
        }
        201 => {
            left = (x - 18.5) - 2.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u0 = 887.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 924.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 0;
        }
        202 => {
            left = x - (1.0 - z * 0.005) * 24.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 49.0 + left;
            bottom = (1.0 - z * 0.005) * 87.0 + top;
            v0 = 574.5 / sheet_h;
            v1 = 662.5 / sheet_h;
            if substate < 3 {
                u0 = 567.5 / sheet_w;
                u1 = 617.5 / sheet_w;
            } else if substate < 9 {
                u0 = 617.5 / sheet_w;
                u1 = 667.5 / sheet_w;
            } else if substate < 1000 {
                cycle = substate % 9;
                if cycle < 3 {
                    u0 = 667.5 / sheet_w;
                    u1 = 717.5 / sheet_w;
                } else if cycle < 6 {
                    u0 = 717.5 / sheet_w;
                    u1 = 767.5 / sheet_w;
                } else {
                    u0 = 767.5 / sheet_w;
                    u1 = 817.5 / sheet_w;
                }
            } else if substate < 0x3eb {
                u0 = 817.5 / sheet_w;
                u1 = 867.5 / sheet_w;
            } else if 0x3ea < substate {
                u0 = 867.5 / sheet_w;
                u1 = 917.5 / sheet_w;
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

/// Transcrit de `FUN_00772040` par `Tools/gen_body_sprites.py`.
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
            left = x - 18.5;
            top = (y + z) - 83.0;
            right = left + 37.0;
            bottom = top + 91.0;
            cycle = substate % 0x38;
            if substate % 0xe0 < 0xa8 {
                if cycle < 8 {
                    u1 = 0.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 38.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x10 {
                    u1 = 38.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 76.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x18 {
                    u1 = 76.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 114.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x20 {
                    u1 = 114.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 152.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x28 {
                    u1 = 152.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x30 {
                    u1 = 190.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 228.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if 0x2f < cycle {
                    u1 = 228.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 266.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                }
            } else if cycle < 8 {
                u1 = 266.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 304.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 304.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 342.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x18 {
                u1 = 342.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 380.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x20 {
                u1 = 380.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 418.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 456.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x30 {
                u1 = 456.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 494.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if 0x2f < cycle {
                u1 = 494.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 532.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 75.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 75.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 24.0;
            right = left + 48.0;
            bottom = top + 91.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 49.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 49.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 98.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 98.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 147.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 147.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 196.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 196.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 245.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 245.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 294.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x23 {
                u1 = 294.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 343.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 343.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 392.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 392.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 441.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x32 {
                u1 = 441.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 490.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x37 {
                u1 = 490.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 539.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if 0x36 < cycle {
                u1 = 539.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 588.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = ((y + z) - 6e+01) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 6e+01) - ((10 - cycle / 3) as f32);
            }
            left = x - 20.5;
            right = left + 41.0;
            bottom = top + 65.0;
            if cycle < 5 {
                u1 = 532.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 574.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 616.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 616.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 658.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 658.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 700.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 700.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 742.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 742.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 784.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u1 = 708.5 / sheet_w;
                u0 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u1 = 749.5 / sheet_w;
                u0 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u1 = 790.5 / sheet_w;
                u0 = 831.5 / sheet_w;
            } else {
                u1 = 831.5 / sheet_w;
                u0 = 872.5 / sheet_w;
            }
            sheet = 20;
        }
        10 => {
            left = x - 20.5;
            top = (y + z) - 72.0;
            right = left + 41.0;
            bottom = top + 83.0;
            u1 = 784.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 826.5 / sheet_w;
            v1 = 84.5 / sheet_h;
            sheet = 20;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 25.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 51.0 + left;
            bottom = (1.0 - z * 0.005) * 88.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 826.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 878.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 20;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u0 = 708.5 / sheet_w;
                u1 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u0 = 749.5 / sheet_w;
                u1 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u0 = 790.5 / sheet_w;
                u1 = 831.5 / sheet_w;
            } else {
                u0 = 831.5 / sheet_w;
                u1 = 872.5 / sheet_w;
            }
            sheet = 20;
        }
        21 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        22 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        23 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 652.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 716.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        24 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 716.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 780.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        25 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        26 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        27 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        28 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        30 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 86.5 / sheet_w;
            sheet = 20;
        }
        31 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 86.5 / sheet_w;
            sheet = 20;
        }
        32 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 20;
            u1 = 786.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 837.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        33 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 20;
            u1 = 837.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 888.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 33.0) + 1e+01;
                top = (y + z) - 75.0;
                right = left + 66.0;
                bottom = top + 86.0;
                sheet = 30;
            } else {
                left = (x - 52.5) + 5.0;
                top = (y + z) - 1e+02;
                right = left + 105.0;
                bottom = top + 111.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 256.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 323.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 9 {
                u1 = 323.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 390.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 390.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 457.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 457.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 524.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x19 {
                u1 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        40 | 70 | 140 => {
            if substate < 0xb {
                left = (x - 31.5) + 3.0;
                top = (y + z) - 79.0;
                right = left + 63.0;
                bottom = top + 89.0;
                sheet = 30;
            } else {
                left = (x - 64.5) + 6.0;
                top = (y + z) - 86.0;
                right = left + 127.0;
                bottom = top + 94.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 64.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 7 {
                u1 = 64.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 128.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 9 {
                u1 = 124.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 188.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 188.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 252.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 128.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 128.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 256.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 256.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 384.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 384.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 512.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 512.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 640.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if 0x14 < substate {
                u1 = 640.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 768.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 44.0;
                top = (y + z) - 8e+01;
                right = left + 88.0;
                bottom = top + 92.0;
                sheet = 30;
            } else {
                left = (x - 4e+01) + 14.0;
                top = (y + z) - 85.0;
                right = left + 8e+01;
                bottom = top + 93.0;
                sheet = 20;
            }
            if substate < 6 {
                u1 = 524.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 613.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 10 {
                u1 = 613.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 702.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 702.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 791.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 791.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 880.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 81.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 81.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 162.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 162.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 243.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 243.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 324.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 324.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 405.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 405.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 486.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 486.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 567.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            }
        }
        43 | 100 => {
            if substate < 0x10 {
                left = x - 43.0;
                top = (y + z) - 8e+01;
                right = left + 86.0;
                bottom = top + 9e+01;
                sheet = 30;
            } else {
                left = x - 54.0;
                top = (y + z) - 8e+01;
                right = left + 108.0;
                bottom = top + 92.0;
                sheet = 20;
            }
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 87.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 9 {
                u1 = 87.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 174.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 174.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 261.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 261.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 348.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 109.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 109.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 218.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 218.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 327.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 327.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 436.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 436.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 545.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 545.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 654.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 654.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 763.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 32.5;
                top = (y + z) - (1.0 - z * 0.005) * 8e+01;
                right = (1.0 - z * 0.005) * 65.0 + left;
                bottom = (1.0 - z * 0.005) * 91.0 + top;
                sheet = 30;
            } else {
                left = x - (1.0 - z * 0.005) * 6e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 21;
            }
            if substate < 4 {
                u1 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 7 {
                u1 = 414.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 480.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 10 {
                u1 = 480.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 546.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x17 {
                u1 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x16 < substate {
                u1 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 32.0;
            top = (y + z) - 7e+01;
            right = left + 64.0;
            bottom = top + 81.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 65.5 / sheet_w;
            v1 = 82.5 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = (x - 26.0) + 4.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            if substate < 3 {
                u1 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 925.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 978.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if 0xc < substate {
                u1 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = (x - 24.0) + 6.0;
            top = (y + z) - 8e+01;
            right = left + 48.0;
            bottom = top + 89.0;
            sheet = 30;
            cycle = substate % 0x1e;
            v0 = 0.5 / sheet_h;
            v1 = 90.5 / sheet_h;
            if substate % 0x3c < 0x1e {
                if cycle < 5 {
                    u1 = 65.5 / sheet_w;
                    u0 = 114.5 / sheet_w;
                } else if cycle < 10 {
                    u1 = 114.5 / sheet_w;
                    u0 = 163.5 / sheet_w;
                } else if cycle < 0xf {
                    u1 = 163.5 / sheet_w;
                    u0 = 212.5 / sheet_w;
                } else if cycle < 0x14 {
                    u1 = 212.5 / sheet_w;
                    u0 = 261.5 / sheet_w;
                } else if cycle < 0x19 {
                    u1 = 261.5 / sheet_w;
                    u0 = 310.5 / sheet_w;
                } else if 0x18 < cycle {
                    u1 = 261.5 / sheet_w;
                    u0 = 310.5 / sheet_w;
                }
            } else if cycle < 5 {
                u1 = 310.5 / sheet_w;
                u0 = 359.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 359.5 / sheet_w;
                u0 = 408.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 408.5 / sheet_w;
                u0 = 457.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 457.5 / sheet_w;
                u0 = 506.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 506.5 / sheet_w;
                u0 = 555.5 / sheet_w;
            } else if 0x18 < cycle {
                u1 = 555.5 / sheet_w;
                u0 = 604.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 26.0) + 5.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            u1 = 925.5 / sheet_w;
            v0 = 92.5 / sheet_h;
            u0 = 978.5 / sheet_w;
            v1 = 182.5 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 33.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 66.0 + left;
            bottom = (1.0 - z * 0.005) * 92.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u1 = 751.5 / sheet_w;
                u0 = 818.5 / sheet_w;
            } else if cycle == 2 {
                u1 = 818.5 / sheet_w;
                u0 = 885.5 / sheet_w;
            } else {
                u1 = 885.5 / sheet_w;
                u0 = 952.5 / sheet_w;
            }
            v0 = 0.5 / sheet_h;
            v1 = 93.5 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 31.0;
            top = (y + z) - 7e+01;
            right = left + 62.0;
            bottom = top + 79.0;
            sheet = 30;
            if substate < 9 {
                u1 = 799.5 / sheet_w;
                u0 = 863.5 / sheet_w;
            } else if substate < 0xf {
                u1 = 863.5 / sheet_w;
                u0 = 926.5 / sheet_w;
            } else {
                u1 = 926.5 / sheet_w;
                u0 = 989.5 / sheet_w;
            }
            v0 = 186.5 / sheet_h;
            v1 = 267.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 42.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                u0 = 86.5 / sheet_w;
            } else if substate < 7 {
                u1 = 86.5 / sheet_w;
                u0 = 172.5 / sheet_w;
            } else if substate < 0xd {
                u1 = 172.5 / sheet_w;
                u0 = 258.5 / sheet_w;
            } else if substate < 0x13 {
                u1 = 258.5 / sheet_w;
                u0 = 344.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u1 = 344.5 / sheet_w;
                    u0 = 430.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u1 = 430.5 / sheet_w;
                    u0 = 516.5 / sheet_w;
                } else {
                    u1 = 516.5 / sheet_w;
                    u0 = 602.5 / sheet_w;
                }
            }
            sheet = 20;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 45.5;
            top = (y + z) - (1.0 - z * 0.005) * 34.0;
            right = (1.0 - z * 0.005) * 91.0 + left;
            bottom = (1.0 - z * 0.005) * 49.0 + top;
            if substate < 3 {
                u1 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate == 3 {
                u1 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 7 {
                u1 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if 10 < substate {
                u1 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            }
            sheet = 20;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 42.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 88.0) - jitter_y;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 86.5 / sheet_w;
            sheet = 20;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        110 => {
            left = (x - 22.0) - 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            u1 = 787.5;
            u0 = 832.5;
            if substate < 3 {
                u1 = 742.5;
                u0 = 787.5;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 20;
        }
        111 => {
            left = (x - 22.0) - 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            cycle = substate % 0xc;
            if cycle < 3 {
                u1 = 832.5 / sheet_w;
                u0 = 877.5 / sheet_w;
            } else if cycle < 6 {
                u1 = 877.5 / sheet_w;
                u0 = 922.5 / sheet_w;
            } else if cycle < 9 {
                u1 = 922.5 / sheet_w;
                u0 = 967.5 / sheet_w;
            } else {
                u1 = 967.5 / sheet_w;
                u0 = 1012.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 20;
        }
        112 => {
            left = (x - 22.0) - 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            sheet = 20;
            if substate < 2 {
                u1 = 832.5 / sheet_w;
                u0 = 877.5 / sheet_w;
            } else if substate < 4 {
                u1 = 877.5 / sheet_w;
                u0 = 922.5 / sheet_w;
            } else if substate < 7 {
                u1 = 787.5 / sheet_w;
                u0 = 832.5 / sheet_w;
            } else {
                u1 = 742.5 / sheet_w;
                u0 = 787.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
        }
        151 | 190 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((cycle / 3) as f32));
            } else {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((10 - (cycle + -0x1e) / 3) as f32));
            }
            left = x - (1.0 - z * 0.005) * 2e+01;
            right = (1.0 - z * 0.005) * 44.0 + left;
            bottom = (1.0 - z * 0.005) * 79.0 + top;
            sheet = 20;
            cycle = substate % 0xc;
            v0 = 362.5 / sheet_h;
            v1 = 442.5 / sheet_h;
            if cycle < 3 {
                u1 = 768.5 / sheet_w;
                u0 = 813.5 / sheet_w;
            } else if cycle < 6 {
                u1 = 813.5 / sheet_w;
                u0 = 858.5 / sheet_w;
            } else if cycle < 9 {
                u1 = 858.5 / sheet_w;
                u0 = 903.5 / sheet_w;
            } else {
                u1 = 903.5 / sheet_w;
                u0 = 948.5 / sheet_w;
            }
        }
        191 | 195 | 197 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                u1 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                u1 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                u1 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                u1 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                u1 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                u1 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                u1 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                u1 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                u1 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                u1 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                u1 = 708.5 / sheet_w;
            }
            sheet = 20;
        }
        192 | 196 | 198 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                u0 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                u0 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                u0 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                u0 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                u0 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                u0 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                u0 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                u0 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                u0 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                u0 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                u0 = 708.5 / sheet_w;
            }
            sheet = 20;
        }
        193 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 24.0;
            right = (1.0 - z * 0.005) * 48.0 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 164.5 / sheet_h;
            v1 = 256.5 / sheet_h;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 49.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 49.5 / sheet_w;
                u0 = 98.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 98.5 / sheet_w;
                u0 = 147.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 147.5 / sheet_w;
                u0 = 196.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 196.5 / sheet_w;
                u0 = 245.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 245.5 / sheet_w;
                u0 = 294.5 / sheet_w;
            } else if cycle < 0x23 {
                u1 = 294.5 / sheet_w;
                u0 = 343.5 / sheet_w;
            } else if cycle < 0x28 {
                u1 = 343.5 / sheet_w;
                u0 = 392.5 / sheet_w;
            } else if cycle < 0x2d {
                u1 = 392.5 / sheet_w;
                u0 = 441.5 / sheet_w;
            } else if cycle < 0x32 {
                u1 = 441.5 / sheet_w;
                u0 = 490.5 / sheet_w;
            } else if cycle < 0x37 {
                u1 = 490.5 / sheet_w;
                u0 = 539.5 / sheet_w;
            } else if 0x36 < cycle {
                u1 = 539.5 / sheet_w;
                u0 = 588.5 / sheet_w;
            }
            sheet = 20;
        }
        194 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - (10 - cycle / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 20.5;
            right = (1.0 - z * 0.005) * 41.0 + left;
            bottom = (1.0 - z * 0.005) * 65.0 + top;
            v0 = 0.5 / sheet_h;
            v1 = 66.5 / sheet_h;
            if cycle < 5 {
                u1 = 532.5 / sheet_w;
                u0 = 574.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 574.5 / sheet_w;
                u0 = 616.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 616.5 / sheet_w;
                u0 = 658.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 658.5 / sheet_w;
                u0 = 700.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 700.5 / sheet_w;
                u0 = 742.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 742.5 / sheet_w;
                u0 = 784.5 / sheet_w;
            }
            sheet = 20;
        }
        200 => {
            left = (x - 18.5) + 1.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u1 = 924.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 961.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 20;
        }
        201 => {
            left = (x - 18.5) + 2.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u1 = 887.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 924.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 20;
        }
        202 => {
            left = x - (1.0 - z * 0.005) * 24.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 49.0 + left;
            bottom = (1.0 - z * 0.005) * 87.0 + top;
            v0 = 574.5 / sheet_h;
            v1 = 662.5 / sheet_h;
            if substate < 3 {
                u1 = 567.5 / sheet_w;
                u0 = 617.5 / sheet_w;
            } else if substate < 9 {
                u1 = 617.5 / sheet_w;
                u0 = 667.5 / sheet_w;
            } else if substate < 1000 {
                cycle = substate % 9;
                if cycle < 3 {
                    u1 = 667.5 / sheet_w;
                    u0 = 717.5 / sheet_w;
                } else if cycle < 6 {
                    u1 = 717.5 / sheet_w;
                    u0 = 767.5 / sheet_w;
                } else {
                    u1 = 767.5 / sheet_w;
                    u0 = 817.5 / sheet_w;
                }
            } else if substate < 0x3eb {
                u1 = 817.5 / sheet_w;
                u0 = 867.5 / sheet_w;
            } else if 0x3ea < substate {
                u1 = 867.5 / sheet_w;
                u0 = 917.5 / sheet_w;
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

/// Transcrit de `FUN_0076d020` par `Tools/gen_body_sprites.py`.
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
            left = x - 18.5;
            top = (y + z) - 83.0;
            right = left + 37.0;
            bottom = top + 91.0;
            cycle = substate % 0x38;
            if substate % 0xe0 < 0xa8 {
                if cycle < 8 {
                    u0 = 0.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 38.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x10 {
                    u0 = 38.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 76.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x18 {
                    u0 = 76.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 114.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x20 {
                    u0 = 114.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 152.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x28 {
                    u0 = 152.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 190.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x30 {
                    u0 = 190.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 228.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if 0x2f < cycle {
                    u0 = 228.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u1 = 266.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                }
            } else if cycle < 8 {
                u0 = 266.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 304.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 304.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 342.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x18 {
                u0 = 342.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 380.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x20 {
                u0 = 380.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 418.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 456.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x30 {
                u0 = 456.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 494.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if 0x2f < cycle {
                u0 = 494.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 532.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 75.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 75.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 24.0;
            right = left + 48.0;
            bottom = top + 91.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 49.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 49.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 98.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 98.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 147.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 147.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 196.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 196.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 245.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 245.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 294.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x23 {
                u0 = 294.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 343.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 343.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 392.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 392.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 441.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x32 {
                u0 = 441.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 490.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x37 {
                u0 = 490.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 539.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if 0x36 < cycle {
                u0 = 539.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u1 = 588.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = ((y + z) - 6e+01) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 6e+01) - ((10 - cycle / 3) as f32);
            }
            left = x - 20.5;
            right = left + 41.0;
            bottom = top + 65.0;
            if cycle < 5 {
                u0 = 532.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 574.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 616.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 616.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 658.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 658.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 700.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 700.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 742.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 742.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 784.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u0 = 708.5 / sheet_w;
                u1 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u0 = 749.5 / sheet_w;
                u1 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u0 = 790.5 / sheet_w;
                u1 = 831.5 / sheet_w;
            } else {
                u0 = 831.5 / sheet_w;
                u1 = 872.5 / sheet_w;
            }
            sheet = 0;
        }
        10 => {
            left = x - 20.5;
            top = (y + z) - 72.0;
            right = left + 41.0;
            bottom = top + 83.0;
            u0 = 784.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 826.5 / sheet_w;
            v1 = 84.5 / sheet_h;
            sheet = 0;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 25.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 51.0 + left;
            bottom = (1.0 - z * 0.005) * 88.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 826.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 878.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 0;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u1 = 708.5 / sheet_w;
                u0 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u1 = 749.5 / sheet_w;
                u0 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u1 = 790.5 / sheet_w;
                u0 = 831.5 / sheet_w;
            } else {
                u1 = 831.5 / sheet_w;
                u0 = 872.5 / sheet_w;
            }
            sheet = 0;
        }
        21 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        22 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        23 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 652.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 716.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        24 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 716.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 780.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        25 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        26 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        27 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        28 => {
            sheet = 0;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u0 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        30 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 86.5 / sheet_w;
            sheet = 0;
        }
        31 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 86.5 / sheet_w;
            sheet = 0;
        }
        32 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 0;
            u0 = 786.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 837.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        33 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 0;
            u0 = 837.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 888.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 33.0) - 1e+01;
                top = (y + z) - 75.0;
                right = left + 66.0;
                bottom = top + 86.0;
                sheet = 10;
            } else {
                left = (x - 52.5) + 5.0;
                top = (y + z) - 1e+02;
                right = left + 105.0;
                bottom = top + 111.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 256.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 323.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 9 {
                u0 = 323.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 390.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 390.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 457.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 457.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 524.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x19 {
                u0 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        40 | 70 | 140 => {
            if substate < 0xb {
                left = (x - 31.5) - 3.0;
                top = (y + z) - 79.0;
                right = left + 63.0;
                bottom = top + 89.0;
                sheet = 10;
            } else {
                left = (x - 64.5) + 6.0;
                top = (y + z) - 86.0;
                right = left + 127.0;
                bottom = top + 94.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 64.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 7 {
                u0 = 64.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 128.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 9 {
                u0 = 124.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 188.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 188.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u1 = 252.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 128.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 128.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 256.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 256.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 384.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 384.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 512.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 512.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 640.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if 0x14 < substate {
                u0 = 640.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u1 = 768.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 44.0;
                top = (y + z) - 8e+01;
                right = left + 88.0;
                bottom = top + 92.0;
                sheet = 10;
            } else {
                left = (x - 4e+01) + 14.0;
                top = (y + z) - 85.0;
                right = left + 8e+01;
                bottom = top + 93.0;
                sheet = 0;
            }
            if substate < 6 {
                u0 = 524.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 613.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 10 {
                u0 = 613.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 702.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 702.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 791.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 791.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u1 = 880.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 81.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 81.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 162.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 162.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 243.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 243.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 324.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 324.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 405.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 405.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 486.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 486.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u1 = 567.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            }
        }
        43 | 100 => {
            if substate < 0x10 {
                left = x - 43.0;
                top = (y + z) - 8e+01;
                right = left + 86.0;
                bottom = top + 9e+01;
                sheet = 10;
            } else {
                left = x - 54.0;
                top = (y + z) - 8e+01;
                right = left + 108.0;
                bottom = top + 92.0;
                sheet = 0;
            }
            if substate < 3 {
                u0 = 0.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 87.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 9 {
                u0 = 87.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 174.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 174.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 261.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 261.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u1 = 348.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 109.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 109.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 218.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 218.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 327.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 327.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 436.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x1d {
                u0 = 436.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 545.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 545.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 654.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 654.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u1 = 763.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 32.5;
                top = (y + z) - (1.0 - z * 0.005) * 8e+01;
                right = (1.0 - z * 0.005) * 65.0 + left;
                bottom = (1.0 - z * 0.005) * 91.0 + top;
                sheet = 10;
            } else {
                left = x - (1.0 - z * 0.005) * 6e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 1;
            }
            if substate < 4 {
                u0 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 7 {
                u0 = 414.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 480.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 10 {
                u0 = 480.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 546.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x17 {
                u0 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x16 < substate {
                u0 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u1 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 32.0;
            top = (y + z) - 7e+01;
            right = left + 64.0;
            bottom = top + 81.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 65.5 / sheet_w;
            v1 = 82.5 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = (x - 26.0) - 4.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            if substate < 3 {
                u0 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 925.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 978.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if 0xc < substate {
                u0 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = (x - 24.0) - 6.0;
            top = (y + z) - 8e+01;
            right = left + 48.0;
            bottom = top + 89.0;
            sheet = 10;
            cycle = substate % 0x1e;
            v0 = 0.5 / sheet_h;
            v1 = 90.5 / sheet_h;
            if substate % 0x3c < 0x1e {
                if cycle < 5 {
                    u0 = 65.5 / sheet_w;
                    u1 = 114.5 / sheet_w;
                } else if cycle < 10 {
                    u0 = 114.5 / sheet_w;
                    u1 = 163.5 / sheet_w;
                } else if cycle < 0xf {
                    u0 = 163.5 / sheet_w;
                    u1 = 212.5 / sheet_w;
                } else if cycle < 0x14 {
                    u0 = 212.5 / sheet_w;
                    u1 = 261.5 / sheet_w;
                } else if cycle < 0x19 {
                    u0 = 261.5 / sheet_w;
                    u1 = 310.5 / sheet_w;
                } else if 0x18 < cycle {
                    u0 = 261.5 / sheet_w;
                    u1 = 310.5 / sheet_w;
                }
            } else if cycle < 5 {
                u0 = 310.5 / sheet_w;
                u1 = 359.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 359.5 / sheet_w;
                u1 = 408.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 408.5 / sheet_w;
                u1 = 457.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 457.5 / sheet_w;
                u1 = 506.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 506.5 / sheet_w;
                u1 = 555.5 / sheet_w;
            } else if 0x18 < cycle {
                u0 = 555.5 / sheet_w;
                u1 = 604.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 26.0) - 5.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            u0 = 925.5 / sheet_w;
            v0 = 92.5 / sheet_h;
            u1 = 978.5 / sheet_w;
            v1 = 182.5 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 33.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 66.0 + left;
            bottom = (1.0 - z * 0.005) * 92.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u0 = 751.5 / sheet_w;
                u1 = 818.5 / sheet_w;
            } else if cycle == 2 {
                u0 = 818.5 / sheet_w;
                u1 = 885.5 / sheet_w;
            } else {
                u0 = 885.5 / sheet_w;
                u1 = 952.5 / sheet_w;
            }
            v0 = 0.5 / sheet_h;
            v1 = 93.5 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 31.0;
            top = (y + z) - 7e+01;
            right = left + 62.0;
            bottom = top + 79.0;
            sheet = 10;
            if substate < 9 {
                u0 = 799.5 / sheet_w;
                u1 = 863.5 / sheet_w;
            } else if substate < 0xf {
                u0 = 863.5 / sheet_w;
                u1 = 926.5 / sheet_w;
            } else {
                u0 = 926.5 / sheet_w;
                u1 = 989.5 / sheet_w;
            }
            v0 = 186.5 / sheet_h;
            v1 = 267.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 42.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                u1 = 86.5 / sheet_w;
            } else if substate < 7 {
                u0 = 86.5 / sheet_w;
                u1 = 172.5 / sheet_w;
            } else if substate < 0xd {
                u0 = 172.5 / sheet_w;
                u1 = 258.5 / sheet_w;
            } else if substate < 0x13 {
                u0 = 258.5 / sheet_w;
                u1 = 344.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u0 = 344.5 / sheet_w;
                    u1 = 430.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u0 = 430.5 / sheet_w;
                    u1 = 516.5 / sheet_w;
                } else {
                    u0 = 516.5 / sheet_w;
                    u1 = 602.5 / sheet_w;
                }
            }
            sheet = 0;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 45.5;
            top = (y + z) - (1.0 - z * 0.005) * 34.0;
            right = (1.0 - z * 0.005) * 91.0 + left;
            bottom = (1.0 - z * 0.005) * 49.0 + top;
            if substate < 3 {
                u0 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate == 3 {
                u0 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 7 {
                u0 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if 10 < substate {
                u0 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u1 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            }
            sheet = 0;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 42.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 88.0) - jitter_y;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 86.5 / sheet_w;
            sheet = 0;
        }
        110 => {
            left = (x - 22.0) + 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            u0 = 787.5;
            u1 = 832.5;
            if substate < 3 {
                u0 = 742.5;
                u1 = 787.5;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 0;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        111 => {
            left = (x - 22.0) + 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            cycle = substate % 0xc;
            if cycle < 3 {
                u0 = 832.5 / sheet_w;
                u1 = 877.5 / sheet_w;
            } else if cycle < 6 {
                u0 = 877.5 / sheet_w;
                u1 = 922.5 / sheet_w;
            } else if cycle < 9 {
                u0 = 922.5 / sheet_w;
                u1 = 967.5 / sheet_w;
            } else {
                u0 = 967.5 / sheet_w;
                u1 = 1012.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 0;
        }
        112 => {
            left = (x - 22.0) + 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            sheet = 0;
            if substate < 2 {
                u0 = 832.5 / sheet_w;
                u1 = 877.5 / sheet_w;
            } else if substate < 4 {
                u0 = 877.5 / sheet_w;
                u1 = 922.5 / sheet_w;
            } else if substate < 7 {
                u0 = 787.5 / sheet_w;
                u1 = 832.5 / sheet_w;
            } else {
                u0 = 742.5 / sheet_w;
                u1 = 787.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
        }
        151 | 190 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((cycle / 3) as f32));
            } else {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((10 - (cycle + -0x1e) / 3) as f32));
            }
            left = x - (1.0 - z * 0.005) * 24.0;
            right = (1.0 - z * 0.005) * 44.0 + left;
            bottom = (1.0 - z * 0.005) * 79.0 + top;
            sheet = 0;
            cycle = substate % 0xc;
            v0 = 362.5 / sheet_h;
            v1 = 442.5 / sheet_h;
            if cycle < 3 {
                u0 = 768.5 / sheet_w;
                u1 = 813.5 / sheet_w;
            } else if cycle < 6 {
                u0 = 813.5 / sheet_w;
                u1 = 858.5 / sheet_w;
            } else if cycle < 9 {
                u0 = 858.5 / sheet_w;
                u1 = 903.5 / sheet_w;
            } else {
                u0 = 903.5 / sheet_w;
                u1 = 948.5 / sheet_w;
            }
        }
        191 | 195 | 197 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                u0 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                u0 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                u0 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                u0 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                u0 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                u0 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                u0 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                u0 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                u0 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                u0 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                u0 = 708.5 / sheet_w;
            }
            sheet = 0;
        }
        192 | 196 | 198 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                u1 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                u1 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                u1 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                u1 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                u1 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                u1 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                u1 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                u1 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                u1 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                u1 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                u1 = 708.5 / sheet_w;
            }
            sheet = 0;
        }
        193 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 24.0;
            right = (1.0 - z * 0.005) * 48.0 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 164.5 / sheet_h;
            v1 = 256.5 / sheet_h;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 49.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 49.5 / sheet_w;
                u1 = 98.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 98.5 / sheet_w;
                u1 = 147.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 147.5 / sheet_w;
                u1 = 196.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 196.5 / sheet_w;
                u1 = 245.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 245.5 / sheet_w;
                u1 = 294.5 / sheet_w;
            } else if cycle < 0x23 {
                u0 = 294.5 / sheet_w;
                u1 = 343.5 / sheet_w;
            } else if cycle < 0x28 {
                u0 = 343.5 / sheet_w;
                u1 = 392.5 / sheet_w;
            } else if cycle < 0x2d {
                u0 = 392.5 / sheet_w;
                u1 = 441.5 / sheet_w;
            } else if cycle < 0x32 {
                u0 = 441.5 / sheet_w;
                u1 = 490.5 / sheet_w;
            } else if cycle < 0x37 {
                u0 = 490.5 / sheet_w;
                u1 = 539.5 / sheet_w;
            } else if 0x36 < cycle {
                u0 = 539.5 / sheet_w;
                u1 = 588.5 / sheet_w;
            }
            sheet = 0;
        }
        194 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - (10 - cycle / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 20.5;
            right = (1.0 - z * 0.005) * 41.0 + left;
            bottom = (1.0 - z * 0.005) * 65.0 + top;
            v0 = 0.5 / sheet_h;
            v1 = 66.5 / sheet_h;
            if cycle < 5 {
                u0 = 532.5 / sheet_w;
                u1 = 574.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 574.5 / sheet_w;
                u1 = 616.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 616.5 / sheet_w;
                u1 = 658.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 658.5 / sheet_w;
                u1 = 700.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 700.5 / sheet_w;
                u1 = 742.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 742.5 / sheet_w;
                u1 = 784.5 / sheet_w;
            }
            sheet = 0;
        }
        200 => {
            left = (x - 18.5) - 1.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u0 = 924.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 961.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 0;
        }
        201 => {
            left = (x - 18.5) - 2.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u0 = 887.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u1 = 924.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 0;
        }
        202 => {
            left = x - (1.0 - z * 0.005) * 24.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 49.0 + left;
            bottom = (1.0 - z * 0.005) * 87.0 + top;
            v0 = 574.5 / sheet_h;
            v1 = 662.5 / sheet_h;
            if substate < 3 {
                u0 = 567.5 / sheet_w;
                u1 = 617.5 / sheet_w;
            } else if substate < 9 {
                u0 = 617.5 / sheet_w;
                u1 = 667.5 / sheet_w;
            } else if substate < 1000 {
                cycle = substate % 9;
                if cycle < 3 {
                    u0 = 667.5 / sheet_w;
                    u1 = 717.5 / sheet_w;
                } else if cycle < 6 {
                    u0 = 717.5 / sheet_w;
                    u1 = 767.5 / sheet_w;
                } else {
                    u0 = 767.5 / sheet_w;
                    u1 = 817.5 / sheet_w;
                }
            } else if substate < 0x3eb {
                u0 = 817.5 / sheet_w;
                u1 = 867.5 / sheet_w;
            } else if 0x3ea < substate {
                u0 = 867.5 / sheet_w;
                u1 = 917.5 / sheet_w;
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

/// Transcrit de `FUN_007775b0` par `Tools/gen_body_sprites.py`.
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
            left = x - 18.5;
            top = (y + z) - 83.0;
            right = left + 37.0;
            bottom = top + 91.0;
            cycle = substate % 0x38;
            if substate % 0xe0 < 0xa8 {
                if cycle < 8 {
                    u1 = 0.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 38.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x10 {
                    u1 = 38.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 76.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x18 {
                    u1 = 76.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 114.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x20 {
                    u1 = 114.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 152.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x28 {
                    u1 = 152.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 190.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if cycle < 0x30 {
                    u1 = 190.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 228.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                } else if 0x2f < cycle {
                    u1 = 228.5 / sheet_w;
                    v0 = 0.5 / sheet_h;
                    u0 = 266.5 / sheet_w;
                    v1 = 92.5 / sheet_h;
                }
            } else if cycle < 8 {
                u1 = 266.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 304.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 304.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 342.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x18 {
                u1 = 342.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 380.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x20 {
                u1 = 380.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 418.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 418.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 456.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if cycle < 0x30 {
                u1 = 456.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 494.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            } else if 0x2f < cycle {
                u1 = 494.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 532.5 / sheet_w;
                v1 = 92.5 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u1 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 65.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 65.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 29.0;
            right = left + 58.0;
            bottom = top + 71.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 59.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 118.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 177.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 236.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 295.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 354.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 413.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 472.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 531.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 590.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 649.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 708.5 / sheet_w;
                v1 = 164.5 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = ((y + z) - 75.0) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 75.0) - ((10 - (cycle - 0x1e) / 3) as f32);
            }
            left = x - 24.0;
            right = left + 48.0;
            bottom = top + 91.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 49.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 49.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 98.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 98.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 147.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 147.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 196.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 196.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 245.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 245.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 294.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x23 {
                u1 = 294.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 343.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 343.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 392.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 392.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 441.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x32 {
                u1 = 441.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 490.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if cycle < 0x37 {
                u1 = 490.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 539.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            } else if 0x36 < cycle {
                u1 = 539.5 / sheet_w;
                v0 = 164.5 / sheet_h;
                u0 = 588.5 / sheet_w;
                v1 = 256.5 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = ((y + z) - 6e+01) - ((cycle / 3) as f32);
            } else {
                top = ((y + z) - 6e+01) - ((10 - cycle / 3) as f32);
            }
            left = x - 20.5;
            right = left + 41.0;
            bottom = top + 65.0;
            if cycle < 5 {
                u1 = 532.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 574.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 616.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 616.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 658.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 658.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 700.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 700.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 742.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            } else if cycle < 0x1e {
                u1 = 742.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 784.5 / sheet_w;
                v1 = 66.5 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u1 = 708.5 / sheet_w;
                u0 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u1 = 749.5 / sheet_w;
                u0 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u1 = 790.5 / sheet_w;
                u0 = 831.5 / sheet_w;
            } else {
                u1 = 831.5 / sheet_w;
                u0 = 872.5 / sheet_w;
            }
            sheet = 20;
        }
        10 => {
            left = x - 20.5;
            top = (y + z) - 72.0;
            right = left + 41.0;
            bottom = top + 83.0;
            u1 = 784.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 826.5 / sheet_w;
            v1 = 84.5 / sheet_h;
            sheet = 20;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 25.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 51.0 + left;
            bottom = (1.0 - z * 0.005) * 88.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 826.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 878.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 20;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 878.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 930.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 930.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 982.5 / sheet_w;
                v1 = 89.5 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 2e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 4e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 182.5 / sheet_h;
            cycle = substate % 16;
            if cycle < 4 {
                u0 = 708.5 / sheet_w;
                u1 = 749.5 / sheet_w;
            } else if cycle < 8 {
                u0 = 749.5 / sheet_w;
                u1 = 790.5 / sheet_w;
            } else if cycle < 0xc {
                u0 = 790.5 / sheet_w;
                u1 = 831.5 / sheet_w;
            } else {
                u0 = 831.5 / sheet_w;
                u1 = 872.5 / sheet_w;
            }
            sheet = 20;
        }
        21 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        22 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 588.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 652.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        23 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 652.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 716.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        24 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 716.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 780.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        25 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        26 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 780.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 844.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        27 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u0 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u0 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u1 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        28 => {
            sheet = 20;
            left = x - 31.5;
            top = ((y + z) - 74.0) + (substate as f32);
            right = left + 63.0;
            bottom = top + 87.0;
            if substate < 2 {
                left = x - 20.5;
                top = (y + z) - 72.0;
                right = left + 41.0;
                bottom = top + 83.0;
                u1 = 784.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 826.5 / sheet_w;
                v1 = 84.5 / sheet_h;
            } else if substate < 10 {
                u1 = 844.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 908.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            } else if 9 < substate {
                u1 = 908.5 / sheet_w;
                v0 = 184.5 / sheet_h;
                u0 = 972.5 / sheet_w;
                v1 = 272.5 / sheet_h;
            }
        }
        30 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 86.5 / sheet_w;
            sheet = 20;
        }
        31 => {
            left = x - 42.5;
            top = (y + z) - 78.0;
            right = left + 85.0;
            bottom = top + 94.0;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 86.5 / sheet_w;
            sheet = 20;
        }
        32 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 20;
            u1 = 786.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 837.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        33 => {
            left = (x - 25.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 5e+01;
            bottom = top + 88.0;
            sheet = 20;
            u1 = 837.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 888.5 / sheet_w;
            v1 = 361.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 33.0) + 1e+01;
                top = (y + z) - 75.0;
                right = left + 66.0;
                bottom = top + 86.0;
                sheet = 30;
            } else {
                left = (x - 52.5) + 5.0;
                top = (y + z) - 1e+02;
                right = left + 105.0;
                bottom = top + 111.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 256.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 323.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 9 {
                u1 = 323.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 390.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 390.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 457.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 457.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 524.5 / sheet_w;
                v1 = 177.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x19 {
                u1 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        40 | 70 | 140 => {
            if substate < 0xb {
                left = (x - 31.5) + 3.0;
                top = (y + z) - 79.0;
                right = left + 63.0;
                bottom = top + 89.0;
                sheet = 30;
            } else {
                left = (x - 64.5) + 6.0;
                top = (y + z) - 86.0;
                right = left + 127.0;
                bottom = top + 94.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 64.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 7 {
                u1 = 64.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 128.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 9 {
                u1 = 124.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 188.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 188.5 / sheet_w;
                v0 = 90.5 / sheet_h;
                u0 = 252.5 / sheet_w;
                v1 = 180.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 128.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 128.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 256.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 256.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 384.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 384.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 512.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 512.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 640.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            } else if 0x14 < substate {
                u1 = 640.5 / sheet_w;
                v0 = 367.5 / sheet_h;
                u0 = 768.5 / sheet_w;
                v1 = 462.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 44.0;
                top = (y + z) - 8e+01;
                right = left + 88.0;
                bottom = top + 92.0;
                sheet = 30;
            } else {
                left = (x - 4e+01) + 14.0;
                top = (y + z) - 85.0;
                right = left + 8e+01;
                bottom = top + 93.0;
                sheet = 20;
            }
            if substate < 6 {
                u1 = 524.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 613.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 10 {
                u1 = 613.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 702.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 702.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 791.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 791.5 / sheet_w;
                v0 = 93.5 / sheet_h;
                u0 = 880.5 / sheet_w;
                v1 = 186.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 81.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 81.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 162.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 162.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 243.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 243.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 324.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 324.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 405.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 405.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 486.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 486.5 / sheet_w;
                v0 = 574.5 / sheet_h;
                u0 = 567.5 / sheet_w;
                v1 = 668.5 / sheet_h;
            }
        }
        43 | 100 => {
            if substate < 0x10 {
                left = x - 43.0;
                top = (y + z) - 8e+01;
                right = left + 86.0;
                bottom = top + 9e+01;
                sheet = 30;
            } else {
                left = x - 54.0;
                top = (y + z) - 8e+01;
                right = left + 108.0;
                bottom = top + 92.0;
                sheet = 20;
            }
            if substate < 3 {
                u1 = 0.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 87.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 9 {
                u1 = 87.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 174.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 174.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 261.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 261.5 / sheet_w;
                v0 = 180.5 / sheet_h;
                u0 = 348.5 / sheet_w;
                v1 = 271.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 109.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 109.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 218.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 218.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 327.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 327.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 436.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x1d {
                u1 = 436.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 545.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 545.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 654.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 654.5 / sheet_w;
                v0 = 668.5 / sheet_h;
                u0 = 763.5 / sheet_w;
                v1 = 761.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 32.5;
                top = (y + z) - (1.0 - z * 0.005) * 8e+01;
                right = (1.0 - z * 0.005) * 65.0 + left;
                bottom = (1.0 - z * 0.005) * 91.0 + top;
                sheet = 30;
            } else {
                left = x - (1.0 - z * 0.005) * 6e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 21;
            }
            if substate < 4 {
                u1 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 7 {
                u1 = 414.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 480.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 10 {
                u1 = 480.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 546.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 348.5 / sheet_w;
                v0 = 186.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 278.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 0.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 106.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 106.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 212.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 212.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 318.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 318.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 424.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 424.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 530.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if substate < 0x17 {
                u1 = 530.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 636.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            } else if 0x16 < substate {
                u1 = 636.5 / sheet_w;
                v0 = 462.5 / sheet_h;
                u0 = 742.5 / sheet_w;
                v1 = 574.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 32.0;
            top = (y + z) - 7e+01;
            right = left + 64.0;
            bottom = top + 81.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 65.5 / sheet_w;
            v1 = 82.5 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = (x - 26.0) + 4.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            if substate < 3 {
                u1 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 925.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 978.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            } else if 0xc < substate {
                u1 = 872.5 / sheet_w;
                v0 = 92.5 / sheet_h;
                u0 = 925.5 / sheet_w;
                v1 = 182.5 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = (x - 24.0) + 6.0;
            top = (y + z) - 8e+01;
            right = left + 48.0;
            bottom = top + 89.0;
            sheet = 30;
            cycle = substate % 0x1e;
            v0 = 0.5 / sheet_h;
            v1 = 90.5 / sheet_h;
            if substate % 0x3c < 0x1e {
                if cycle < 5 {
                    u1 = 65.5 / sheet_w;
                    u0 = 114.5 / sheet_w;
                } else if cycle < 10 {
                    u1 = 114.5 / sheet_w;
                    u0 = 163.5 / sheet_w;
                } else if cycle < 0xf {
                    u1 = 163.5 / sheet_w;
                    u0 = 212.5 / sheet_w;
                } else if cycle < 0x14 {
                    u1 = 212.5 / sheet_w;
                    u0 = 261.5 / sheet_w;
                } else if cycle < 0x19 {
                    u1 = 261.5 / sheet_w;
                    u0 = 310.5 / sheet_w;
                } else if 0x18 < cycle {
                    u1 = 261.5 / sheet_w;
                    u0 = 310.5 / sheet_w;
                }
            } else if cycle < 5 {
                u1 = 310.5 / sheet_w;
                u0 = 359.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 359.5 / sheet_w;
                u0 = 408.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 408.5 / sheet_w;
                u0 = 457.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 457.5 / sheet_w;
                u0 = 506.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 506.5 / sheet_w;
                u0 = 555.5 / sheet_w;
            } else if 0x18 < cycle {
                u1 = 555.5 / sheet_w;
                u0 = 604.5 / sheet_w;
            }
        }
        53 => {
            left = (x - 26.0) + 5.0;
            top = (y + z) - 8e+01;
            right = left + 52.0;
            bottom = top + 89.0;
            u1 = 925.5 / sheet_w;
            v0 = 92.5 / sheet_h;
            u0 = 978.5 / sheet_w;
            v1 = 182.5 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 33.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 66.0 + left;
            bottom = (1.0 - z * 0.005) * 92.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u1 = 751.5 / sheet_w;
                u0 = 818.5 / sheet_w;
            } else if cycle == 2 {
                u1 = 818.5 / sheet_w;
                u0 = 885.5 / sheet_w;
            } else {
                u1 = 885.5 / sheet_w;
                u0 = 952.5 / sheet_w;
            }
            v0 = 0.5 / sheet_h;
            v1 = 93.5 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 31.0;
            top = (y + z) - 7e+01;
            right = left + 62.0;
            bottom = top + 79.0;
            sheet = 30;
            if substate < 9 {
                u1 = 799.5 / sheet_w;
                u0 = 863.5 / sheet_w;
            } else if substate < 0xf {
                u1 = 863.5 / sheet_w;
                u0 = 926.5 / sheet_w;
            } else {
                u1 = 926.5 / sheet_w;
                u0 = 989.5 / sheet_w;
            }
            v0 = 186.5 / sheet_h;
            v1 = 267.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 42.5;
            top = (y + z) - (1.0 - z * 0.005) * 88.0;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                u0 = 86.5 / sheet_w;
            } else if substate < 7 {
                u1 = 86.5 / sheet_w;
                u0 = 172.5 / sheet_w;
            } else if substate < 0xd {
                u1 = 172.5 / sheet_w;
                u0 = 258.5 / sheet_w;
            } else if substate < 0x13 {
                u1 = 258.5 / sheet_w;
                u0 = 344.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u1 = 344.5 / sheet_w;
                    u0 = 430.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u1 = 430.5 / sheet_w;
                    u0 = 516.5 / sheet_w;
                } else {
                    u1 = 516.5 / sheet_w;
                    u0 = 602.5 / sheet_w;
                }
            }
            sheet = 20;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 45.5;
            top = (y + z) - (1.0 - z * 0.005) * 34.0;
            right = (1.0 - z * 0.005) * 91.0 + left;
            bottom = (1.0 - z * 0.005) * 49.0 + top;
            if substate < 3 {
                u1 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate == 3 {
                u1 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 7 {
                u1 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 694.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 786.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            } else if 10 < substate {
                u1 = 602.5 / sheet_w;
                v0 = 272.5 / sheet_h;
                u0 = 694.5 / sheet_w;
                v1 = 322.5 / sheet_h;
            }
            sheet = 20;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 42.5) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 88.0) - jitter_y;
            right = (1.0 - z * 0.005) * 85.0 + left;
            bottom = (1.0 - z * 0.005) * 94.0 + top;
            v0 = 272.5 / sheet_h;
            v1 = 367.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 86.5 / sheet_w;
            sheet = 20;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        110 => {
            left = (x - 22.0) - 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            u1 = 787.5;
            u0 = 832.5;
            if substate < 3 {
                u1 = 742.5;
                u0 = 787.5;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 20;
        }
        111 => {
            left = (x - 22.0) - 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            cycle = substate % 0xc;
            if cycle < 3 {
                u1 = 832.5 / sheet_w;
                u0 = 877.5 / sheet_w;
            } else if cycle < 6 {
                u1 = 877.5 / sheet_w;
                u0 = 922.5 / sheet_w;
            } else if cycle < 9 {
                u1 = 922.5 / sheet_w;
                u0 = 967.5 / sheet_w;
            } else {
                u1 = 967.5 / sheet_w;
                u0 = 1012.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
            sheet = 20;
        }
        112 => {
            left = (x - 22.0) - 4.0;
            top = (y + z) - 72.0;
            right = left + 44.0;
            bottom = top + 81.0;
            sheet = 20;
            if substate < 2 {
                u1 = 832.5 / sheet_w;
                u0 = 877.5 / sheet_w;
            } else if substate < 4 {
                u1 = 877.5 / sheet_w;
                u0 = 922.5 / sheet_w;
            } else if substate < 7 {
                u1 = 787.5 / sheet_w;
                u0 = 832.5 / sheet_w;
            } else {
                u1 = 742.5 / sheet_w;
                u0 = 787.5 / sheet_w;
            }
            v0 = 462.5 / sheet_h;
            v1 = 544.5 / sheet_h;
        }
        151 | 190 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((cycle / 3) as f32));
            } else {
                top = (y + z) - (1.0 - z * 0.005) * (8e+01 - ((10 - (cycle + -0x1e) / 3) as f32));
            }
            left = x - (1.0 - z * 0.005) * 2e+01;
            right = (1.0 - z * 0.005) * 44.0 + left;
            bottom = (1.0 - z * 0.005) * 79.0 + top;
            sheet = 20;
            cycle = substate % 0xc;
            v0 = 362.5 / sheet_h;
            v1 = 442.5 / sheet_h;
            if cycle < 3 {
                u1 = 768.5 / sheet_w;
                u0 = 813.5 / sheet_w;
            } else if cycle < 6 {
                u1 = 813.5 / sheet_w;
                u0 = 858.5 / sheet_w;
            } else if cycle < 9 {
                u1 = 858.5 / sheet_w;
                u0 = 903.5 / sheet_w;
            } else {
                u1 = 903.5 / sheet_w;
                u0 = 948.5 / sheet_w;
            }
        }
        191 | 195 | 197 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u0 = 59.5 / sheet_w;
                u1 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u0 = 118.5 / sheet_w;
                u1 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u0 = 177.5 / sheet_w;
                u1 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u0 = 236.5 / sheet_w;
                u1 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u0 = 295.5 / sheet_w;
                u1 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u0 = 354.5 / sheet_w;
                u1 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u0 = 413.5 / sheet_w;
                u1 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u0 = 472.5 / sheet_w;
                u1 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u0 = 531.5 / sheet_w;
                u1 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u0 = 590.5 / sheet_w;
                u1 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u0 = 649.5 / sheet_w;
                u1 = 708.5 / sheet_w;
            }
            sheet = 20;
        }
        192 | 196 | 198 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x41 - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 29.0;
            right = (1.0 - z * 0.005) * 58.0 + left;
            bottom = (1.0 - z * 0.005) * 71.0 + top;
            v0 = 92.5 / sheet_h;
            v1 = 164.5 / sheet_h;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 59.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 59.5 / sheet_w;
                u0 = 118.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 118.5 / sheet_w;
                u0 = 177.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 177.5 / sheet_w;
                u0 = 236.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 236.5 / sheet_w;
                u0 = 295.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 295.5 / sheet_w;
                u0 = 354.5 / sheet_w;
            } else if cycle < 0x23 {
                u1 = 354.5 / sheet_w;
                u0 = 413.5 / sheet_w;
            } else if cycle < 0x28 {
                u1 = 413.5 / sheet_w;
                u0 = 472.5 / sheet_w;
            } else if cycle < 0x2d {
                u1 = 472.5 / sheet_w;
                u0 = 531.5 / sheet_w;
            } else if cycle < 0x32 {
                u1 = 531.5 / sheet_w;
                u0 = 590.5 / sheet_w;
            } else if cycle < 0x37 {
                u1 = 590.5 / sheet_w;
                u0 = 649.5 / sheet_w;
            } else if 0x36 < cycle {
                u1 = 649.5 / sheet_w;
                u0 = 708.5 / sheet_w;
            }
            sheet = 20;
        }
        193 => {
            cycle = substate % 0x3c;
            if cycle < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x4b - (10 - (cycle - 0x1e) / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 24.0;
            right = (1.0 - z * 0.005) * 48.0 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            v0 = 164.5 / sheet_h;
            v1 = 256.5 / sheet_h;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 49.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 49.5 / sheet_w;
                u0 = 98.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 98.5 / sheet_w;
                u0 = 147.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 147.5 / sheet_w;
                u0 = 196.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 196.5 / sheet_w;
                u0 = 245.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 245.5 / sheet_w;
                u0 = 294.5 / sheet_w;
            } else if cycle < 0x23 {
                u1 = 294.5 / sheet_w;
                u0 = 343.5 / sheet_w;
            } else if cycle < 0x28 {
                u1 = 343.5 / sheet_w;
                u0 = 392.5 / sheet_w;
            } else if cycle < 0x2d {
                u1 = 392.5 / sheet_w;
                u0 = 441.5 / sheet_w;
            } else if cycle < 0x32 {
                u1 = 441.5 / sheet_w;
                u0 = 490.5 / sheet_w;
            } else if cycle < 0x37 {
                u1 = 490.5 / sheet_w;
                u0 = 539.5 / sheet_w;
            } else if 0x36 < cycle {
                u1 = 539.5 / sheet_w;
                u0 = 588.5 / sheet_w;
            }
            sheet = 20;
        }
        194 => {
            cycle = substate % 0x1e;
            if substate % 0x3c < 0x1e {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - cycle / 3) as f32);
            } else {
                top = (y + z) - (1.0 - z * 0.005) * ((0x3c - (10 - cycle / 3)) as f32);
            }
            left = x - (1.0 - z * 0.005) * 20.5;
            right = (1.0 - z * 0.005) * 41.0 + left;
            bottom = (1.0 - z * 0.005) * 65.0 + top;
            v0 = 0.5 / sheet_h;
            v1 = 66.5 / sheet_h;
            if cycle < 5 {
                u1 = 532.5 / sheet_w;
                u0 = 574.5 / sheet_w;
            } else if cycle < 10 {
                u1 = 574.5 / sheet_w;
                u0 = 616.5 / sheet_w;
            } else if cycle < 0xf {
                u1 = 616.5 / sheet_w;
                u0 = 658.5 / sheet_w;
            } else if cycle < 0x14 {
                u1 = 658.5 / sheet_w;
                u0 = 700.5 / sheet_w;
            } else if cycle < 0x19 {
                u1 = 700.5 / sheet_w;
                u0 = 742.5 / sheet_w;
            } else if cycle < 0x1e {
                u1 = 742.5 / sheet_w;
                u0 = 784.5 / sheet_w;
            }
            sheet = 20;
        }
        200 => {
            left = (x - 18.5) + 1.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u1 = 924.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 961.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 20;
        }
        201 => {
            left = (x - 18.5) + 2.0;
            top = (y + z) - 81.0;
            right = left + 37.0;
            bottom = top + 89.0;
            u1 = 887.5 / sheet_w;
            v0 = 272.5 / sheet_h;
            u0 = 924.5 / sheet_w;
            v1 = 362.5 / sheet_h;
            sheet = 20;
        }
        202 => {
            left = x - (1.0 - z * 0.005) * 24.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 49.0 + left;
            bottom = (1.0 - z * 0.005) * 87.0 + top;
            v0 = 574.5 / sheet_h;
            v1 = 662.5 / sheet_h;
            if substate < 3 {
                u1 = 567.5 / sheet_w;
                u0 = 617.5 / sheet_w;
            } else if substate < 9 {
                u1 = 617.5 / sheet_w;
                u0 = 667.5 / sheet_w;
            } else if substate < 1000 {
                cycle = substate % 9;
                if cycle < 3 {
                    u1 = 667.5 / sheet_w;
                    u0 = 717.5 / sheet_w;
                } else if cycle < 6 {
                    u1 = 717.5 / sheet_w;
                    u0 = 767.5 / sheet_w;
                } else {
                    u1 = 767.5 / sheet_w;
                    u0 = 817.5 / sheet_w;
                }
            } else if substate < 0x3eb {
                u1 = 817.5 / sheet_w;
                u0 = 867.5 / sheet_w;
            } else if 0x3ea < substate {
                u1 = 867.5 / sheet_w;
                u0 = 917.5 / sheet_w;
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
