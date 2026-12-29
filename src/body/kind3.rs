//! Le corps de la sorte 3 : `FUN_00581590` (joueur 0), `FUN_0058aea0`
//! (joueur 1), et sa traînée, `FUN_005864e0` et `FUN_0058fdf0`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 3.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_00409cb0`, `FUN_00409d20`) :
/// ses feuilles `D`, et la quatrième de jet, que le jeu lui prête.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "D_00.ghp",
        1 => "D_01.ghp",
        2 => "D_02.ghp",
        3 => "J_03.ghp",
        10 => "D_10.ghp",
        0x0f => "CUT_IN_D.ghp",
        0x14 => "D_00_2.ghp",
        0x15 => "D_01_2.ghp",
        0x16 => "D_02_2.ghp",
        0x17 => "J_03_2.ghp",
        0x1e => "D_10_2.ghp",
        0x23 => "CUT_IN_D_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_00581590` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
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
            left = x - 51.0;
            top = (y + z) - 86.0;
            right = left + 102.0;
            bottom = top + 109.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 103.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 103.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0xf {
                u0 = 206.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 309.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x14 {
                u0 = 309.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x19 {
                u0 = 412.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 515.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x1e {
                u0 = 515.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x23 {
                u0 = 618.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 721.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x28 {
                u0 = 721.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 824.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x2d {
                u0 = 824.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 927.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if 0x2c < substate {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 103.0 / sheet_w;
                v1 = 2.2e+02 / sheet_h;
            }
            sheet = 0;
        }
        1 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u1 = 104.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u1 = 213.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 322.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 322.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 431.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 431.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 5.4e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 5.4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 649.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 649.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 758.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 867.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 976.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = -1.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 108.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 0;
        }
        2 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u0 = 105.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u0 = 214.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 323.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 323.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 432.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 432.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 541.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 541.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 6.5e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.5e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 759.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 868.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 977.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 0.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 109.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 0;
        }
        3 | 5 | 6 => {
            left = x - 6e+01;
            top = (y + z) - 1e+02;
            right = left + 121.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u0 = 218.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 3.4e+02 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 10 {
                u0 = 3.4e+02 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 462.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 462.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 584.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 706.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 706.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 828.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 828.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 9.5e+02 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 0.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 122.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 122.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 244.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 244.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 366.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 488.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 0;
        }
        4 | 7 | 8 => {
            left = x - 63.0;
            top = (y + z) - 84.0;
            right = left + 125.0;
            bottom = top + 122.0;
            if substate < 5 {
                u0 = 4.9e+02 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 10 {
                u0 = 616.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 742.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 742.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 868.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 994.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 0.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 126.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 126.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 252.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 252.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 378.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 378.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 504.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 6.3e+02 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 6.3e+02 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 756.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u0 = 835.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 919.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 35.0;
            top = (y + z) - 76.0;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 8e+01 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u0 = 8e+01 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 1.6e+02 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 39.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 79.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u1 = 79.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 159.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u1 = 834.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 918.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 58.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u1 = 1.6e+02 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 264.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u0 = 1.6e+02 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 264.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 53.0;
                    top = ((y + z) - 1e+02) + (substate as f32);
                    right = left + 106.0;
                    bottom = top + 125.0;
                    u0 = 444.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 551.0 / sheet_w;
                    v1 = 739.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 48.0;
                    top = ((y + z) - 85.0) + (substate as f32);
                    right = left + 96.0;
                    bottom = top + 99.0;
                    u0 = 551.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 648.0 / sheet_w;
                    v1 = 713.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 43.0;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u1 = 263.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 5e+01;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u0 = 264.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u1 = 357.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 443.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 4e+01;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u0 = 358.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 444.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 35.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 47.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 94.0;
            bottom = top + 98.0;
            u0 = 8.5e+02 / sheet_w;
            v0 = 613.0 / sheet_h;
            u1 = 945.0 / sheet_w;
            v1 = 712.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 43.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 86.0;
            bottom = top + 101.0;
            u0 = 0.0 / sheet_w;
            v0 = 7.3e+02 / sheet_h;
            u1 = 87.0 / sheet_w;
            v1 = 832.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 7e+01;
            top = (y + z) - 84.0;
            right = left + 184.0;
            bottom = top + 112.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 185.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 3.7e+02 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 555.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 185.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 3.7e+02 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 555.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if 0x1a < substate {
                u0 = 7.4e+02 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 925.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            }
        }
        40 | 70 | 100 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 86.0;
            top = (y + z) - 114.0;
            right = left + 228.0;
            bottom = top + 1.4e+02;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 229.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 7 {
                u0 = 229.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 458.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 9 {
                u0 = 458.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 687.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 687.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 916.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 87.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 316.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0xf {
                u0 = 316.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 545.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u0 = 545.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 774.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x17 {
                u0 = 774.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 1003.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if 0x16 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 229.0 / sheet_w;
                v1 = 1021.0 / sheet_h;
            }
        }
        42 => {
            left = x - 7e+01;
            top = (y + z) - 106.0;
            right = left + 182.0;
            bottom = top + 1.4e+02;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 183.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 9 {
                u0 = 183.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 366.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 549.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 549.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 732.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 183.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 183.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 366.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 549.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 549.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 732.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if 0x1a < substate {
                u0 = 732.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 915.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            }
        }
        43 => {
            left = x - 8e+01;
            top = (y + z) - 1.1e+02;
            right = left + 183.0;
            bottom = top + 152.0;
            if substate < 0x12 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 184.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 368.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 368.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 552.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 736.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 0.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 184.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 368.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 368.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 552.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 736.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 736.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 9.2e+02 / sheet_w;
                v1 = 433.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 101 | 150 => {
            left = x - (1.0 - z * 0.005) * 1e+02;
            top = (y + z) - (1.0 - z * 0.005) * 1.4e+02;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            if substate < 0xc {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 197.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 7 {
                u0 = 197.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 394.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 10 {
                u0 = 394.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 591.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 591.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 788.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 197.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 197.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 394.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 394.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 591.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 591.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 788.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 788.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 985.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
            left = x - 55.5;
            top = (y + z) - 9e+01;
            right = left + 117.0;
            bottom = top + 122.0;
            if substate < 8 {
                u0 = 4e+02 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u1 = 518.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 7 < substate {
                u0 = 518.0 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 10;
        }
        49 | 52 => {
            left = x - 5e+01;
            top = (y + z) - 7e+01;
            right = left + 95.0;
            bottom = top + 85.0;
            u0 = 312.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 408.0 / sheet_w;
            v1 = 86.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            if substate < 5 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 749.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 749.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 848.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 6.5e+02 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 749.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 6e+01;
            top = (y + z) - 78.0;
            right = left + 103.0;
            bottom = top + 96.0;
            cycle = substate % 0x18;
            if cycle < 8 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 104.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 104.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if 0xf < cycle {
                u0 = 208.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            u0 = 749.0;
            u1 = 848.0;
            if substate < 3 {
                u0 = 6.5e+02;
                u1 = 749.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 613.0 / sheet_h;
            v1 = 726.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 45.0;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            u0 = 509.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 5.9e+02 / sheet_w;
            v1 = 92.0 / sheet_h;
            sheet = 10;
        }
        56 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 99.0;
                bottom = top + 93.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u1 = 779.0 / sheet_w;
                v0 = 94.0 / sheet_h;
                u0 = 8.8e+02 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        57 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 92.0;
                bottom = top + 102.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u0 = 787.0 / sheet_w;
                v0 = 1.9e+02 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 292.0 / sheet_h;
            } else if substate < 8 {
                u0 = 787.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 394.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        58 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 92.0;
                bottom = top + 102.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u0 = 787.0 / sheet_w;
                v1 = 189.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v0 = 291.0 / sheet_h;
            } else if substate < 8 {
                u0 = 787.0 / sheet_w;
                v1 = 291.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v0 = 393.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 126.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 7 {
                u0 = 126.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 252.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 252.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 378.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 378.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 504.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 6.3e+02 / sheet_w;
                v1 = 694.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 45.0;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 3 {
                u0 = 754.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate == 3 {
                u0 = 6.3e+02 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 754.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 7 {
                u0 = 754.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 6.3e+02 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 754.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if 10 < substate {
                u0 = 754.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 35.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 0;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 1e+02) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.4e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            u0 = 788.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 985.0 / sheet_w;
            v1 = 164.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 1;
        }
        110 | 111 => {
            left = x - 6e+01;
            top = (y + z) - 1e+02;
            right = left + 193.0;
            bottom = top + 125.0;
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 10 {
                u0 = 194.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 388.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 582.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 582.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 776.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 776.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.7e+02 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 194.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x29 {
                u0 = 388.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 582.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x28 < substate {
                u0 = 582.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 776.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 2;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 148.0 + top;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 124.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 3 {
                u0 = 124.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 248.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 4 {
                u0 = 248.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 372.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 5 {
                u0 = 372.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 496.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 6 {
                u0 = 496.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 6.2e+02 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 7 {
                u0 = 6.2e+02 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 744.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 9 {
                u0 = 744.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 868.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 992.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if 10 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 124.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 2;
        }
        121 | 122 => {
            left = x - 6e+01;
            top = (y + z) - 1.1e+02;
            right = left + 123.0;
            bottom = top + 148.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 124.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 124.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 248.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 248.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 372.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 2;
        }
        140 => {
            left = x - 6e+01;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            sheet = 2;
            if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u1 = 118.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 10;
            } else if substate < 0x11 {
                u0 = 118.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u1 = 236.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 10;
            } else if substate < 0x15 {
                u0 = 236.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 10;
            } else if substate < 0x17 {
                u0 = 3.8e+02 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 498.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 616.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 734.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if 0x1a < substate {
                u0 = 734.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 852.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            }
        }
        141 => {
            left = x - 6e+01;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            cycle = substate % 4;
            v1 = 734.0;
            v0 = 572.0;
            u0 = 0.0;
            u1 = 118.0;
            if 0 < cycle {
                v1 = 572.0;
                v0 = 4.1e+02;
                u0 = 852.0;
                u1 = 9.7e+02;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            sheet = 2;
        }
        142 => {
            left = x - 6e+01;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 118.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 118.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 236.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 236.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 354.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 472.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 472.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 5.9e+02 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 5.9e+02 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x3d {
                u0 = 708.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 826.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if 0x3c < substate {
                u0 = 826.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 944.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            }
            sheet = 2;
        }
        200 => {
            left = x - 38.0;
            top = (y + z) - 9e+01;
            right = left + 77.0;
            bottom = top + 109.0;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u0 = 3.5e+02 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 1 {
                u0 = 428.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 506.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 2 {
                u0 = 506.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            }
            sheet = 0;
        }
        201 => {
            if substate < 5 {
                left = x - 35.0;
                top = (y + z) - 76.0;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if 4 < substate {
                left = x - 65.0;
                top = (y + z) - 54.5;
                right = left + 116.0;
                bottom = top + 81.0;
                u0 = 2.3e+02 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 347.0 / sheet_w;
                v1 = 962.0 / sheet_h;
            }
            sheet = 0;
        }
        202 => {
            left = x - 52.0;
            top = (y + z) - 115.0;
            right = left + 103.0;
            bottom = top + 1.4e+02;
            if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 104.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 104.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 208.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 312.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 416.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 5.2e+02 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 5.2e+02 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 624.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 728.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if 0x15 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u0 = 728.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u1 = 832.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 832.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u1 = 936.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else {
                    u0 = 9.2e+02 / sheet_w;
                    v0 = 559.0 / sheet_h;
                    u1 = 1024.0 / sheet_w;
                    v1 = 7e+02 / sheet_h;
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

/// Transcrit de `FUN_0058aea0` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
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
            left = x - 51.0;
            top = (y + z) - 86.0;
            right = left + 102.0;
            bottom = top + 109.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 102.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 102.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0xf {
                u1 = 205.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 308.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x14 {
                u1 = 308.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x19 {
                u1 = 411.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 514.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x1e {
                u1 = 514.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x23 {
                u1 = 617.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 7.2e+02 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x28 {
                u1 = 7.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 823.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x2d {
                u1 = 823.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 926.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if 0x2c < substate {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 102.0 / sheet_w;
                v1 = 2.2e+02 / sheet_h;
            }
            sheet = 20;
        }
        1 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u1 = 104.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u1 = 213.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 322.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 322.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 431.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 431.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 5.4e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 5.4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 649.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 649.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 758.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 867.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 976.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = -1.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 108.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 20;
        }
        2 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u0 = 105.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u0 = 214.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 323.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 323.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 432.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 432.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 541.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 541.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 6.5e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.5e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 759.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 868.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 977.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 0.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 109.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 20;
        }
        3 | 5 | 6 => {
            left = x - 61.0;
            top = (y + z) - 1e+02;
            right = left + 121.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u1 = 217.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 339.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 10 {
                u1 = 339.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 461.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 461.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 583.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 705.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 705.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 827.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 827.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 949.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = -1.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 121.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 121.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 243.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = 243.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 365.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 487.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 20;
        }
        4 | 7 | 8 => {
            left = x - 62.0;
            top = (y + z) - 84.0;
            right = left + 125.0;
            bottom = top + 122.0;
            if substate < 5 {
                u1 = 489.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 10 {
                u1 = 615.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 741.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 741.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 867.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 993.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = -1.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 125.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 125.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 251.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 251.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 377.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 377.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = 503.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 629.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 629.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 755.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 43.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u1 = 834.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 918.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 42.0;
            top = (y + z) - 76.0;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 39.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 79.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u1 = 79.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 159.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 8e+01 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u0 = 8e+01 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 1.6e+02 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 43.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u0 = 835.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 919.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 58.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u1 = 159.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 263.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 757.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 835.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u0 = 161.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 265.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 81.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 161.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 53.0;
                    top = ((y + z) - 1e+02) + (substate as f32);
                    right = left + 106.0;
                    bottom = top + 125.0;
                    u1 = 443.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 5.5e+02 / sheet_w;
                    v1 = 739.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 48.0;
                    top = ((y + z) - 85.0) + (substate as f32);
                    right = left + 96.0;
                    bottom = top + 99.0;
                    u1 = 5.5e+02 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 647.0 / sheet_w;
                    v1 = 713.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 43.0;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u1 = 263.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 5e+01;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u0 = 264.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u1 = 357.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 443.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 4e+01;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u0 = 358.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 444.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 35.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 47.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 94.0;
            bottom = top + 98.0;
            u1 = 849.0 / sheet_w;
            v0 = 613.0 / sheet_h;
            u0 = 944.0 / sheet_w;
            v1 = 712.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 43.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 86.0;
            bottom = top + 101.0;
            u1 = -1.0 / sheet_w;
            v0 = 7.3e+02 / sheet_h;
            u0 = 86.0 / sheet_w;
            v1 = 832.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 114.0;
            top = (y + z) - 84.0;
            right = left + 184.0;
            bottom = top + 112.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 184.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 369.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 369.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 554.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 184.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 3.7e+02 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 369.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 554.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if 0x1a < substate {
                u1 = 739.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 924.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            }
        }
        40 | 70 | 100 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 142.0;
            top = (y + z) - 114.0;
            right = left + 228.0;
            bottom = top + 1.4e+02;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 228.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 7 {
                u1 = 228.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 457.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 9 {
                u1 = 457.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 686.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 686.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 915.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 86.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 315.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0xf {
                u1 = 315.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 544.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u1 = 544.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 773.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x17 {
                u1 = 773.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 1002.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if 0x16 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 228.0 / sheet_w;
                v1 = 1021.0 / sheet_h;
            }
        }
        42 => {
            left = x - 112.0;
            top = (y + z) - 106.0;
            right = left + 182.0;
            bottom = top + 1.4e+02;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 182.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 9 {
                u1 = 182.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 365.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 548.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 548.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 731.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 182.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 182.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 365.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 548.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 548.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 731.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if 0x1a < substate {
                u1 = 731.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 914.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            }
        }
        43 => {
            left = x - 103.0;
            top = (y + z) - 1.1e+02;
            right = left + 183.0;
            bottom = top + 152.0;
            if substate < 0x12 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 183.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 367.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 367.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 551.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 735.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = -1.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 183.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 367.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 367.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 551.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 735.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 735.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 919.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 101 | 150 => {
            left = x - (1.0 - z * 0.005) * 96.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.4e+02;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            if substate < 0xc {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 196.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 7 {
                u1 = 196.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 393.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 10 {
                u1 = 393.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 5.9e+02 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 5.9e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 787.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 196.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 196.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 393.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 393.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 5.9e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 5.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 787.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 787.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 984.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
            left = x - 61.5;
            top = (y + z) - 9e+01;
            right = left + 117.0;
            bottom = top + 122.0;
            if substate < 8 {
                u1 = 399.0 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u0 = 517.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 7 < substate {
                u1 = 517.0 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 30;
        }
        49 | 52 => {
            left = x - 45.0;
            top = (y + z) - 7e+01;
            right = left + 95.0;
            bottom = top + 85.0;
            u1 = 311.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 407.0 / sheet_w;
            v1 = 86.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            if substate < 5 {
                u1 = 649.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 748.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 748.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 847.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if 0xc < substate {
                u1 = 649.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 748.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 43.0;
            top = (y + z) - 78.0;
            right = left + 103.0;
            bottom = top + 96.0;
            cycle = substate % 0x18;
            if cycle < 8 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 103.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 103.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if 0xf < cycle {
                u1 = 207.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            u1 = 748.0;
            u0 = 847.0;
            if substate < 3 {
                u1 = 649.0;
                u0 = 748.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 613.0 / sheet_h;
            v1 = 726.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            u1 = 508.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 589.0 / sheet_w;
            v1 = 92.0 / sheet_h;
            sheet = 30;
        }
        56 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 99.0;
                bottom = top + 93.0;
            } else {
                left = x - 48.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
            if substate < 4 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 94.0 / sheet_h;
                u1 = 881.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        57 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 92.0;
                bottom = top + 102.0;
            } else {
                left = x - 48.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
            if substate < 4 {
                u1 = 786.0 / sheet_w;
                v0 = 1.9e+02 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 292.0 / sheet_h;
            } else if substate < 8 {
                u1 = 786.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 394.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        58 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 92.0;
                bottom = top + 102.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u1 = 786.0 / sheet_w;
                v1 = 189.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v0 = 291.0 / sheet_h;
            } else if substate < 8 {
                u1 = 786.0 / sheet_w;
                v1 = 291.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v0 = 393.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 55.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 125.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 7 {
                u1 = 125.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 251.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 251.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 377.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 377.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 503.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 629.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 53.0;
            top = (y + z) - (1.0 - z * 0.005) * 45.0;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 3 {
                u1 = 753.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate == 3 {
                u1 = 629.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 753.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 7 {
                u1 = 753.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 629.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 753.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if 10 < substate {
                u1 = 753.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 20;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 96.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.4e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            u1 = 787.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 984.0 / sheet_w;
            v1 = 164.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 21;
        }
        110 | 111 => {
            left = x - 133.0;
            top = (y + z) - 1e+02;
            right = left + 193.0;
            bottom = top + 125.0;
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 10 {
                u1 = 193.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 387.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 581.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 581.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 775.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 775.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 969.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 193.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x29 {
                u1 = 387.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 581.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x28 < substate {
                u1 = 581.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 775.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 22;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 63.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 148.0 + top;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 123.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 3 {
                u1 = 123.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 247.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 4 {
                u1 = 247.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 371.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 5 {
                u1 = 371.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 495.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 6 {
                u1 = 495.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 619.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 7 {
                u1 = 619.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 743.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 6 {
                u1 = 743.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 867.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 991.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if 10 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 123.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 22;
        }
        121 | 122 => {
            left = x - 63.0;
            top = (y + z) - 1.1e+02;
            right = left + 123.0;
            bottom = top + 148.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 123.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 123.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 247.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 247.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 371.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 22;
        }
        140 => {
            left = x - 57.0;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            sheet = 22;
            if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u0 = 117.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 30;
            } else if substate < 0x11 {
                u1 = 117.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u0 = 235.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 30;
            } else if substate < 0x15 {
                u1 = 235.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 30;
            } else if substate < 0x17 {
                u1 = 379.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 497.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 615.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 734.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if 0x1a < substate {
                u1 = 733.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 851.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            }
        }
        141 => {
            left = x - 57.0;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            cycle = substate % 4;
            v1 = 734.0;
            v0 = 572.0;
            u1 = -1.0;
            u0 = 117.0;
            if 0 < cycle {
                v1 = 572.0;
                v0 = 4.1e+02;
                u1 = 851.0;
                u0 = 969.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            sheet = 22;
        }
        142 => {
            left = x - 57.0;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 117.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 117.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 235.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 235.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 353.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 471.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 471.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 589.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 589.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x3d {
                u1 = 707.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 825.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if 0x3c < substate {
                u1 = 825.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 943.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            }
            sheet = 22;
        }
        200 => {
            left = x - 39.0;
            top = (y + z) - 9e+01;
            right = left + 77.0;
            bottom = top + 109.0;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u1 = 349.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 1 {
                u1 = 427.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 505.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 2 {
                u1 = 505.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            }
            sheet = 20;
        }
        201 => {
            if substate < 5 {
                left = x - 42.0;
                top = (y + z) - 76.0;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if 4 < substate {
                left = x - 65.0;
                top = (y + z) - 54.5;
                right = left + 116.0;
                bottom = top + 81.0;
                u1 = 229.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 346.0 / sheet_w;
                v1 = 962.0 / sheet_h;
            }
            sheet = 20;
        }
        202 => {
            left = x - 51.0;
            top = (y + z) - 115.0;
            right = left + 103.0;
            bottom = top + 1.4e+02;
            if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 103.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 103.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 207.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 311.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 415.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 519.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 519.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 623.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 727.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if 0x15 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u1 = 727.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u0 = 831.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 831.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u0 = 935.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else {
                    u1 = 919.0 / sheet_w;
                    v0 = 559.0 / sheet_h;
                    u0 = 1023.0 / sheet_w;
                    v1 = 7e+02 / sheet_h;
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

/// Transcrit de `FUN_005864e0` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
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
            left = x - 51.0;
            top = (y + z) - 86.0;
            right = left + 102.0;
            bottom = top + 109.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 103.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 103.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0xf {
                u0 = 206.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 309.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x14 {
                u0 = 309.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x19 {
                u0 = 412.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 515.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x1e {
                u0 = 515.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x23 {
                u0 = 618.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 721.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x28 {
                u0 = 721.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 824.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x2d {
                u0 = 824.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 927.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if 0x2c < substate {
                u0 = 0.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 103.0 / sheet_w;
                v1 = 2.2e+02 / sheet_h;
            }
            sheet = 0;
        }
        1 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u1 = 104.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u1 = 213.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 322.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 322.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 431.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 431.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 5.4e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 5.4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 649.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 649.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 758.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 867.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 976.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = -1.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 108.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 0;
        }
        2 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u0 = 105.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u0 = 214.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 323.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 323.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 432.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 432.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 541.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 541.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 6.5e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.5e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 759.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 868.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 977.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 0.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 109.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 0;
        }
        3 | 5 | 6 => {
            left = x - 6e+01;
            top = (y + z) - 1e+02;
            right = left + 121.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u0 = 218.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 3.4e+02 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 10 {
                u0 = 3.4e+02 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 462.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 462.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 584.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 706.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 706.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 828.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 828.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 9.5e+02 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 0.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 122.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 122.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 244.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 244.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 366.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 488.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 0;
        }
        4 | 7 | 8 => {
            left = x - 63.0;
            top = (y + z) - 84.0;
            right = left + 125.0;
            bottom = top + 122.0;
            if substate < 5 {
                u0 = 4.9e+02 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 10 {
                u0 = 616.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 742.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 742.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 868.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u1 = 994.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 0.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 126.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 126.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 252.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 252.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 378.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 378.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 504.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 6.3e+02 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 6.3e+02 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 756.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u0 = 835.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 919.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 0;
        }
        10 => {
            left = x - 35.0;
            top = (y + z) - 76.0;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 8e+01 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u0 = 8e+01 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 1.6e+02 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 39.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 79.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u1 = 79.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 159.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u1 = 834.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 918.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 58.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u1 = 1.6e+02 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 264.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u0 = 1.6e+02 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 264.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 53.0;
                    top = ((y + z) - 1e+02) + (substate as f32);
                    right = left + 106.0;
                    bottom = top + 125.0;
                    u0 = 444.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 551.0 / sheet_w;
                    v1 = 739.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 48.0;
                    top = ((y + z) - 85.0) + (substate as f32);
                    right = left + 96.0;
                    bottom = top + 99.0;
                    u0 = 551.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 648.0 / sheet_w;
                    v1 = 713.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 43.0;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u1 = 263.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 5e+01;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u0 = 264.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u1 = 357.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 443.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 0xb {
                    left = x - 4e+01;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u0 = 358.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 444.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 35.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 47.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 94.0;
            bottom = top + 98.0;
            u0 = 8.5e+02 / sheet_w;
            v0 = 613.0 / sheet_h;
            u1 = 945.0 / sheet_w;
            v1 = 712.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 43.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 86.0;
            bottom = top + 101.0;
            u0 = 0.0 / sheet_w;
            v0 = 7.3e+02 / sheet_h;
            u1 = 87.0 / sheet_w;
            v1 = 832.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 7e+01;
            top = (y + z) - 84.0;
            right = left + 184.0;
            bottom = top + 112.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 185.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 3.7e+02 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 555.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 185.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 3.7e+02 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 555.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if 0x1a < substate {
                u0 = 7.4e+02 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 925.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            }
        }
        40 | 70 | 100 => {
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 0;
            }
            left = x - 86.0;
            top = (y + z) - 114.0;
            right = left + 228.0;
            bottom = top + 1.4e+02;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 229.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 7 {
                u0 = 229.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 458.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 9 {
                u0 = 458.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 687.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 687.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u1 = 916.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 87.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 316.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0xf {
                u0 = 316.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 545.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u0 = 545.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 774.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x17 {
                u0 = 774.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u1 = 1003.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if 0x16 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 229.0 / sheet_w;
                v1 = 1021.0 / sheet_h;
            }
        }
        42 => {
            left = x - 7e+01;
            top = (y + z) - 106.0;
            right = left + 182.0;
            bottom = top + 1.4e+02;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 183.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 9 {
                u0 = 183.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 366.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 549.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 549.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u1 = 732.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 183.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 183.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 366.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 549.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 549.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 732.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if 0x1a < substate {
                u0 = 732.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u1 = 915.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            }
        }
        43 => {
            left = x - 8e+01;
            top = (y + z) - 1.1e+02;
            right = left + 183.0;
            bottom = top + 152.0;
            if substate < 0x12 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 184.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 368.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 368.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 552.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u1 = 736.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 0.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 184.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 368.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 368.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 552.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 736.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 736.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u1 = 9.2e+02 / sheet_w;
                v1 = 433.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 101 | 150 => {
            left = x - (1.0 - z * 0.005) * 1e+02;
            top = (y + z) - (1.0 - z * 0.005) * 1.4e+02;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            if substate < 0xc {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 197.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 7 {
                u0 = 197.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 394.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 10 {
                u0 = 394.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 591.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 591.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u1 = 788.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 197.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 197.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 394.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 394.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 591.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 591.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 788.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 788.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 985.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
            left = x - 55.5;
            top = (y + z) - 9e+01;
            right = left + 117.0;
            bottom = top + 122.0;
            if substate < 8 {
                u0 = 4e+02 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u1 = 518.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 7 < substate {
                u0 = 518.0 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 10;
        }
        49 | 52 => {
            left = x - 5e+01;
            top = (y + z) - 7e+01;
            right = left + 95.0;
            bottom = top + 85.0;
            u0 = 312.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 408.0 / sheet_w;
            v1 = 86.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            if substate < 5 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 749.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 749.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 848.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 6.5e+02 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 749.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 6e+01;
            top = (y + z) - 78.0;
            right = left + 103.0;
            bottom = top + 96.0;
            cycle = substate % 0x18;
            if cycle < 8 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 104.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 104.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if 0xf < cycle {
                u0 = 208.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            u0 = 749.0;
            u1 = 848.0;
            if substate < 3 {
                u0 = 6.5e+02;
                u1 = 749.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 613.0 / sheet_h;
            v1 = 726.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 45.0;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            u0 = 509.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 5.9e+02 / sheet_w;
            v1 = 92.0 / sheet_h;
            sheet = 10;
        }
        56 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 99.0;
                bottom = top + 93.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u1 = 779.0 / sheet_w;
                v0 = 94.0 / sheet_h;
                u0 = 8.8e+02 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        57 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 92.0;
                bottom = top + 102.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u0 = 787.0 / sheet_w;
                v0 = 1.9e+02 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 292.0 / sheet_h;
            } else if substate < 8 {
                u0 = 787.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 394.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        58 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 92.0;
                bottom = top + 102.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u0 = 787.0 / sheet_w;
                v1 = 189.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v0 = 291.0 / sheet_h;
            } else if substate < 8 {
                u0 = 787.0 / sheet_w;
                v1 = 291.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v0 = 393.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 126.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 7 {
                u0 = 126.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 252.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 252.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 378.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 378.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 504.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 6.3e+02 / sheet_w;
                v1 = 694.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 45.0;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 3 {
                u0 = 754.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate == 3 {
                u0 = 6.3e+02 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 754.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 7 {
                u0 = 754.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 6.3e+02 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 754.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if 10 < substate {
                u0 = 754.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u1 = 878.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 35.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 0;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 1e+02) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.4e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            u0 = 788.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 985.0 / sheet_w;
            v1 = 164.0 / sheet_h;
            sheet = 1;
        }
        110 | 111 => {
            left = x - 6e+01;
            top = (y + z) - 1e+02;
            right = left + 193.0;
            bottom = top + 125.0;
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 10 {
                u0 = 194.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 388.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 582.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 582.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 776.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 776.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.7e+02 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 194.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x29 {
                u0 = 388.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 582.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x28 < substate {
                u0 = 582.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u1 = 776.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 2;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 148.0 + top;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 124.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 3 {
                u0 = 124.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 248.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 4 {
                u0 = 248.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 372.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 5 {
                u0 = 372.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 496.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 6 {
                u0 = 496.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 6.2e+02 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 7 {
                u0 = 6.2e+02 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 744.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 9 {
                u0 = 744.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 868.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u1 = 992.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if 10 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 124.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 2;
        }
        121 | 122 => {
            left = x - 6e+01;
            top = (y + z) - 1.1e+02;
            right = left + 123.0;
            bottom = top + 148.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 124.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 124.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 248.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 248.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u1 = 372.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 2;
        }
        140 => {
            left = x - 6e+01;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            sheet = 2;
            if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u1 = 118.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 10;
            } else if substate < 0x11 {
                u0 = 118.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u1 = 236.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 10;
            } else if substate < 0x15 {
                u0 = 236.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 10;
            } else if substate < 0x17 {
                u0 = 3.8e+02 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 498.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 616.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 734.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if 0x1a < substate {
                u0 = 734.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u1 = 852.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            }
        }
        141 => {
            left = x - 6e+01;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            cycle = substate % 4;
            v1 = 734.0;
            v0 = 572.0;
            u0 = 0.0;
            u1 = 118.0;
            if 0 < cycle {
                v1 = 572.0;
                v0 = 4.1e+02;
                u0 = 852.0;
                u1 = 9.7e+02;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            sheet = 2;
        }
        142 => {
            left = x - 6e+01;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 118.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 118.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 236.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 236.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 354.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 472.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 472.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 5.9e+02 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 5.9e+02 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x3d {
                u0 = 708.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 826.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if 0x3c < substate {
                u0 = 826.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u1 = 944.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            }
            sheet = 2;
        }
        200 => {
            left = x - 38.0;
            top = (y + z) - 9e+01;
            right = left + 77.0;
            bottom = top + 109.0;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u0 = 3.5e+02 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 1 {
                u0 = 428.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 506.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 2 {
                u0 = 506.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            }
            sheet = 0;
        }
        201 => {
            if substate < 5 {
                left = x - 35.0;
                top = (y + z) - 76.0;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if 4 < substate {
                left = x - 65.0;
                top = (y + z) - 54.5;
                right = left + 116.0;
                bottom = top + 81.0;
                u0 = 2.3e+02 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u1 = 347.0 / sheet_w;
                v1 = 962.0 / sheet_h;
            }
            sheet = 0;
        }
        202 => {
            left = x - 52.0;
            top = (y + z) - 115.0;
            right = left + 103.0;
            bottom = top + 1.4e+02;
            if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 104.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 104.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 208.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 312.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 416.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 5.2e+02 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 5.2e+02 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 624.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u1 = 728.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if 0x15 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u0 = 728.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u1 = 832.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else if cycle == 1 {
                    u0 = 832.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u1 = 936.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else {
                    u0 = 9.2e+02 / sheet_w;
                    v0 = 559.0 / sheet_h;
                    u1 = 1024.0 / sheet_w;
                    v1 = 7e+02 / sheet_h;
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

/// Transcrit de `FUN_0058fdf0` par `Tools/gen_body_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::ifs_same_cond,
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
            left = x - 51.0;
            top = (y + z) - 86.0;
            right = left + 102.0;
            bottom = top + 109.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 102.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 102.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0xf {
                u1 = 205.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 308.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x14 {
                u1 = 308.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x19 {
                u1 = 411.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 514.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x1e {
                u1 = 514.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x23 {
                u1 = 617.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 7.2e+02 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x28 {
                u1 = 7.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 823.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if substate < 0x2d {
                u1 = 823.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 926.0 / sheet_w;
                v1 = 1.1e+02 / sheet_h;
            } else if 0x2c < substate {
                u1 = -1.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 102.0 / sheet_w;
                v1 = 2.2e+02 / sheet_h;
            }
            sheet = 20;
        }
        1 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u1 = 104.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u1 = 213.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 322.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 322.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 431.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 431.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 5.4e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 5.4e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 649.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 649.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 758.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 758.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 867.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u0 = 976.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = -1.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 108.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 20;
        }
        2 => {
            left = x - 54.0;
            top = (y + z) - 9e+01;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 5 {
                u0 = 105.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 10 {
                u0 = 214.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 323.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 323.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 432.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 432.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 541.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 541.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 6.5e+02 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.5e+02 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 759.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 759.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 868.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x28 {
                u0 = 868.0 / sheet_w;
                v0 = 1.1e+02 / sheet_h;
                u1 = 977.0 / sheet_w;
                v1 = 218.0 / sheet_h;
            } else if substate < 0x2d {
                u0 = 0.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            } else if 0x2c < substate {
                u0 = 109.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 328.0 / sheet_h;
            }
            sheet = 20;
        }
        3 | 5 | 6 => {
            left = x - 61.0;
            top = (y + z) - 1e+02;
            right = left + 121.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u1 = 217.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 339.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 10 {
                u1 = 339.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 461.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 461.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 583.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 705.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 705.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 827.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 827.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 949.0 / sheet_w;
                v1 = 351.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = -1.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 121.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 121.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 243.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = 243.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 365.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 487.0 / sheet_w;
                v1 = 482.0 / sheet_h;
            }
            sheet = 20;
        }
        4 | 7 | 8 => {
            left = x - 62.0;
            top = (y + z) - 84.0;
            right = left + 125.0;
            bottom = top + 122.0;
            if substate < 5 {
                u1 = 489.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 10 {
                u1 = 615.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 741.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 741.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 867.0 / sheet_w;
                v0 = 351.0 / sheet_h;
                u0 = 993.0 / sheet_w;
                v1 = 474.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = -1.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 125.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 125.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 251.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 251.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 377.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x28 {
                u1 = 377.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if substate < 0x2d {
                u1 = 503.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 629.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            } else if 0x2c < substate {
                u1 = 629.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 755.0 / sheet_w;
                v1 = 613.0 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 43.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u1 = 834.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 918.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 20;
        }
        10 => {
            left = x - 42.0;
            top = (y + z) - 76.0;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 39.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 79.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u1 = 79.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 159.0 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 38.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 116.0 + top;
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 8e+01 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            } else if 8 < substate {
                u0 = 8e+01 / sheet_w;
                v0 = 613.0 / sheet_h;
                u1 = 1.6e+02 / sheet_w;
                v1 = 7.3e+02 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 43.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 83.0 + left;
            bottom = (1.0 - z * 0.005) * 121.0 + top;
            u0 = 835.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 919.0 / sheet_w;
            v1 = 612.0 / sheet_h;
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 58.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u1 = 159.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 263.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 757.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 835.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 94.0) + (substate as f32);
                    right = left + 103.0;
                    bottom = top + 94.0;
                    u0 = 161.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 265.0 / sheet_w;
                    v1 = 708.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 81.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 161.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 53.0;
                    top = ((y + z) - 1e+02) + (substate as f32);
                    right = left + 106.0;
                    bottom = top + 125.0;
                    u1 = 443.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 5.5e+02 / sheet_w;
                    v1 = 739.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 48.0;
                    top = ((y + z) - 85.0) + (substate as f32);
                    right = left + 96.0;
                    bottom = top + 99.0;
                    u1 = 5.5e+02 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 647.0 / sheet_w;
                    v1 = 713.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 43.0;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u1 = 263.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 5e+01;
                    top = ((y + z) - 9e+01) + (substate as f32);
                    right = left + 93.0;
                    bottom = top + 93.0;
                    u0 = 264.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 707.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 42.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 45.0;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u1 = 357.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 443.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 39.0;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u1 = 79.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u0 = 159.0 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 35.0;
                top = (y + z) - 8e+01;
                right = left + 77.0;
                bottom = top + 98.0;
                u0 = 756.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 834.0 / sheet_w;
                v1 = 589.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 0xb {
                    left = x - 4e+01;
                    top = ((y + z) - 8e+01) + (substate as f32);
                    right = left + 85.0;
                    bottom = top + 91.0;
                    u0 = 358.0 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 444.0 / sheet_w;
                    v1 = 705.0 / sheet_h;
                } else if 10 < substate {
                    left = x - 4e+01;
                    top = (y + z) - 8e+01;
                    right = left + 79.0;
                    bottom = top + 116.0;
                    u0 = 8e+01 / sheet_w;
                    v0 = 613.0 / sheet_h;
                    u1 = 1.6e+02 / sheet_w;
                    v1 = 7.3e+02 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 35.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u0 = 756.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 834.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 47.0) - jitter_x;
            top = ((y + z) - 8e+01) - jitter_y;
            right = left + 94.0;
            bottom = top + 98.0;
            u1 = 849.0 / sheet_w;
            v0 = 613.0 / sheet_h;
            u0 = 944.0 / sheet_w;
            v1 = 712.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 43.0) - jitter_x;
            top = ((y + z) - 7e+01) - jitter_y;
            right = left + 86.0;
            bottom = top + 101.0;
            u1 = -1.0 / sheet_w;
            v0 = 7.3e+02 / sheet_h;
            u0 = 86.0 / sheet_w;
            v1 = 832.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 114.0;
            top = (y + z) - 84.0;
            right = left + 184.0;
            bottom = top + 112.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 184.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 369.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 369.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 554.0 / sheet_w;
                v0 = 4.2e+02 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 533.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 184.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 3.7e+02 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 369.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 554.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            } else if 0x1a < substate {
                u1 = 739.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 924.0 / sheet_w;
                v1 = 278.0 / sheet_h;
            }
        }
        40 | 70 | 100 => {
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 20;
            }
            left = x - 142.0;
            top = (y + z) - 114.0;
            right = left + 228.0;
            bottom = top + 1.4e+02;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 228.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 7 {
                u1 = 228.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 457.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 9 {
                u1 = 457.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 686.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 686.0 / sheet_w;
                v0 = 105.0 / sheet_h;
                u0 = 915.0 / sheet_w;
                v1 = 246.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 86.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 315.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0xf {
                u1 = 315.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 544.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u1 = 544.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 773.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if substate < 0x17 {
                u1 = 773.0 / sheet_w;
                v0 = 739.0 / sheet_h;
                u0 = 1002.0 / sheet_w;
                v1 = 8.8e+02 / sheet_h;
            } else if 0x16 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 228.0 / sheet_w;
                v1 = 1021.0 / sheet_h;
            }
        }
        42 => {
            left = x - 112.0;
            top = (y + z) - 106.0;
            right = left + 182.0;
            bottom = top + 1.4e+02;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 182.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 9 {
                u1 = 182.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 365.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 548.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 548.0 / sheet_w;
                v0 = 6.9e+02 / sheet_h;
                u0 = 731.0 / sheet_w;
                v1 = 831.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 182.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 182.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 365.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 548.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 548.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 731.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            } else if 0x1a < substate {
                u1 = 731.0 / sheet_w;
                v0 = 435.0 / sheet_h;
                u0 = 914.0 / sheet_w;
                v1 = 576.0 / sheet_h;
            }
        }
        43 => {
            left = x - 103.0;
            top = (y + z) - 1.1e+02;
            right = left + 183.0;
            bottom = top + 152.0;
            if substate < 0x12 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 183.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 367.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 367.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 551.0 / sheet_w;
                v0 = 535.0 / sheet_h;
                u0 = 735.0 / sheet_w;
                v1 = 688.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = -1.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 183.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 367.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 367.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 551.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 735.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 735.0 / sheet_w;
                v0 = 2.8e+02 / sheet_h;
                u0 = 919.0 / sheet_w;
                v1 = 433.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 101 | 150 => {
            left = x - (1.0 - z * 0.005) * 96.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.4e+02;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            if substate < 0xc {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 196.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 7 {
                u1 = 196.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 393.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 10 {
                u1 = 393.0 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 5.9e+02 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 5.9e+02 / sheet_w;
                v0 = 2.5e+02 / sheet_h;
                u0 = 787.0 / sheet_w;
                v1 = 414.0 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 196.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 196.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 393.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 393.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 5.9e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 5.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 787.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 787.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 984.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
            left = x - 61.5;
            top = (y + z) - 9e+01;
            right = left + 117.0;
            bottom = top + 122.0;
            if substate < 8 {
                u1 = 399.0 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u0 = 517.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 7 < substate {
                u1 = 517.0 / sheet_w;
                v0 = 8.6e+02 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
            sheet = 30;
        }
        49 | 52 => {
            left = x - 45.0;
            top = (y + z) - 7e+01;
            right = left + 95.0;
            bottom = top + 85.0;
            u1 = 311.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 407.0 / sheet_w;
            v1 = 86.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            if substate < 5 {
                u1 = 649.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 748.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 748.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 847.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            } else if 0xc < substate {
                u1 = 649.0 / sheet_w;
                v0 = 613.0 / sheet_h;
                u0 = 748.0 / sheet_w;
                v1 = 726.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 43.0;
            top = (y + z) - 78.0;
            right = left + 103.0;
            bottom = top + 96.0;
            cycle = substate % 0x18;
            if cycle < 8 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 103.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 103.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if 0xf < cycle {
                u1 = 207.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 49.0;
            top = (y + z) - 89.0;
            right = left + 98.0;
            bottom = top + 112.0;
            u1 = 748.0;
            u0 = 847.0;
            if substate < 3 {
                u1 = 649.0;
                u0 = 748.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 613.0 / sheet_h;
            v1 = 726.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 35.0;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 8e+01 + left;
            bottom = (1.0 - z * 0.005) * 91.0 + top;
            u1 = 508.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 589.0 / sheet_w;
            v1 = 92.0 / sheet_h;
            sheet = 30;
        }
        56 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 99.0;
                bottom = top + 93.0;
            } else {
                left = x - 48.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
            if substate < 4 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 94.0 / sheet_h;
                u1 = 881.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        57 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 92.0;
                bottom = top + 102.0;
            } else {
                left = x - 48.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
            if substate < 4 {
                u1 = 786.0 / sheet_w;
                v0 = 1.9e+02 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 292.0 / sheet_h;
            } else if substate < 8 {
                u1 = 786.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 394.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        58 => {
            if substate < 8 {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 92.0;
                bottom = top + 102.0;
            } else {
                top = (y + z) - 46.5;
                right = (x - 49.5) + 101.0;
                bottom = top + 75.0;
            }
            left = x - 49.5;
            if substate < 4 {
                u1 = 786.0 / sheet_w;
                v1 = 189.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v0 = 291.0 / sheet_h;
            } else if substate < 8 {
                u1 = 786.0 / sheet_w;
                v1 = 291.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v0 = 393.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 55.0;
            top = (y + z) - (1.0 - z * 0.005) * 9e+01;
            right = (1.0 - z * 0.005) * 125.0 + left;
            bottom = (1.0 - z * 0.005) * 113.0 + top;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 125.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 7 {
                u1 = 125.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 251.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 251.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 377.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 377.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 503.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 629.0 / sheet_w;
                v1 = 694.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 53.0;
            top = (y + z) - (1.0 - z * 0.005) * 45.0;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 3 {
                u1 = 753.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate == 3 {
                u1 = 629.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 753.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 7 {
                u1 = 753.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 629.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 753.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            } else if 10 < substate {
                u1 = 753.0 / sheet_w;
                v0 = 5.8e+02 / sheet_h;
                u0 = 877.0 / sheet_w;
                v1 = 677.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 76.0) - jitter_y;
            right = left + 77.0;
            bottom = top + 98.0;
            u1 = 755.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 833.0 / sheet_w;
            v1 = 589.0 / sheet_h;
            sheet = 20;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 96.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 1.4e+02) - jitter_y;
            right = (1.0 - z * 0.005) * 196.0 + left;
            bottom = (1.0 - z * 0.005) * 163.0 + top;
            u1 = 787.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 984.0 / sheet_w;
            v1 = 164.0 / sheet_h;
            sheet = 21;
        }
        110 | 111 => {
            left = x - 133.0;
            top = (y + z) - 1e+02;
            right = left + 193.0;
            bottom = top + 125.0;
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 10 {
                u1 = 193.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 387.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 581.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 581.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 775.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 775.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 969.0 / sheet_w;
                v1 = 126.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 193.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if substate < 0x29 {
                u1 = 387.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 581.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            } else if 0x28 < substate {
                u1 = 581.0 / sheet_w;
                v0 = 126.0 / sheet_h;
                u0 = 775.0 / sheet_w;
                v1 = 252.0 / sheet_h;
            }
            sheet = 22;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 63.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 123.0 + left;
            bottom = (1.0 - z * 0.005) * 148.0 + top;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 123.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 3 {
                u1 = 123.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 247.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 4 {
                u1 = 247.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 371.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 5 {
                u1 = 371.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 495.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 6 {
                u1 = 495.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 619.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 7 {
                u1 = 619.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 743.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 6 {
                u1 = 743.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 867.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 867.0 / sheet_w;
                v0 = 2.6e+02 / sheet_h;
                u0 = 991.0 / sheet_w;
                v1 = 409.0 / sheet_h;
            } else if 10 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 123.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 22;
        }
        121 | 122 => {
            left = x - 63.0;
            top = (y + z) - 1.1e+02;
            right = left + 123.0;
            bottom = top + 148.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 123.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 123.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 247.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 247.0 / sheet_w;
                v0 = 409.0 / sheet_h;
                u0 = 371.0 / sheet_w;
                v1 = 558.0 / sheet_h;
            }
            sheet = 22;
        }
        140 => {
            left = x - 57.0;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            sheet = 22;
            if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u0 = 117.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 30;
            } else if substate < 0x11 {
                u1 = 117.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u0 = 235.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 30;
            } else if substate < 0x15 {
                u1 = 235.0 / sheet_w;
                v0 = 8.4e+02 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 1002.0 / sheet_h;
                sheet = 30;
            } else if substate < 0x17 {
                u1 = 379.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 497.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 615.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 734.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            } else if 0x1a < substate {
                u1 = 733.0 / sheet_w;
                v0 = 4.1e+02 / sheet_h;
                u0 = 851.0 / sheet_w;
                v1 = 572.0 / sheet_h;
            }
        }
        141 => {
            left = x - 57.0;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            cycle = substate % 4;
            v1 = 734.0;
            v0 = 572.0;
            u1 = -1.0;
            u0 = 117.0;
            if 0 < cycle {
                v1 = 572.0;
                v0 = 4.1e+02;
                u1 = 851.0;
                u0 = 969.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = v0 / sheet_h;
            v1 = v1 / sheet_h;
            sheet = 22;
        }
        142 => {
            left = x - 57.0;
            top = (y + z) - 1.2e+02;
            right = left + 117.0;
            bottom = top + 161.0;
            if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 117.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 117.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 235.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 235.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 353.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 471.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 471.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 589.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 589.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if substate < 0x3d {
                u1 = 707.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 825.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            } else if 0x3c < substate {
                u1 = 825.0 / sheet_w;
                v0 = 572.0 / sheet_h;
                u0 = 943.0 / sheet_w;
                v1 = 734.0 / sheet_h;
            }
            sheet = 22;
        }
        200 => {
            left = x - 39.0;
            top = (y + z) - 9e+01;
            right = left + 77.0;
            bottom = top + 109.0;
            cycle = i32::from(rng.next_u15()) % 3;
            if cycle == 0 {
                u1 = 349.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 1 {
                u1 = 427.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 505.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            } else if cycle == 2 {
                u1 = 505.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 9.9e+02 / sheet_h;
            }
            sheet = 20;
        }
        201 => {
            if substate < 5 {
                left = x - 42.0;
                top = (y + z) - 76.0;
                right = left + 77.0;
                bottom = top + 98.0;
                u1 = 755.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 833.0 / sheet_w;
                v1 = 589.0 / sheet_h;
            } else if 4 < substate {
                left = x - 65.0;
                top = (y + z) - 54.5;
                right = left + 116.0;
                bottom = top + 81.0;
                u1 = 229.0 / sheet_w;
                v0 = 8.8e+02 / sheet_h;
                u0 = 346.0 / sheet_w;
                v1 = 962.0 / sheet_h;
            }
            sheet = 20;
        }
        202 => {
            left = x - 51.0;
            top = (y + z) - 115.0;
            right = left + 103.0;
            bottom = top + 1.4e+02;
            if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 103.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 103.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 207.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 311.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 415.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 519.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 519.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 623.0 / sheet_w;
                v0 = 7e+02 / sheet_h;
                u0 = 727.0 / sheet_w;
                v1 = 841.0 / sheet_h;
            } else if 0x15 < substate {
                cycle = i32::from(rng.next_u15()) % 3;
                if cycle == 0 {
                    u1 = 727.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u0 = 831.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else if cycle == 1 {
                    u1 = 831.0 / sheet_w;
                    v0 = 7e+02 / sheet_h;
                    u0 = 935.0 / sheet_w;
                    v1 = 841.0 / sheet_h;
                } else {
                    u1 = 919.0 / sheet_w;
                    v0 = 559.0 / sheet_h;
                    u0 = 1023.0 / sheet_w;
                    v1 = 7e+02 / sheet_h;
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
