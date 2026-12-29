//! Le corps de la sorte 7 : `FUN_00706f60` (joueur 0), `FUN_00710f90`
//! (joueur 1), et sa traînée, `FUN_0070c220` et `FUN_00716280`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 7.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_0040a090`, `FUN_0040a100`) :
/// ses feuilles `W`.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 | 2 | 3 => "W_00.ghp",
        1 => "W_01.ghp",
        10 => "W_10.ghp",
        0x0f => "CUT_IN_W.ghp",
        0x14 | 0x16 | 0x17 => "W_00_2.ghp",
        0x15 => "W_01_2.ghp",
        0x1e => "W_10_2.ghp",
        0x23 => "CUT_IN_W_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_00706f60` par `Tools/gen_body_sprites.py`.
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
            left = x - 33.5;
            top = (y + z) - 84.0;
            right = left + 67.0;
            bottom = top + 114.0;
            cycle = substate % 0x30;
            if cycle < 8 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 68.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 68.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 136.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x18 {
                u0 = 136.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 204.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x20 {
                u0 = 204.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 272.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 272.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 340.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if 0x27 < cycle {
                u0 = 340.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 408.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u1 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u0 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            top = (y + z) - 88.0;
            bottom = top + 118.0;
            cycle = substate % 0x1e;
            left = 36.5;
            if cycle < 0xf {
                left = 28.5;
            }
            left = x - left;
            right = left + 65.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            top = (y + z) - 88.0;
            bottom = top + 1.2e+02;
            cycle = substate % 0x1e;
            left = x - 35.5;
            right = left + 71.0;
            if cycle < 5 {
                u0 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u0 = 672.5 / sheet_w;
            u1 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 0;
        }
        10 => {
            left = x - 4e+01;
            top = (y + z) - 65.0;
            right = left + 68.0;
            bottom = top + 82.0;
            u0 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u1 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 0;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 483.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 546.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 0;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u1 = 672.5 / sheet_w;
            u0 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 0;
        }
        21 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        22 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        23 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        24 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u0 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        25 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        26 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        27 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        28 => {
            sheet = 0;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        30 => {
            left = ((x - 34.0) + 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u1 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u0 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = ((x - 34.0) - 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u0 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u1 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 0;
            u0 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u1 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        33 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 0;
            u0 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u1 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 57.5) - 25.0;
                top = ((y + z) - 1e+02) - 7.0;
                right = left + 115.0;
                bottom = top + 1.2e+02;
                sheet = 10;
            } else {
                left = (x - 58.0) + 2e+01;
                top = ((y + z) - 105.0) - 5.0;
                right = left + 119.0;
                bottom = top + 125.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 116.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 9 {
                u0 = 116.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 232.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 232.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 348.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 348.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 464.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 120.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 120.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 240.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 240.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 360.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x19 {
                u0 = 360.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 480.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 480.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 600.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 600.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 720.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            }
        }
        40 | 70 | 100 | 140 => {
            if substate < 0xb {
                left = (x - 63.0) - 15.0;
                top = ((y + z) - 8e+01) - 8.0;
                right = left + 126.0;
                bottom = top + 103.0;
                sheet = 10;
            } else {
                left = (x - 68.5) + 3e+01;
                top = ((y + z) - 8e+01) - 1e+01;
                right = left + 137.0;
                bottom = top + 104.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 475.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 602.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 7 {
                u0 = 602.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 729.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 9 {
                u0 = 729.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 856.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 856.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 983.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 138.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 138.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 276.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 276.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 414.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 552.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 552.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 690.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if 0x14 < substate {
                u0 = 690.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 828.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 48.0) - 24.0;
                top = ((y + z) - 104.0) - 9.0;
                right = left + 96.0;
                bottom = top + 132.0;
                sheet = 10;
            } else {
                left = (x - 71.5) + 2e+01;
                top = ((y + z) - 104.0) - 1e+01;
                right = left + 143.0;
                bottom = top + 137.0;
                sheet = 0;
            }
            if substate < 6 {
                u0 = 0.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 97.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 10 {
                u0 = 97.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 194.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 194.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 291.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 291.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 388.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 144.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 144.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 288.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 288.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 432.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 432.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 576.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 576.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 720.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 720.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 864.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            }
        }
        43 => {
            if substate < 0x10 {
                left = x - 6e+01;
                top = ((y + z) - 1e+02) - 2e+01;
                right = left + 1.2e+02;
                bottom = top + 136.0;
                sheet = 10;
            } else {
                left = (x - 83.5) + 15.0;
                top = ((y + z) - 1e+02) + 2e+01;
                right = left + 167.0;
                bottom = top + 133.0;
                sheet = 0;
            }
            if substate < 3 {
                u0 = 464.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 585.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 9 {
                u0 = 585.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 706.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 706.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 827.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 827.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 948.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 168.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 168.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 336.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 336.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 504.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 504.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 672.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 840.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 840.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 1008.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 7e+01;
                top = (y + z) - (1.0 - z * 0.005) * 95.0;
                right = (1.0 - z * 0.005) * 127.0 + left;
                bottom = (1.0 - z * 0.005) * 107.0 + top;
                sheet = 10;
            } else {
                left = x - (1.0 - z * 0.005) * 3e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 128.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 7 {
                u0 = 128.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 256.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 10 {
                u0 = 256.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 384.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 384.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 512.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 137.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 137.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 274.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 274.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 411.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 411.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 548.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x16 {
                u0 = 548.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 685.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if 0x15 < substate {
                u0 = 685.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 822.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 34.5;
            top = ((y + z) - 68.0) - 8.0;
            right = left + 69.0;
            bottom = top + 88.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 70.5 / sheet_w;
            v1 = 89.5 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = (x - 27.0) - 5.0;
            top = (y + z) - 78.0;
            right = left + 54.0;
            bottom = top + 108.0;
            if substate < 3 {
                u0 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 961.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 1016.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if 0xc < substate {
                u0 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = (x - 4e+01) - 5.0;
            top = ((y + z) - 8e+01) - 5.0;
            right = left + 8e+01;
            bottom = top + 102.0;
            sheet = 10;
            cycle = substate % 0x33;
            v0 = 0.5 / sheet_h;
            v1 = 103.5 / sheet_h;
            if cycle < 0xb {
                u0 = 70.5 / sheet_w;
                u1 = 151.5 / sheet_w;
            } else if cycle < 0x15 {
                u0 = 151.5 / sheet_w;
                u1 = 232.5 / sheet_w;
            } else if cycle < 0x1f {
                u0 = 232.5 / sheet_w;
                u1 = 313.5 / sheet_w;
            } else if cycle < 0x29 {
                u0 = 313.5 / sheet_w;
                u1 = 394.5 / sheet_w;
            } else if 0x28 < cycle {
                u0 = 394.5 / sheet_w;
                u1 = 475.5 / sheet_w;
            }
        }
        53 => {
            left = ((x - 27.0) - 5.0) - jitter_x;
            top = ((y + z) - 78.0) - jitter_y;
            right = left + 54.0;
            bottom = top + 108.0;
            u0 = 961.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 1016.5 / sheet_w;
            v1 = 109.5 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 108.0;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 118.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u0 = 388.5 / sheet_w;
                u1 = 469.5 / sheet_w;
            } else if cycle == 2 {
                u0 = 469.5 / sheet_w;
                u1 = 550.5 / sheet_w;
            } else {
                u0 = 550.5 / sheet_w;
                u1 = 631.5 / sheet_w;
            }
            v0 = 241.5 / sheet_h;
            v1 = 360.5 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 54.5;
            top = (y + z) - 7e+01;
            right = left + 109.0;
            bottom = top + 96.0;
            sheet = 10;
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 111.5 / sheet_w;
            } else if substate < 10 {
                u0 = 111.5 / sheet_w;
                u1 = 221.5 / sheet_w;
            } else if substate < 0xf {
                u0 = 221.5 / sheet_w;
                u1 = 331.5 / sheet_w;
            } else {
                u0 = 331.5 / sheet_w;
                u1 = 441.5 / sheet_w;
            }
            v0 = 479.5 / sheet_h;
            v1 = 577.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                u1 = 121.5 / sheet_w;
            } else if substate < 7 {
                u0 = 121.5 / sheet_w;
                u1 = 242.5 / sheet_w;
            } else if substate < 0xd {
                u0 = 242.5 / sheet_w;
                u1 = 363.5 / sheet_w;
            } else if substate < 0x13 {
                u0 = 363.5 / sheet_w;
                u1 = 484.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u0 = 484.5 / sheet_w;
                    u1 = 605.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u0 = 605.5 / sheet_w;
                    u1 = 726.5 / sheet_w;
                } else {
                    u0 = 726.5 / sheet_w;
                    u1 = 847.5 / sheet_w;
                }
            }
            sheet = 0;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 62.5;
            top = (y + z) - (1.0 - z * 0.005) * 35.0;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 6e+01 + top;
            if substate < 3 {
                u0 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate == 3 {
                u0 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if substate < 7 {
                u0 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if 10 < substate {
                u0 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            }
            sheet = 0;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 6e+01) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 85.0) - jitter_y;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 121.5 / sheet_w;
            sheet = 0;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        110 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        111 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        112 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        113 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        114 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        115 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        116 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        117 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        200 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u0 = 822.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 886.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 1;
        }
        201 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u0 = 886.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 950.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 1;
        }
        202 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u0 = 950.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 1014.5 / sheet_w;
            v1 = 116.5 / sheet_h;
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

/// Transcrit de `FUN_00710f90` par `Tools/gen_body_sprites.py`.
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
            left = x - 33.5;
            top = (y + z) - 84.0;
            right = left + 67.0;
            bottom = top + 114.0;
            cycle = substate % 0x30;
            if cycle < 8 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 68.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 68.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 136.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x18 {
                u1 = 136.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 204.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x20 {
                u1 = 204.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 272.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 272.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 340.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if 0x27 < cycle {
                u1 = 340.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 408.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u1 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u0 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            top = (y + z) - 88.0;
            bottom = top + 118.0;
            cycle = substate % 0x1e;
            left = 36.5;
            if cycle < 0xf {
                left = 28.5;
            }
            left = x - left;
            right = left + 65.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            top = (y + z) - 88.0;
            bottom = top + 1.2e+02;
            cycle = substate % 0x1e;
            left = x - 35.5;
            right = left + 71.0;
            if cycle < 5 {
                u1 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u1 = 672.5 / sheet_w;
            u0 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 20;
        }
        10 => {
            left = x - 4e+01;
            top = (y + z) - 65.0;
            right = left + 68.0;
            bottom = top + 82.0;
            u1 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u0 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 20;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 483.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 546.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 20;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u0 = 672.5 / sheet_w;
            u1 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 20;
        }
        21 => {
            sheet = 20;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        22 => {
            sheet = 20;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        23 => {
            sheet = 20;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u1 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        24 => {
            sheet = 20;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u1 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        25 => {
            sheet = 20;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        26 => {
            sheet = 20;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        27 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        28 => {
            sheet = 20;
            if substate < 1 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 5 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 4 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 1 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 5 {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 8 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        30 => {
            left = ((x - 34.0) - 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u1 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u0 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = ((x - 34.0) + 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u0 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u1 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 20;
            u1 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u0 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        33 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 20;
            u1 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u0 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 57.5) + 25.0;
                top = ((y + z) - 1e+02) - 7.0;
                right = left + 115.0;
                bottom = top + 1.2e+02;
                sheet = 30;
            } else {
                left = (x - 58.0) - 2e+01;
                top = ((y + z) - 105.0) - 5.0;
                right = left + 119.0;
                bottom = top + 125.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 116.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 9 {
                u1 = 116.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 232.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 232.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 348.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 348.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 464.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 120.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 120.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 240.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 240.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 360.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x19 {
                u1 = 360.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 480.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 480.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 600.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 600.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 720.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            }
        }
        40 | 70 | 100 | 140 => {
            if substate < 0xb {
                left = (x - 63.0) + 15.0;
                top = ((y + z) - 8e+01) - 8.0;
                right = left + 126.0;
                bottom = top + 103.0;
                sheet = 30;
            } else {
                left = (x - 68.5) - 3e+01;
                top = ((y + z) - 8e+01) - 1e+01;
                right = left + 137.0;
                bottom = top + 104.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 475.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 602.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 7 {
                u1 = 602.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 729.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 9 {
                u1 = 729.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 856.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 856.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 983.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 138.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 138.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 276.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 276.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 414.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 552.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 552.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 690.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if 0x14 < substate {
                u1 = 690.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 828.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 48.0) + 24.0;
                top = ((y + z) - 104.0) - 9.0;
                right = left + 96.0;
                bottom = top + 132.0;
                sheet = 30;
            } else {
                left = (x - 71.5) - 2e+01;
                top = ((y + z) - 104.0) - 1e+01;
                right = left + 143.0;
                bottom = top + 137.0;
                sheet = 20;
            }
            if substate < 6 {
                u1 = 0.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 97.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 10 {
                u1 = 97.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 194.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 194.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 291.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 291.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 388.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 144.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 144.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 288.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 288.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 432.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 432.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 576.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 576.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 720.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 720.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 864.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            }
        }
        43 => {
            if substate < 0x10 {
                left = x - 6e+01;
                top = ((y + z) - 1e+02) - 2e+01;
                right = left + 1.2e+02;
                bottom = top + 136.0;
                sheet = 30;
            } else {
                left = (x - 83.5) - 15.0;
                top = ((y + z) - 1e+02) + 2e+01;
                right = left + 167.0;
                bottom = top + 133.0;
                sheet = 20;
            }
            if substate < 3 {
                u1 = 464.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 585.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 9 {
                u1 = 585.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 706.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 706.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 827.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 827.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 948.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 168.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 168.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 336.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 336.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 504.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 504.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 672.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 840.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 840.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 1008.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 5e+01;
                top = (y + z) - (1.0 - z * 0.005) * 95.0;
                right = (1.0 - z * 0.005) * 127.0 + left;
                bottom = (1.0 - z * 0.005) * 107.0 + top;
                sheet = 30;
            } else {
                left = x - (1.0 - z * 0.005) * 9e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 21;
            }
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 128.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 7 {
                u1 = 128.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 256.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 10 {
                u1 = 256.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 384.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 384.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 512.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 137.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 137.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 274.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 274.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 411.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 411.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 548.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x16 {
                u1 = 548.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 685.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if 0x15 < substate {
                u1 = 685.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 822.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 34.5;
            top = ((y + z) - 68.0) - 8.0;
            right = left + 69.0;
            bottom = top + 88.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 70.5 / sheet_w;
            v1 = 89.5 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = (x - 27.0) + 5.0;
            top = (y + z) - 78.0;
            right = left + 54.0;
            bottom = top + 108.0;
            if substate < 3 {
                u1 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 961.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 1016.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if 0xc < substate {
                u1 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = (x - 4e+01) + 5.0;
            top = ((y + z) - 8e+01) - 5.0;
            right = left + 8e+01;
            bottom = top + 102.0;
            sheet = 30;
            cycle = substate % 0x33;
            v0 = 0.5 / sheet_h;
            v1 = 103.5 / sheet_h;
            if cycle < 0xb {
                u1 = 70.5 / sheet_w;
                u0 = 151.5 / sheet_w;
            } else if cycle < 0x15 {
                u1 = 151.5 / sheet_w;
                u0 = 232.5 / sheet_w;
            } else if cycle < 0x1f {
                u1 = 232.5 / sheet_w;
                u0 = 313.5 / sheet_w;
            } else if cycle < 0x29 {
                u1 = 313.5 / sheet_w;
                u0 = 394.5 / sheet_w;
            } else if 0x28 < cycle {
                u1 = 394.5 / sheet_w;
                u0 = 475.5 / sheet_w;
            }
        }
        53 => {
            left = ((x - 27.0) + 5.0) - jitter_x;
            top = ((y + z) - 78.0) - jitter_y;
            right = left + 54.0;
            bottom = top + 108.0;
            u1 = 961.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 1016.5 / sheet_w;
            v1 = 109.5 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 108.0;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 118.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u1 = 388.5 / sheet_w;
                u0 = 469.5 / sheet_w;
            } else if cycle == 2 {
                u1 = 469.5 / sheet_w;
                u0 = 550.5 / sheet_w;
            } else {
                u1 = 550.5 / sheet_w;
                u0 = 631.5 / sheet_w;
            }
            v0 = 241.5 / sheet_h;
            v1 = 360.5 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 54.5;
            top = (y + z) - 7e+01;
            right = left + 109.0;
            bottom = top + 96.0;
            sheet = 30;
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 111.5 / sheet_w;
            } else if substate < 10 {
                u1 = 111.5 / sheet_w;
                u0 = 221.5 / sheet_w;
            } else if substate < 0xf {
                u1 = 221.5 / sheet_w;
                u0 = 331.5 / sheet_w;
            } else {
                u1 = 331.5 / sheet_w;
                u0 = 441.5 / sheet_w;
            }
            v0 = 479.5 / sheet_h;
            v1 = 577.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                u0 = 121.5 / sheet_w;
            } else if substate < 7 {
                u1 = 121.5 / sheet_w;
                u0 = 242.5 / sheet_w;
            } else if substate < 0xd {
                u1 = 242.5 / sheet_w;
                u0 = 363.5 / sheet_w;
            } else if substate < 0x13 {
                u1 = 363.5 / sheet_w;
                u0 = 484.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u1 = 484.5 / sheet_w;
                    u0 = 605.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u1 = 605.5 / sheet_w;
                    u0 = 726.5 / sheet_w;
                } else {
                    u1 = 726.5 / sheet_w;
                    u0 = 847.5 / sheet_w;
                }
            }
            sheet = 20;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 62.5;
            top = (y + z) - (1.0 - z * 0.005) * 35.0;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 6e+01 + top;
            if substate < 3 {
                u1 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate == 3 {
                u1 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if substate < 7 {
                u1 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if 10 < substate {
                u1 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            }
            sheet = 20;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 6e+01) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 85.0) - jitter_y;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 121.5 / sheet_w;
            sheet = 20;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        110 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        111 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        112 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        113 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        114 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        115 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        116 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        117 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        200 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u1 = 822.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 886.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 21;
        }
        201 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u1 = 886.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 950.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 21;
        }
        202 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u1 = 950.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 1014.5 / sheet_w;
            v1 = 116.5 / sheet_h;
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

/// Transcrit de `FUN_0070c220` par `Tools/gen_body_sprites.py`.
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
            left = x - 33.5;
            top = (y + z) - 84.0;
            right = left + 67.0;
            bottom = top + 114.0;
            cycle = substate % 0x30;
            if cycle < 8 {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 68.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 68.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 136.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x18 {
                u0 = 136.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 204.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x20 {
                u0 = 204.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 272.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x28 {
                u0 = 272.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 340.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if 0x27 < cycle {
                u0 = 340.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 408.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u1 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u0 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            top = (y + z) - 88.0;
            bottom = top + 118.0;
            cycle = substate % 0x1e;
            left = 36.5;
            if cycle < 0xf {
                left = 28.5;
            }
            left = x - left;
            right = left + 65.0;
            if cycle < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            top = (y + z) - 88.0;
            bottom = top + 1.2e+02;
            cycle = substate % 0x1e;
            left = x - 35.5;
            right = left + 71.0;
            if cycle < 5 {
                u0 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u0 = 672.5 / sheet_w;
            u1 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 0;
        }
        10 => {
            left = x - 4e+01;
            top = (y + z) - 65.0;
            right = left + 68.0;
            bottom = top + 82.0;
            u0 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u1 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 0;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 483.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 546.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 0;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u1 = 672.5 / sheet_w;
            u0 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 0;
        }
        21 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        22 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        23 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        24 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        25 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        26 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        27 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        28 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        30 => {
            left = ((x - 34.0) + 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u1 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u0 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = ((x - 34.0) - 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u0 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u1 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 0;
            u0 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u1 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        33 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 0;
            u0 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u1 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 57.5) - 25.0;
                top = ((y + z) - 1e+02) - 7.0;
                right = left + 115.0;
                bottom = top + 1.2e+02;
                sheet = 10;
            } else {
                left = (x - 58.0) + 2e+01;
                top = ((y + z) - 105.0) - 5.0;
                right = left + 119.0;
                bottom = top + 125.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 116.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 9 {
                u0 = 116.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 232.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 232.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 348.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 348.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u1 = 464.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 120.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 120.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 240.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 240.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 360.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x19 {
                u0 = 360.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 480.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 480.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 600.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 600.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u1 = 720.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            }
        }
        40 | 70 | 100 | 140 => {
            if substate < 0xb {
                left = (x - 63.0) - 15.0;
                top = ((y + z) - 8e+01) - 8.0;
                right = left + 126.0;
                bottom = top + 103.0;
                sheet = 10;
            } else {
                left = (x - 68.5) + 3e+01;
                top = ((y + z) - 8e+01) - 1e+01;
                right = left + 137.0;
                bottom = top + 104.0;
                sheet = 0;
            }
            if substate < 5 {
                u0 = 475.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 602.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 7 {
                u0 = 602.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 729.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 9 {
                u0 = 729.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 856.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 856.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 983.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 0.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 138.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 138.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 276.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xf {
                u0 = 276.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 414.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 552.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x15 {
                u0 = 552.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 690.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if 0x14 < substate {
                u0 = 690.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u1 = 828.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 48.0) - 24.0;
                top = ((y + z) - 104.0) - 9.0;
                right = left + 96.0;
                bottom = top + 132.0;
                sheet = 10;
            } else {
                left = (x - 71.5) + 2e+01;
                top = ((y + z) - 104.0) - 1e+01;
                right = left + 143.0;
                bottom = top + 137.0;
                sheet = 0;
            }
            if substate < 6 {
                u0 = 0.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 97.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 10 {
                u0 = 97.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 194.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 194.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 291.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 291.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u1 = 388.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 144.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 144.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 288.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 288.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 432.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 432.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 576.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 576.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 720.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 720.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u1 = 864.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            }
        }
        43 => {
            if substate < 0x10 {
                left = x - 6e+01;
                top = ((y + z) - 1e+02) - 2e+01;
                right = left + 1.2e+02;
                bottom = top + 136.0;
                sheet = 10;
            } else {
                left = (x - 83.5) + 15.0;
                top = ((y + z) - 1e+02) + 2e+01;
                right = left + 167.0;
                bottom = top + 133.0;
                sheet = 0;
            }
            if substate < 3 {
                u0 = 464.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 585.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 9 {
                u0 = 585.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 706.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 706.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 827.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 827.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u1 = 948.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 168.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x12 {
                u0 = 168.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 336.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 336.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 504.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x18 {
                u0 = 504.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x21 {
                u0 = 672.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 840.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if 0x20 < substate {
                u0 = 840.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u1 = 1008.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 7e+01;
                top = (y + z) - (1.0 - z * 0.005) * 95.0;
                right = (1.0 - z * 0.005) * 127.0 + left;
                bottom = (1.0 - z * 0.005) * 107.0 + top;
                sheet = 10;
            } else {
                left = x - (1.0 - z * 0.005) * 3e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 128.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 7 {
                u0 = 128.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 256.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 10 {
                u0 = 256.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 384.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 384.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u1 = 512.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 137.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 137.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 274.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 274.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 411.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x14 {
                u0 = 411.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 548.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x16 {
                u0 = 548.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 685.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if 0x15 < substate {
                u0 = 685.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 822.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 34.5;
            top = ((y + z) - 68.0) - 8.0;
            right = left + 69.0;
            bottom = top + 88.0;
            u0 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 70.5 / sheet_w;
            v1 = 89.5 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = (x - 27.0) - 5.0;
            top = (y + z) - 78.0;
            right = left + 54.0;
            bottom = top + 108.0;
            if substate < 3 {
                u0 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if substate < 0xd {
                u0 = 961.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 1016.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if 0xc < substate {
                u0 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = (x - 4e+01) - 5.0;
            top = ((y + z) - 8e+01) - 5.0;
            right = left + 8e+01;
            bottom = top + 102.0;
            sheet = 10;
            cycle = substate % 0x33;
            v0 = 0.5 / sheet_h;
            v1 = 103.5 / sheet_h;
            if cycle < 0xb {
                u0 = 70.5 / sheet_w;
                u1 = 151.5 / sheet_w;
            } else if cycle < 0x15 {
                u0 = 151.5 / sheet_w;
                u1 = 232.5 / sheet_w;
            } else if cycle < 0x1f {
                u0 = 232.5 / sheet_w;
                u1 = 313.5 / sheet_w;
            } else if cycle < 0x29 {
                u0 = 313.5 / sheet_w;
                u1 = 394.5 / sheet_w;
            } else if 0x28 < cycle {
                u0 = 394.5 / sheet_w;
                u1 = 475.5 / sheet_w;
            }
        }
        53 => {
            left = ((x - 27.0) - 5.0) - jitter_x;
            top = ((y + z) - 78.0) - jitter_y;
            right = left + 54.0;
            bottom = top + 108.0;
            u0 = 961.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 1016.5 / sheet_w;
            v1 = 109.5 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 108.0;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 118.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u0 = 388.5 / sheet_w;
                u1 = 469.5 / sheet_w;
            } else if cycle == 2 {
                u0 = 469.5 / sheet_w;
                u1 = 550.5 / sheet_w;
            } else {
                u0 = 550.5 / sheet_w;
                u1 = 631.5 / sheet_w;
            }
            v0 = 241.5 / sheet_h;
            v1 = 360.5 / sheet_h;
            sheet = 10;
        }
        59 => {
            left = x - 54.5;
            top = (y + z) - 7e+01;
            right = left + 109.0;
            bottom = top + 96.0;
            sheet = 10;
            if substate < 5 {
                u0 = 0.5 / sheet_w;
                u1 = 111.5 / sheet_w;
            } else if substate < 10 {
                u0 = 111.5 / sheet_w;
                u1 = 221.5 / sheet_w;
            } else if substate < 0xf {
                u0 = 221.5 / sheet_w;
                u1 = 331.5 / sheet_w;
            } else {
                u0 = 331.5 / sheet_w;
                u1 = 441.5 / sheet_w;
            }
            v0 = 479.5 / sheet_h;
            v1 = 577.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            if substate < 4 {
                u0 = 0.5 / sheet_w;
                u1 = 121.5 / sheet_w;
            } else if substate < 7 {
                u0 = 121.5 / sheet_w;
                u1 = 242.5 / sheet_w;
            } else if substate < 0xd {
                u0 = 242.5 / sheet_w;
                u1 = 363.5 / sheet_w;
            } else if substate < 0x13 {
                u0 = 363.5 / sheet_w;
                u1 = 484.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u0 = 484.5 / sheet_w;
                    u1 = 605.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u0 = 605.5 / sheet_w;
                    u1 = 726.5 / sheet_w;
                } else {
                    u0 = 726.5 / sheet_w;
                    u1 = 847.5 / sheet_w;
                }
            }
            sheet = 0;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 62.5;
            top = (y + z) - (1.0 - z * 0.005) * 35.0;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 6e+01 + top;
            if substate < 3 {
                u0 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate == 3 {
                u0 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if substate < 7 {
                u0 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if 10 < substate {
                u0 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u1 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            }
            sheet = 0;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 6e+01) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 85.0) - jitter_y;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            u0 = 0.5 / sheet_w;
            u1 = 121.5 / sheet_w;
            sheet = 0;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        110 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        111 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        112 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        113 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        114 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        115 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        116 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        117 => {
            sheet = 0;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u0 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        200 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u0 = 822.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 886.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 1;
        }
        201 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u0 = 886.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 950.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 1;
        }
        202 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u0 = 950.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u1 = 1014.5 / sheet_w;
            v1 = 116.5 / sheet_h;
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

/// Transcrit de `FUN_00716280` par `Tools/gen_body_sprites.py`.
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
            left = x - 33.5;
            top = (y + z) - 84.0;
            right = left + 67.0;
            bottom = top + 114.0;
            cycle = substate % 0x30;
            if cycle < 8 {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 68.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 68.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 136.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x18 {
                u1 = 136.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 204.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x20 {
                u1 = 204.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 272.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if cycle < 0x28 {
                u1 = 272.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 340.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            } else if 0x27 < cycle {
                u1 = 340.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 408.5 / sheet_w;
                v1 = 114.5 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u0 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u0 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u0 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u1 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 41.0;
            top = (y + z) - 84.0;
            right = left + 82.0;
            bottom = top + 99.0;
            cycle = substate % 0x1e;
            if cycle < 5 {
                u1 = 408.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 491.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 491.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 574.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 574.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 657.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x14 {
                u1 = 657.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 740.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if cycle < 0x19 {
                u1 = 740.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 823.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            } else if 0x18 < cycle {
                u1 = 823.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 906.5 / sheet_w;
                v1 = 100.5 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            top = (y + z) - 88.0;
            bottom = top + 118.0;
            cycle = substate % 0x1e;
            left = 36.5;
            if cycle < 0xf {
                left = 28.5;
            }
            left = x - left;
            right = left + 65.0;
            if cycle < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 0.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 66.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 66.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 132.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 132.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 198.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            top = (y + z) - 88.0;
            bottom = top + 1.2e+02;
            cycle = substate % 0x1e;
            left = x - 35.5;
            right = left + 71.0;
            if cycle < 5 {
                u1 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 10 {
                u1 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0xf {
                u1 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x14 {
                u0 = 198.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 270.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if cycle < 0x19 {
                u0 = 270.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 342.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            } else if 0x18 < cycle {
                u0 = 342.5 / sheet_w;
                v0 = 115.5 / sheet_h;
                u1 = 414.5 / sheet_w;
                v1 = 234.5 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u1 = 672.5 / sheet_w;
            u0 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 20;
        }
        10 => {
            left = x - 4e+01;
            top = (y + z) - 65.0;
            right = left + 68.0;
            bottom = top + 82.0;
            u1 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u0 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 20;
        }
        11 | 14 | 15 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 483.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 546.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 20;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u0 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u0 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u1 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 31.0;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 62.0 + left;
            bottom = (1.0 - z * 0.005) * 95.0 + top;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 546.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 609.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            } else if 0xf < substate {
                u1 = 609.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 196.5 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 7e+01 + left;
            bottom = (1.0 - z * 0.005) * 109.0 + top;
            v0 = 100.5 / sheet_h;
            v1 = 210.5 / sheet_h;
            rng.next_u15();
            u0 = 672.5 / sheet_w;
            u1 = 743.5 / sheet_w;
            cycle = 2;
            sheet = 20;
        }
        21 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        22 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        23 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        24 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        25 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        26 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        27 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) - 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        28 => {
            sheet = 20;
            if substate < 2 {
                left = x - 4e+01;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 6 {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 5 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 6 {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 9 {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0xb < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        30 => {
            left = ((x - 34.0) + 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u0 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u1 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = ((x - 34.0) - 6.0) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 82.0;
            u1 = 414.5 / sheet_w;
            v0 = 100.5 / sheet_h;
            u0 = 483.5 / sheet_w;
            v1 = 183.5 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 20;
            u1 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u0 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        33 => {
            left = ((x - 83.5) + 15.0) - jitter_x;
            top = (((y + z) - 1e+02) + 2e+01) - jitter_y;
            right = left + 167.0;
            bottom = top + 133.0;
            sheet = 20;
            u1 = 840.5 / sheet_w;
            v0 = 684.5 / sheet_h;
            u0 = 1008.5 / sheet_w;
            v1 = 818.5 / sheet_h;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = (x - 57.5) + 25.0;
                top = ((y + z) - 1e+02) - 7.0;
                right = left + 115.0;
                bottom = top + 1.2e+02;
                sheet = 30;
            } else {
                left = (x - 58.0) - 2e+01;
                top = ((y + z) - 105.0) - 5.0;
                right = left + 119.0;
                bottom = top + 125.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 116.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 9 {
                u1 = 116.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 232.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 232.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 348.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 348.5 / sheet_w;
                v0 = 103.5 / sheet_h;
                u0 = 464.5 / sheet_w;
                v1 = 224.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 120.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 120.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 240.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 240.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 360.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x19 {
                u1 = 360.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 480.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 480.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 600.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 600.5 / sheet_w;
                v0 = 558.5 / sheet_h;
                u0 = 720.5 / sheet_w;
                v1 = 684.5 / sheet_h;
            }
        }
        40 | 70 | 100 | 140 => {
            if substate < 0xb {
                left = (x - 63.0) + 15.0;
                top = ((y + z) - 8e+01) - 8.0;
                right = left + 126.0;
                bottom = top + 103.0;
                sheet = 30;
            } else {
                left = (x - 68.5) - 3e+01;
                top = ((y + z) - 8e+01) - 1e+01;
                right = left + 137.0;
                bottom = top + 104.0;
                sheet = 20;
            }
            if substate < 5 {
                u1 = 475.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 602.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 7 {
                u1 = 602.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 729.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 9 {
                u1 = 729.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 856.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 856.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 983.5 / sheet_w;
                v1 = 104.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 0.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 138.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 138.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 276.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0xf {
                u1 = 276.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 414.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 414.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 552.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if substate < 0x15 {
                u1 = 552.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 690.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            } else if 0x14 < substate {
                u1 = 690.5 / sheet_w;
                v0 = 453.5 / sheet_h;
                u0 = 828.5 / sheet_w;
                v1 = 558.5 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = (x - 48.0) + 24.0;
                top = ((y + z) - 104.0) - 9.0;
                right = left + 96.0;
                bottom = top + 132.0;
                sheet = 30;
            } else {
                left = (x - 71.5) - 2e+01;
                top = ((y + z) - 104.0) - 1e+01;
                right = left + 143.0;
                bottom = top + 137.0;
                sheet = 20;
            }
            if substate < 6 {
                u1 = 0.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 97.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 10 {
                u1 = 97.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 194.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 194.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 291.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 291.5 / sheet_w;
                v0 = 224.5 / sheet_h;
                u0 = 388.5 / sheet_w;
                v1 = 357.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 144.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 144.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 288.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 288.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 432.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 432.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 576.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 576.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 720.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 720.5 / sheet_w;
                v0 = 818.5 / sheet_h;
                u0 = 864.5 / sheet_w;
                v1 = 956.5 / sheet_h;
            }
        }
        43 => {
            if substate < 0x10 {
                left = x - 6e+01;
                top = ((y + z) - 1e+02) - 2e+01;
                right = left + 1.2e+02;
                bottom = top + 136.0;
                sheet = 30;
            } else {
                left = (x - 83.5) - 15.0;
                top = ((y + z) - 1e+02) + 2e+01;
                right = left + 167.0;
                bottom = top + 133.0;
                sheet = 20;
            }
            if substate < 3 {
                u1 = 464.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 585.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 9 {
                u1 = 585.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 706.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 706.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 827.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 827.5 / sheet_w;
                v0 = 104.5 / sheet_h;
                u0 = 948.5 / sheet_w;
                v1 = 241.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 0.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 168.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x12 {
                u1 = 168.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 336.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 336.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 504.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x18 {
                u1 = 504.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 672.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if substate < 0x21 {
                u1 = 672.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 840.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            } else if 0x20 < substate {
                u1 = 840.5 / sheet_w;
                v0 = 684.5 / sheet_h;
                u0 = 1008.5 / sheet_w;
                v1 = 818.5 / sheet_h;
            }
        }
        45 | 46 | 71 | 120 | 150 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 5e+01;
                top = (y + z) - (1.0 - z * 0.005) * 95.0;
                right = (1.0 - z * 0.005) * 127.0 + left;
                bottom = (1.0 - z * 0.005) * 107.0 + top;
                sheet = 30;
            } else {
                left = x - (1.0 - z * 0.005) * 9e+01;
                top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
                right = (1.0 - z * 0.005) * 136.0 + left;
                bottom = (1.0 - z * 0.005) * 122.0 + top;
                sheet = 21;
            }
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 128.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 7 {
                u1 = 128.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 256.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 10 {
                u1 = 256.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 384.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xc {
                u1 = 384.5 / sheet_w;
                v0 = 360.5 / sheet_h;
                u0 = 512.5 / sheet_w;
                v1 = 468.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 0.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 137.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 137.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 274.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x10 {
                u1 = 274.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 411.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x14 {
                u1 = 411.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 548.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if substate < 0x16 {
                u1 = 548.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 685.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            } else if 0x15 < substate {
                u1 = 685.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 822.5 / sheet_w;
                v1 = 123.5 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 34.5;
            top = ((y + z) - 68.0) - 8.0;
            right = left + 69.0;
            bottom = top + 88.0;
            u1 = 0.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 70.5 / sheet_w;
            v1 = 89.5 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = (x - 27.0) + 5.0;
            top = (y + z) - 78.0;
            right = left + 54.0;
            bottom = top + 108.0;
            if substate < 3 {
                u1 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if substate < 0xd {
                u1 = 961.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 1016.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            } else if 0xc < substate {
                u1 = 906.5 / sheet_w;
                v0 = 0.5 / sheet_h;
                u0 = 961.5 / sheet_w;
                v1 = 109.5 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = (x - 4e+01) + 5.0;
            top = ((y + z) - 8e+01) - 5.0;
            right = left + 8e+01;
            bottom = top + 102.0;
            sheet = 30;
            cycle = substate % 0x33;
            v0 = 0.5 / sheet_h;
            v1 = 103.5 / sheet_h;
            if cycle < 0xb {
                u1 = 70.5 / sheet_w;
                u0 = 151.5 / sheet_w;
            } else if cycle < 0x15 {
                u1 = 151.5 / sheet_w;
                u0 = 232.5 / sheet_w;
            } else if cycle < 0x1f {
                u1 = 232.5 / sheet_w;
                u0 = 313.5 / sheet_w;
            } else if cycle < 0x29 {
                u1 = 313.5 / sheet_w;
                u0 = 394.5 / sheet_w;
            } else if 0x28 < cycle {
                u1 = 394.5 / sheet_w;
                u0 = 475.5 / sheet_w;
            }
        }
        53 => {
            left = ((x - 27.0) + 5.0) - jitter_x;
            top = ((y + z) - 78.0) - jitter_y;
            right = left + 54.0;
            bottom = top + 108.0;
            u1 = 961.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 1016.5 / sheet_w;
            v1 = 109.5 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 108.0;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 118.0 + top;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 2 {
                u1 = 388.5 / sheet_w;
                u0 = 469.5 / sheet_w;
            } else if cycle == 2 {
                u1 = 469.5 / sheet_w;
                u0 = 550.5 / sheet_w;
            } else {
                u1 = 550.5 / sheet_w;
                u0 = 631.5 / sheet_w;
            }
            v0 = 241.5 / sheet_h;
            v1 = 360.5 / sheet_h;
            sheet = 30;
        }
        59 => {
            left = x - 54.5;
            top = (y + z) - 7e+01;
            right = left + 109.0;
            bottom = top + 96.0;
            sheet = 30;
            if substate < 5 {
                u1 = 0.5 / sheet_w;
                u0 = 111.5 / sheet_w;
            } else if substate < 10 {
                u1 = 111.5 / sheet_w;
                u0 = 221.5 / sheet_w;
            } else if substate < 0xf {
                u1 = 221.5 / sheet_w;
                u0 = 331.5 / sheet_w;
            } else {
                u1 = 331.5 / sheet_w;
                u0 = 441.5 / sheet_w;
            }
            v0 = 479.5 / sheet_h;
            v1 = 577.5 / sheet_h;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 85.0;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            if substate < 4 {
                u1 = 0.5 / sheet_w;
                u0 = 121.5 / sheet_w;
            } else if substate < 7 {
                u1 = 121.5 / sheet_w;
                u0 = 242.5 / sheet_w;
            } else if substate < 0xd {
                u1 = 242.5 / sheet_w;
                u0 = 363.5 / sheet_w;
            } else if substate < 0x13 {
                u1 = 363.5 / sheet_w;
                u0 = 484.5 / sheet_w;
            } else if 0x12 < substate {
                if substate % 3 == 2 {
                    u1 = 484.5 / sheet_w;
                    u0 = 605.5 / sheet_w;
                } else if substate % 3 == 1 {
                    u1 = 605.5 / sheet_w;
                    u0 = 726.5 / sheet_w;
                } else {
                    u1 = 726.5 / sheet_w;
                    u0 = 847.5 / sheet_w;
                }
            }
            sheet = 20;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 62.5;
            top = (y + z) - (1.0 - z * 0.005) * 35.0;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 6e+01 + top;
            if substate < 3 {
                u1 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate == 3 {
                u1 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if substate < 7 {
                u1 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 886.5 / sheet_w;
                v0 = 170.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 231.5 / sheet_h;
            } else if 10 < substate {
                u1 = 886.5 / sheet_w;
                v0 = 109.5 / sheet_h;
                u0 = 1012.5 / sheet_w;
                v1 = 170.5 / sheet_h;
            }
            sheet = 20;
        }
        98 | 99 => {
            left = (x - (1.0 - z * 0.005) * 6e+01) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 85.0) - jitter_y;
            right = (1.0 - z * 0.005) * 1.2e+02 + left;
            bottom = (1.0 - z * 0.005) * 105.0 + top;
            v0 = 347.5 / sheet_h;
            v1 = 453.5 / sheet_h;
            u1 = 0.5 / sheet_w;
            u0 = 121.5 / sheet_w;
            sheet = 20;
            fade = ((10 - substate) as f64 * 0.1) as f32;
        }
        110 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        111 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 0.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 104.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        112 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 104.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 208.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        113 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 208.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 312.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        114 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        115 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u0 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u1 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u0 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u0 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u0 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u1 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        116 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = x - 51.5;
                top = ((y + z) - 85.0) + (substate as f32);
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 312.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 416.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        117 => {
            sheet = 20;
            if substate < 2 {
                left = (x - 34.0) - 6.0;
                top = (y + z) - 65.0;
                right = left + 68.0;
                bottom = top + 82.0;
            } else if substate < 0xb {
                left = (x - 51.5) + 1e+01;
                top = ((y + z) - 85.0) + (substate as f32) + 1e+01;
                right = left + 103.0;
                bottom = top + 1.1e+02;
            } else if 10 < substate {
                left = x - 60.5;
                top = (y + z) - 64.0;
                right = left + 121.0;
                bottom = top + 89.0;
            }
            if substate < 2 {
                u1 = 414.5 / sheet_w;
                v0 = 100.5 / sheet_h;
                u0 = 483.5 / sheet_w;
                v1 = 183.5 / sheet_h;
            } else if substate < 0xb {
                u1 = 416.5 / sheet_w;
                v0 = 236.5 / sheet_h;
                u0 = 520.5 / sheet_w;
                v1 = 347.5 / sheet_h;
            } else if substate < 0xe {
                u1 = 520.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 642.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if substate < 0x11 {
                u1 = 642.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 764.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            } else if 0x10 < substate {
                u1 = 764.5 / sheet_w;
                v0 = 210.5 / sheet_h;
                u0 = 886.5 / sheet_w;
                v1 = 300.5 / sheet_h;
            }
        }
        200 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u1 = 822.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 886.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 21;
        }
        201 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u1 = 886.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 950.5 / sheet_w;
            v1 = 116.5 / sheet_h;
            sheet = 21;
        }
        202 => {
            left = x - 31.5;
            top = (y + z) - 9e+01;
            right = left + 63.0;
            bottom = top + 115.0;
            u1 = 950.5 / sheet_w;
            v0 = 0.5 / sheet_h;
            u0 = 1014.5 / sheet_w;
            v1 = 116.5 / sheet_h;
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
