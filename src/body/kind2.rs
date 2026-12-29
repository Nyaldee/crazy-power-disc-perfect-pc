//! Le corps de la sorte 2 : `FUN_004a2040` (joueur 0), `FUN_004ad230`
//! (joueur 1), et sa traînée, `FUN_004a7c00` et `FUN_004b2df0`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 2.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_00409bd0`, `FUN_00409c40`) :
/// ses feuilles `C`, et la quatrième de jet, que le jeu lui prête.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "C_00.ghp",
        1 => "C_01.ghp",
        2 => "C_02.ghp",
        3 => "J_03.ghp",
        10 => "C_10.ghp",
        0x0f => "CUT_IN_C.ghp",
        0x14 => "C_00_2.ghp",
        0x15 => "C_01_2.ghp",
        0x16 => "C_02_2.ghp",
        0x17 => "J_03_2.ghp",
        0x1e => "C_10_2.ghp",
        0x23 => "CUT_IN_C_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_004a2040` par `Tools/gen_body_sprites.py`.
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
            left = x - 52.0;
            top = (y + z) - 78.0;
            right = left + 98.0;
            bottom = top + 91.0;
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 99.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 198.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 297.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 396.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 495.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x25 {
                u0 = 495.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 594.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x2b {
                u0 = 594.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 693.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x31 {
                u0 = 693.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if 0x30 < substate {
                u0 = 792.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 891.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 45.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = 0.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u1 = 101.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 202.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 202.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 303.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 303.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 404.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 404.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 505.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 505.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 606.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 55.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 101.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u0 = 101.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 202.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 202.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 303.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 303.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 404.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 505.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 505.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 42.0;
            top = (y + z) - 8e+01;
            right = left + 84.0;
            bottom = top + 93.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 85.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 9 {
                u0 = 85.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 1.7e+02 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 1.7e+02 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 255.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 255.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 3.4e+02 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 3.4e+02 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 425.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 425.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 5.1e+02 / sheet_w;
                v1 = 276.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 4e+01;
            top = (y + z) - 1.1e+02;
            right = left + 8e+01;
            bottom = top + 129.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 81.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 9 {
                u0 = 81.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 162.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 162.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 243.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 243.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 324.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 324.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 405.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 405.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 486.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 64.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u0 = 64.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 128.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u0 = 128.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 0;
        }
        10 => {
            left = x - 56.0;
            top = (y + z) - 74.0;
            right = left + 105.0;
            bottom = top + 96.0;
            u0 = 882.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 988.0 / sheet_w;
            v1 = 97.0 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 56.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u0 = 882.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 988.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 712.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u0 = 818.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 5.1e+02 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 616.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 722.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 828.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 828.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 934.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u0 = 712.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 818.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 56.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u1 = 881.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 987.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 711.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u1 = 817.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 509.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 615.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 721.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 827.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 827.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 933.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u1 = 711.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 817.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 63.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u1 = 63.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 127.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u1 = 127.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 0;
        }
        21 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u1 = 489.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u1 = 721.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        22 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u0 = 4.9e+02 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u0 = 722.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        23 => {
            if substate < 7 {
                left = x - 26.0;
                top = (y + z) - 7e+01;
                right = left + 52.0;
                bottom = top + 101.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 486.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 539.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 5 {
                u0 = 539.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 7 {
                u0 = 592.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 645.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        24 => {
            if substate < 7 {
                left = x - 33.0;
                top = (y + z) - 7e+01;
                right = left + 66.0;
                bottom = top + 112.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 645.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 712.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 5 {
                u0 = 712.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 779.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 7 {
                u0 = 779.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 846.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        25 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 191.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 299.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u1 = 299.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u1 = 407.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 515.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        26 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 192.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 3e+02 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u0 = 3e+02 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u0 = 408.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 516.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        27 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 515.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 695.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u1 = 695.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 785.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        28 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 516.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 696.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u0 = 696.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 786.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        30 => {
            left = (x - 37.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u1 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 4e+01) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u0 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 33.5) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 67.0;
            bottom = top + 75.0;
            u0 = 786.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 854.0 / sheet_w;
            v1 = 566.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 34.0) - jitter_x;
            top = ((y + z) - 73.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 93.0;
            u0 = 854.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 923.0 / sheet_w;
            v1 = 584.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 68.0;
            top = (y + z) - 1.2e+02;
            right = left + 145.0;
            bottom = top + 139.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 9 {
                u0 = 146.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0xd {
                u0 = 292.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x10 {
                u0 = 438.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x13 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x17 {
                u0 = 146.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x1d {
                u0 = 292.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x21 {
                u0 = 438.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0x20 < substate {
                u0 = 584.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.3e+02 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        40 | 70 | 102 | 130 | 140 => {
            left = x - 65.0;
            top = (y + z) - 84.0;
            right = left + 145.0;
            bottom = top + 109.0;
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 147.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 7 {
                u0 = 147.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 294.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 9 {
                u0 = 294.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 441.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 441.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 588.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 147.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 147.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 294.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 294.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 441.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 441.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 588.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 588.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 735.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            }
        }
        42 | 104 => {
            left = x - 76.0;
            top = (y + z) - 104.0;
            right = left + 138.0;
            bottom = top + 137.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 10 {
                u0 = 139.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 278.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 417.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 139.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 278.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 417.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 556.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        43 | 103 => {
            left = x - 6e+01;
            top = (y + z) - 9e+01;
            right = left + 141.0;
            bottom = top + 114.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 142.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 9 {
                u0 = 142.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 284.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 284.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 426.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 426.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 568.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 142.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 142.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 284.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 284.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 426.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 426.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 568.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 568.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 7.1e+02 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 112 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            if substate < 0xc {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 7 {
                u0 = 139.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 278.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 417.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x10 {
                u0 = 139.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u0 = 278.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x16 {
                u0 = 417.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x15 < substate {
                u0 = 556.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        48 | 55 | 57 | 58 | 59 => {
            left = x - 62.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u0 = 705.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u0 = 8.1e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 915.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u0 = 915.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1.02e+03 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 10;
        }
        49 | 52 => {
            left = x - 6e+01;
            top = (y + z) - 68.0;
            right = left + 97.0;
            bottom = top + 77.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 98.0 / sheet_w;
            v1 = 78.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 58.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 93.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 6 {
                u0 = 93.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 186.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 186.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 279.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 279.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 372.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if 0x11 < substate {
                u0 = 372.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 465.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 6e+01;
            top = (y + z) - 68.0;
            right = left + 86.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u0 = 98.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0xd {
                u0 = 185.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 272.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 359.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x12 < cycle {
                u0 = 359.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 446.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 58.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            u0 = 186.0;
            u1 = 279.0;
            if substate < 3 {
                u0 = 279.0;
                u1 = 372.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 601.0 / sheet_h;
            v1 = 696.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 5e+01;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 84.0 + left;
            bottom = (1.0 - z * 0.005) * 127.0 + top;
            cycle = substate % 10;
            if cycle < 4 {
                u0 = 4.5e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 535.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if cycle < 7 {
                u0 = 535.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 6.2e+02 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if 6 < cycle {
                u0 = 6.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 705.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            }
            sheet = 10;
        }
        56 => {
            left = x - 62.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u1 = 704.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u1 = 809.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 914.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u1 = 914.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1019.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = z / 4.0 + (x - 75.0);
            top = z / 4.0 + ((y + z) - 67.0);
            right = (left + 103.0) - z / 2.0;
            bottom = (top + 87.0) - z / 2.0;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 104.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 7 {
                u0 = 104.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 208.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 312.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 416.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 5.2e+02 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 5.2e+02 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 624.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 728.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = z / 4.0 + (x - 5e+01);
            top = z / 4.0 + ((y + 2e+01 + z) - 54.0);
            right = (left + 1e+02) - z / 2.0;
            bottom = (top + 74.0) - z / 2.0;
            if substate < 3 {
                u0 = 831.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate == 3 {
                u0 = 7.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 831.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 7 {
                u0 = 831.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 7.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 831.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if 10 < substate {
                u0 = 831.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 4e+01) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u0 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 0;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 4e+01) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 64.0) - jitter_y;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 86.0 + top;
            u0 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 0;
        }
        100 | 106 | 110 | 142 | 148 | 151 => {
            left = x - (1.0 - z * 0.005) * 56.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 111.0 + left;
            bottom = (1.0 - z * 0.005) * 112.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u0 = 0.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 2 {
                u0 = 112.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 224.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 3 {
                u0 = 224.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 4 {
                u0 = 336.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 448.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 5 {
                u0 = 448.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 5.6e+02 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 6 {
                u0 = 5.6e+02 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 7 {
                u0 = 672.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 784.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if 6 < cycle {
                u0 = 784.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            }
            sheet = 1;
        }
        101 | 105 | 107 | 111 | 115 => {
            left = x - (1.0 - z * 0.005) * 58.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 113.0 + left;
            bottom = (1.0 - z * 0.005) * 123.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u0 = 0.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 114.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 2 {
                u0 = 114.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 228.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 3 {
                u0 = 228.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 342.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 4 {
                u0 = 342.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 456.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 5 {
                u0 = 456.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 5.7e+02 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 6 {
                u0 = 5.7e+02 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 684.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 7 {
                u0 = 684.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 798.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if 6 < cycle {
                u0 = 798.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 912.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            }
            sheet = 10;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 110.5;
            right = (1.0 - z * 0.005) * 152.0 + left;
            bottom = (1.0 - z * 0.005) * 144.0 + top;
            if substate < 0xc {
                sheet = 10;
            } else {
                sheet = 2;
            }
            if substate < 3 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 803.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 7 {
                u0 = 803.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 956.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 10 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 275.0 / sheet_h;
                u1 = 803.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 803.0 / sheet_w;
                v0 = 275.0 / sheet_h;
                u1 = 956.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 153.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 306.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 459.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if 0x19 < substate {
                u0 = 612.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            }
        }
        141 | 147 => {
            left = x - 46.0;
            top = (y + z) - 68.0;
            right = left + 72.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u0 = 4.8e+02 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 553.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0xd {
                u0 = 553.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 626.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 626.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 699.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if 0x12 < cycle {
                u0 = 699.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 772.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            }
            sheet = 0;
        }
        143 => {
            if substate < 6 {
                left = x - 58.0;
                top = (y + z) - 103.0;
                right = left + 91.0;
                bottom = top + 122.0;
                sheet = 2;
            } else {
                left = x - 68.0;
                top = (y + z) - 1.2e+02;
                right = left + 145.0;
                bottom = top + 139.0;
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 92.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 4 {
                u0 = 92.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 5 {
                u0 = 184.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 276.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 6 {
                u0 = 276.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 368.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 8 {
                u0 = 146.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 292.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 438.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0xd < substate {
                u0 = 584.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.3e+02 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        144 => {
            if substate < 6 {
                left = x - 5e+01;
                right = left + 77.0;
                sheet = 2;
            } else {
                left = x - 7e+01;
                right = left + 138.0;
                sheet = 1;
            }
            top = (y + z) - 100.5;
            bottom = top + 124.0;
            if substate < 3 {
                u0 = 368.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 446.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 4 {
                u0 = 446.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 524.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 5 {
                u0 = 524.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 602.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 6 {
                u0 = 602.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 8 {
                u0 = 139.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 278.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 417.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0xd < substate {
                u0 = 556.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        145 => {
            if substate < 6 {
                left = x - 3e+01;
                top = (y + z) - 8e+01;
                right = left + 68.0;
                bottom = top + 105.0;
                sheet = 2;
            } else {
                left = x - 6e+01;
                top = (y + z) - 9e+01;
                right = left + 141.0;
                bottom = top + 114.0;
                sheet = 1;
            }
            if substate < 3 {
                u0 = 6.8e+02 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 749.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 4 {
                u0 = 749.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 818.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 5 {
                u0 = 818.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 887.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 6 {
                u0 = 887.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 956.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 142.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 8 {
                u0 = 142.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 284.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 10 {
                u0 = 284.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 426.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 426.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 568.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0xd < substate {
                u0 = 568.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 7.1e+02 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        146 => {
            if substate < 6 {
                left = x - 36.0;
                top = (y + z) - 8e+01;
                right = left + 69.0;
                bottom = top + 103.0;
                sheet = 2;
            } else {
                left = x - 76.0;
                top = (y + z) - 99.0;
                right = left + 138.0;
                bottom = top + 137.0;
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 7e+01 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 4 {
                u0 = 7e+01 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 1.4e+02 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 5 {
                u0 = 1.4e+02 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 2.1e+02 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 6 {
                u0 = 2.1e+02 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 2.8e+02 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 8 {
                u0 = 139.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u0 = 278.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 417.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0xd < substate {
                u0 = 556.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        150 | 152 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            u0 = 0.0 / sheet_w;
            v0 = 385.0 / sheet_h;
            u1 = 139.0 / sheet_w;
            v1 = 5.1e+02 / sheet_h;
            sheet = 10;
        }
        200 => {
            left = x - 4e+01;
            top = (y + z) - 96.0;
            right = left + 74.0;
            bottom = top + 108.0;
            if substate < 4 {
                u0 = 735.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 7 {
                u0 = 8.1e+02 / sheet_w;
                v0 = 75.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 10 {
                u0 = 885.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u1 = 9.6e+02 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 735.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 8.1e+02 / sheet_w;
                v0 = 184.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 885.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u1 = 9.6e+02 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 735.0 / sheet_w;
                v0 = 293.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 402.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 8.1e+02 / sheet_w;
                v0 = 293.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 402.0 / sheet_h;
            }
            sheet = 1;
        }
        201 => {
            left = x - 4e+01;
            top = (y + z) - 7e+01;
            right = left + 71.0;
            bottom = top + 83.0;
            if substate < 5 {
                u0 = 735.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u1 = 807.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 4 < substate {
                u0 = 807.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u1 = 879.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
            sheet = 1;
        }
        202 => {
            left = x - 5e+01;
            top = (y + z) - 94.0;
            right = left + 111.0;
            bottom = top + 112.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 9 {
                u0 = 112.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 224.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 224.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 336.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 448.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 448.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 5.6e+02 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 5.6e+02 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 672.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 784.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 784.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x25 {
                u0 = 0.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x26 {
                u0 = 896.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 1008.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x27 {
                u0 = 0.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2b {
                u0 = 112.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 224.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2f {
                u0 = 224.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x33 {
                u0 = 336.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 448.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if 0x32 < substate {
                u0 = 448.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 5.6e+02 / sheet_w;
                v1 = 951.0 / sheet_h;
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

/// Transcrit de `FUN_004ad230` par `Tools/gen_body_sprites.py`.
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
            left = x - 46.0;
            top = (y + z) - 78.0;
            right = left + 98.0;
            bottom = top + 91.0;
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 98.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 197.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 296.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 395.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 494.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x25 {
                u1 = 494.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 593.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x2b {
                u1 = 593.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 692.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x31 {
                u1 = 692.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 792.0 / sheet_w;
                v1 = 91.0 / sheet_h;
            } else if 0x30 < substate {
                u1 = 791.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 8.9e+02 / sheet_w;
                v1 = 92.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 45.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 1e+02 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u1 = 1e+02 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 201.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 201.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 302.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 302.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 403.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 403.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 504.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 504.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 55.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 101.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u0 = 101.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 202.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 202.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 303.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 303.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 404.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 505.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 505.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 42.0;
            top = (y + z) - 8e+01;
            right = left + 84.0;
            bottom = top + 93.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 84.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 9 {
                u1 = 84.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 169.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 169.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 254.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 254.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 339.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 339.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 424.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 424.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 509.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 4e+01;
            top = (y + z) - 1.1e+02;
            right = left + 8e+01;
            bottom = top + 129.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 8e+01 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 9 {
                u1 = 8e+01 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 161.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 161.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 242.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 242.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 323.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 323.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 404.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 404.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 485.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 23.0;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 63.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u1 = 63.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 127.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u1 = 127.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 20;
        }
        10 => {
            left = x - 49.0;
            top = (y + z) - 74.0;
            right = left + 105.0;
            bottom = top + 96.0;
            u1 = 881.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 987.0 / sheet_w;
            v1 = 97.0 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 49.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u1 = 881.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 987.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u1 = 607.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 711.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u1 = 817.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 509.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 615.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 721.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 827.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 827.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 933.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u1 = 711.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 817.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 49.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u0 = 882.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 988.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 712.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u0 = 818.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 5.1e+02 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 616.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 722.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 828.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 828.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 934.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u0 = 712.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 818.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 23.0;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 64.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u0 = 64.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 128.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u0 = 128.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 20;
        }
        21 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u1 = 489.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u1 = 721.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 197.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        22 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u0 = 4.9e+02 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u0 = 722.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        23 => {
            if substate < 7 {
                left = x - 26.0;
                top = (y + z) - 7e+01;
                right = left + 52.0;
                bottom = top + 101.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 485.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 538.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 5 {
                u1 = 538.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 7 {
                u1 = 591.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 644.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        24 => {
            if substate < 7 {
                left = x - 33.0;
                top = (y + z) - 7e+01;
                right = left + 66.0;
                bottom = top + 112.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 644.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 711.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 5 {
                u1 = 711.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 778.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 7 {
                u1 = 778.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 845.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        25 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 191.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 299.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u1 = 299.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u1 = 407.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 515.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        26 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 192.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 3e+02 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u0 = 3e+02 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u0 = 408.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 516.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        27 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 515.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 695.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u1 = 695.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 785.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        28 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 516.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 696.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u0 = 696.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 786.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        30 => {
            left = (x - 39.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u1 = 845.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 925.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u0 = 847.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 927.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 33.5) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 67.0;
            bottom = top + 75.0;
            u1 = 785.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 853.0 / sheet_w;
            v1 = 566.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 34.0) - jitter_x;
            top = ((y + z) - 73.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 93.0;
            u1 = 853.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 922.0 / sheet_w;
            v1 = 584.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 77.0;
            top = (y + z) - 1.2e+02;
            right = left + 145.0;
            bottom = top + 139.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 9 {
                u1 = 145.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0xd {
                u1 = 291.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x10 {
                u1 = 437.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x13 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x17 {
                u1 = 145.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x1d {
                u1 = 291.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x21 {
                u1 = 437.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0x20 < substate {
                u1 = 583.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 729.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        40 | 70 | 102 | 130 | 140 => {
            left = x - 8e+01;
            top = (y + z) - 84.0;
            right = left + 145.0;
            bottom = top + 109.0;
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 146.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 7 {
                u1 = 146.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 293.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 9 {
                u1 = 293.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 4.4e+02 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 4.4e+02 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 587.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 146.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 146.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 293.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 293.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 4.4e+02 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 4.4e+02 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 587.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 587.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 734.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            }
        }
        42 | 104 => {
            left = x - 62.0;
            top = (y + z) - 104.0;
            right = left + 138.0;
            bottom = top + 137.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 10 {
                u1 = 138.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 277.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 416.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 138.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 277.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 416.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 555.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        43 | 103 => {
            left = x - 81.0;
            top = (y + z) - 9e+01;
            right = left + 141.0;
            bottom = top + 114.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 141.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 9 {
                u1 = 141.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 283.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 283.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 425.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 425.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 567.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 141.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 141.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 283.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 283.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 425.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 425.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 567.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 567.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 709.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 112 => {
            left = x - (1.0 - z * 0.005) * 78.0;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            if substate < 0xc {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 7 {
                u1 = 138.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 277.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 416.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x10 {
                u1 = 138.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u1 = 277.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x16 {
                u1 = 416.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x15 < substate {
                u1 = 555.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        48 | 55 | 57 | 58 | 59 => {
            left = x - 42.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u1 = 704.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u1 = 809.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 914.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u1 = 914.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1019.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 30;
        }
        49 | 52 => {
            left = x - 37.0;
            top = (y + z) - 68.0;
            right = left + 97.0;
            bottom = top + 77.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 97.0 / sheet_w;
            v1 = 78.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 34.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 92.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 6 {
                u1 = 92.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 185.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 185.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 278.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 278.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 371.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if 0x11 < substate {
                u1 = 371.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 464.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 26.0;
            top = (y + z) - 68.0;
            right = left + 86.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u1 = 97.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0xd {
                u1 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 271.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 358.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x12 < cycle {
                u1 = 358.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 445.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 34.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            u1 = 185.0;
            u0 = 278.0;
            if substate < 3 {
                u1 = 278.0;
                u0 = 371.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 601.0 / sheet_h;
            v1 = 696.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 34.0;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 84.0 + left;
            bottom = (1.0 - z * 0.005) * 127.0 + top;
            cycle = substate % 10;
            if cycle < 4 {
                u1 = 449.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 534.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if cycle < 7 {
                u1 = 534.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 619.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if 6 < cycle {
                u1 = 619.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 704.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            }
            sheet = 30;
        }
        56 => {
            left = x - 42.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u0 = 704.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 809.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u0 = 809.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 914.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u0 = 914.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = z / 4.0 + (x - 28.0);
            top = z / 4.0 + ((y + z) - 67.0);
            right = (left + 103.0) - z / 2.0;
            bottom = (top + 87.0) - z / 2.0;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 103.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 7 {
                u1 = 103.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 207.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 311.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 415.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 519.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 519.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 623.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 727.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = z / 4.0 + (x - 5e+01);
            top = z / 4.0 + ((y + 2e+01 + z) - 54.0);
            right = (left + 1e+02) - z / 2.0;
            bottom = (top + 74.0) - z / 2.0;
            if substate < 3 {
                u1 = 8.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate == 3 {
                u1 = 729.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 8.3e+02 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 7 {
                u1 = 8.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 729.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 8.3e+02 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if 10 < substate {
                u1 = 8.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 39.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u1 = 845.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 925.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 20;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 39.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 64.0) - jitter_y;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 86.0 + top;
            u1 = 845.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 925.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 20;
        }
        100 | 106 | 110 | 142 | 148 | 151 => {
            left = x - (1.0 - z * 0.005) * 55.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 111.0 + left;
            bottom = (1.0 - z * 0.005) * 112.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u1 = -1.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 2 {
                u1 = 111.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 223.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 3 {
                u1 = 223.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 4 {
                u1 = 335.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 447.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 5 {
                u1 = 447.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 559.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 6 {
                u1 = 559.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 7 {
                u1 = 671.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 783.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if 6 < cycle {
                u1 = 783.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            }
            sheet = 21;
        }
        101 | 105 | 107 | 111 | 115 => {
            left = x - (1.0 - z * 0.005) * 55.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 113.0 + left;
            bottom = (1.0 - z * 0.005) * 123.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u1 = -1.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 113.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 2 {
                u1 = 113.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 227.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 3 {
                u1 = 227.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 341.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 4 {
                u1 = 341.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 455.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 5 {
                u1 = 455.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 569.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 6 {
                u1 = 569.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 683.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 7 {
                u1 = 683.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 797.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if 6 < cycle {
                u1 = 797.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 911.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            }
            sheet = 30;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 82.0;
            top = (y + z) - (1.0 - z * 0.005) * 110.5;
            right = (1.0 - z * 0.005) * 152.0 + left;
            bottom = (1.0 - z * 0.005) * 144.0 + top;
            if substate < 0xc {
                sheet = 30;
            } else {
                sheet = 22;
            }
            if substate < 3 {
                u1 = 649.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 802.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 7 {
                u1 = 802.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 955.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 10 {
                u1 = 649.0 / sheet_w;
                v0 = 275.0 / sheet_h;
                u0 = 801.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 802.0 / sheet_w;
                v0 = 275.0 / sheet_h;
                u0 = 955.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 152.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 305.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 458.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if 0x19 < substate {
                u1 = 611.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            }
        }
        141 | 147 => {
            left = x - 26.0;
            top = (y + z) - 68.0;
            right = left + 72.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u1 = 479.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 552.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0xd {
                u1 = 552.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 625.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 625.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 698.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if 0x12 < cycle {
                u1 = 698.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 771.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            }
            sheet = 20;
        }
        143 => {
            if substate < 6 {
                left = x - 23.0;
                top = (y + z) - 103.0;
                right = left + 91.0;
                bottom = top + 122.0;
                sheet = 22;
            } else {
                left = x - 77.0;
                top = (y + z) - 1.2e+02;
                right = left + 145.0;
                bottom = top + 139.0;
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 91.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 4 {
                u1 = 91.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 5 {
                u1 = 183.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 275.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 6 {
                u1 = 275.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 367.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 8 {
                u1 = 145.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 291.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = 437.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0xd < substate {
                u1 = 583.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 729.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        144 => {
            if substate < 6 {
                left = x - 27.0;
                right = left + 77.0;
                sheet = 22;
            } else {
                left = x - 68.0;
                right = left + 138.0;
                sheet = 21;
            }
            top = (y + z) - 100.5;
            bottom = top + 124.0;
            if substate < 3 {
                u1 = 367.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 445.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 4 {
                u1 = 445.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 523.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 5 {
                u1 = 523.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 601.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 6 {
                u1 = 601.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 8 {
                u1 = 138.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 277.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = 416.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0xd < substate {
                u1 = 555.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        145 => {
            if substate < 6 {
                left = x - 38.0;
                top = (y + z) - 8e+01;
                right = left + 68.0;
                bottom = top + 105.0;
                sheet = 22;
            } else {
                left = x - 81.0;
                top = (y + z) - 9e+01;
                right = left + 141.0;
                bottom = top + 114.0;
                sheet = 21;
            }
            if substate < 3 {
                u1 = 679.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 748.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 4 {
                u1 = 748.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 817.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 5 {
                u1 = 817.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 886.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 6 {
                u1 = 886.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 955.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 141.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 8 {
                u1 = 141.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 283.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 10 {
                u1 = 283.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 425.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 425.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 567.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0xd < substate {
                u1 = 567.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 709.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        146 => {
            if substate < 6 {
                left = x - 33.0;
                top = (y + z) - 8e+01;
                right = left + 69.0;
                bottom = top + 103.0;
                sheet = 22;
            } else {
                left = x - 62.0;
                top = (y + z) - 99.0;
                right = left + 138.0;
                bottom = top + 137.0;
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 69.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 4 {
                u1 = 69.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 139.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 5 {
                u1 = 139.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 209.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 6 {
                u1 = 209.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 279.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 8 {
                u1 = 138.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u1 = 277.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 416.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0xd < substate {
                u1 = 555.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        150 | 152 => {
            left = x - (1.0 - z * 0.005) * 78.0;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            u1 = -1.0 / sheet_w;
            v0 = 385.0 / sheet_h;
            u0 = 138.0 / sheet_w;
            v1 = 5.1e+02 / sheet_h;
            sheet = 30;
        }
        200 => {
            left = x - 34.0;
            top = (y + z) - 96.0;
            right = left + 74.0;
            bottom = top + 108.0;
            if substate < 4 {
                u1 = 734.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 7 {
                u1 = 809.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 10 {
                u1 = 884.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u0 = 959.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 734.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 809.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 884.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u0 = 959.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 734.0 / sheet_w;
                v0 = 293.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 402.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 809.0 / sheet_w;
                v0 = 293.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 402.0 / sheet_h;
            }
            sheet = 21;
        }
        201 => {
            left = x - 31.0;
            top = (y + z) - 7e+01;
            right = left + 71.0;
            bottom = top + 83.0;
            if substate < 5 {
                u1 = 734.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u0 = 806.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 4 < substate {
                u1 = 806.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u0 = 878.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
            sheet = 21;
        }
        202 => {
            left = x - 61.0;
            top = (y + z) - 94.0;
            right = left + 111.0;
            bottom = top + 112.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 9 {
                u1 = 111.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 223.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 223.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 335.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 447.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 447.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 559.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 559.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 671.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 783.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 783.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x25 {
                u1 = -1.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x26 {
                u1 = 895.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 1007.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x27 {
                u1 = -1.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2b {
                u1 = 111.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 223.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2f {
                u1 = 223.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x33 {
                u1 = 335.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 447.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if 0x32 < substate {
                u1 = 447.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 559.0 / sheet_w;
                v1 = 951.0 / sheet_h;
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

/// Transcrit de `FUN_004a7c00` par `Tools/gen_body_sprites.py`.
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
            left = x - 52.0;
            top = (y + z) - 78.0;
            right = left + 98.0;
            bottom = top + 91.0;
            if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 99.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 198.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 297.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 396.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 495.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x25 {
                u0 = 495.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 594.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x2b {
                u0 = 594.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 693.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x31 {
                u0 = 693.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if 0x30 < substate {
                u0 = 792.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 891.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 45.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = 0.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u1 = 101.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 202.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 202.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 303.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 303.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 404.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 404.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 505.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 505.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 606.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 55.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 101.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u0 = 101.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 202.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 202.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 303.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 303.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 404.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 505.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 505.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 42.0;
            top = (y + z) - 8e+01;
            right = left + 84.0;
            bottom = top + 93.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 85.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 9 {
                u0 = 85.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 1.7e+02 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 1.7e+02 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 255.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 255.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 3.4e+02 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 3.4e+02 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 425.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 425.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u1 = 5.1e+02 / sheet_w;
                v1 = 276.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 4e+01;
            top = (y + z) - 1.1e+02;
            right = left + 8e+01;
            bottom = top + 129.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 81.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 9 {
                u0 = 81.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 162.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 162.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 243.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 243.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 324.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 324.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 405.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 405.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u1 = 486.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            }
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 64.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u0 = 64.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 128.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u0 = 128.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 0;
        }
        10 => {
            left = x - 56.0;
            top = (y + z) - 74.0;
            right = left + 105.0;
            bottom = top + 96.0;
            u0 = 882.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 988.0 / sheet_w;
            v1 = 97.0 / sheet_h;
            sheet = 0;
        }
        11 | 13 | 14 | 15 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 56.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u0 = 882.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 988.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 712.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u0 = 818.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 5.1e+02 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 616.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 722.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 828.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 828.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 934.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u0 = 712.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 818.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 56.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u1 = 881.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 987.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 711.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u1 = 817.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 509.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 615.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 721.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 827.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 827.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 933.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u1 = 711.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 817.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 0;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 4e+01;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 63.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u1 = 63.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 127.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u1 = 127.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 0;
        }
        21 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u1 = 489.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u1 = 721.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        22 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u0 = 4.9e+02 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u0 = 722.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        23 => {
            if substate < 7 {
                left = x - 26.0;
                top = (y + z) - 7e+01;
                right = left + 52.0;
                bottom = top + 101.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 486.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 539.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 5 {
                u0 = 539.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 7 {
                u0 = 592.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 645.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        24 => {
            if substate < 7 {
                left = x - 33.0;
                top = (y + z) - 7e+01;
                right = left + 66.0;
                bottom = top + 112.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 645.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 712.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 5 {
                u0 = 712.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 779.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 7 {
                u0 = 779.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u1 = 846.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        25 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 191.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 299.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u1 = 299.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u1 = 407.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 515.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        26 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 192.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 3e+02 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u0 = 3e+02 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u0 = 408.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 516.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        27 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 515.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 695.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u1 = 695.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 785.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        28 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 516.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 696.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u0 = 696.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 786.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 0;
        }
        30 => {
            left = (x - 37.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u1 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 4e+01) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u0 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 33.5) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 67.0;
            bottom = top + 75.0;
            u0 = 786.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 854.0 / sheet_w;
            v1 = 566.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 34.0) - jitter_x;
            top = ((y + z) - 73.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 93.0;
            u0 = 854.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u1 = 923.0 / sheet_w;
            v1 = 584.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            left = x - 68.0;
            top = (y + z) - 1.2e+02;
            right = left + 145.0;
            bottom = top + 139.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 9 {
                u0 = 146.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0xd {
                u0 = 292.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x10 {
                u0 = 438.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x13 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x17 {
                u0 = 146.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x1d {
                u0 = 292.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x21 {
                u0 = 438.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0x20 < substate {
                u0 = 584.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.3e+02 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        40 | 70 | 102 | 130 | 140 => {
            left = x - 65.0;
            top = (y + z) - 84.0;
            right = left + 145.0;
            bottom = top + 109.0;
            if substate < 0xb {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 147.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 7 {
                u0 = 147.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 294.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 9 {
                u0 = 294.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 441.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 441.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u1 = 588.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 147.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 147.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 294.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 294.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 441.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 441.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 588.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 588.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u1 = 735.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            }
        }
        42 | 104 => {
            left = x - 76.0;
            top = (y + z) - 104.0;
            right = left + 138.0;
            bottom = top + 137.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 10 {
                u0 = 139.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 278.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 417.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 139.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 278.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 417.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 556.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        43 | 103 => {
            left = x - 6e+01;
            top = (y + z) - 9e+01;
            right = left + 141.0;
            bottom = top + 114.0;
            if substate < 0x10 {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 142.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 9 {
                u0 = 142.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 284.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 284.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 426.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 426.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u1 = 568.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 142.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 142.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 284.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 284.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 426.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 426.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 568.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 568.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 7.1e+02 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 112 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            if substate < 0xc {
                sheet = 10;
            } else {
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 7 {
                u0 = 139.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 278.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 417.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x10 {
                u0 = 139.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u0 = 278.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x16 {
                u0 = 417.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x15 < substate {
                u0 = 556.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        48 | 55 | 57 | 58 | 59 => {
            left = x - 62.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u0 = 705.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u0 = 8.1e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 915.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u0 = 915.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1.02e+03 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 10;
        }
        49 | 52 => {
            left = x - 6e+01;
            top = (y + z) - 68.0;
            right = left + 97.0;
            bottom = top + 77.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 98.0 / sheet_w;
            v1 = 78.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 58.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 93.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 6 {
                u0 = 93.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 186.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 186.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 279.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 279.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 372.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if 0x11 < substate {
                u0 = 372.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 465.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            }
            sheet = 0;
        }
        51 => {
            left = x - 6e+01;
            top = (y + z) - 68.0;
            right = left + 86.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u0 = 98.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0xd {
                u0 = 185.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 272.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 272.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 359.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x12 < cycle {
                u0 = 359.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 446.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 58.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            u0 = 186.0;
            u1 = 279.0;
            if substate < 3 {
                u0 = 279.0;
                u1 = 372.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 601.0 / sheet_h;
            v1 = 696.0 / sheet_h;
            sheet = 0;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 5e+01;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 84.0 + left;
            bottom = (1.0 - z * 0.005) * 127.0 + top;
            cycle = substate % 10;
            if cycle < 4 {
                u0 = 4.5e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 535.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if cycle < 7 {
                u0 = 535.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 6.2e+02 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if 6 < cycle {
                u0 = 6.2e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 705.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            }
            sheet = 10;
        }
        56 => {
            left = x - 62.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u1 = 704.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u1 = 809.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 914.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u1 = 914.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1019.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 10;
        }
        60 => {
            left = z / 4.0 + (x - 75.0);
            top = z / 4.0 + ((y + z) - 67.0);
            right = (left + 103.0) - z / 2.0;
            bottom = (top + 87.0) - z / 2.0;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 104.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 7 {
                u0 = 104.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 208.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 312.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 416.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 5.2e+02 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 5.2e+02 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 624.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u1 = 728.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = z / 4.0 + (x - 5e+01);
            top = z / 4.0 + ((y + 2e+01 + z) - 54.0);
            right = (left + 1e+02) - z / 2.0;
            bottom = (top + 74.0) - z / 2.0;
            if substate < 3 {
                u0 = 831.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate == 3 {
                u0 = 7.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 831.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 7 {
                u0 = 831.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 7.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 831.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if 10 < substate {
                u0 = 831.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 932.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 4e+01) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u0 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 0;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 4e+01) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 64.0) - jitter_y;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 86.0 + top;
            u0 = 846.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 926.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 0;
        }
        100 | 106 | 110 | 142 | 148 | 151 => {
            left = x - (1.0 - z * 0.005) * 56.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 111.0 + left;
            bottom = (1.0 - z * 0.005) * 112.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u0 = 0.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 2 {
                u0 = 112.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 224.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 3 {
                u0 = 224.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 4 {
                u0 = 336.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 448.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 5 {
                u0 = 448.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 5.6e+02 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 6 {
                u0 = 5.6e+02 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 7 {
                u0 = 672.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 784.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if 6 < cycle {
                u0 = 784.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            }
            sheet = 1;
        }
        101 | 105 | 107 | 111 | 115 => {
            left = x - (1.0 - z * 0.005) * 58.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 113.0 + left;
            bottom = (1.0 - z * 0.005) * 123.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u0 = 0.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 114.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 2 {
                u0 = 114.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 228.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 3 {
                u0 = 228.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 342.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 4 {
                u0 = 342.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 456.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 5 {
                u0 = 456.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 5.7e+02 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 6 {
                u0 = 5.7e+02 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 684.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 7 {
                u0 = 684.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 798.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if 6 < cycle {
                u0 = 798.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u1 = 912.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            }
            sheet = 10;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 110.5;
            right = (1.0 - z * 0.005) * 152.0 + left;
            bottom = (1.0 - z * 0.005) * 144.0 + top;
            if substate < 0xc {
                sheet = 10;
            } else {
                sheet = 2;
            }
            if substate < 3 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 803.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 7 {
                u0 = 803.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 956.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 10 {
                u0 = 6.5e+02 / sheet_w;
                v0 = 275.0 / sheet_h;
                u1 = 803.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 803.0 / sheet_w;
                v0 = 275.0 / sheet_h;
                u1 = 956.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 153.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 306.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 459.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if 0x19 < substate {
                u0 = 612.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 765.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            }
        }
        141 | 147 => {
            left = x - 46.0;
            top = (y + z) - 68.0;
            right = left + 72.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u0 = 4.8e+02 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 553.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0xd {
                u0 = 553.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 626.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 626.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 699.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if 0x12 < cycle {
                u0 = 699.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u1 = 772.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            }
            sheet = 0;
        }
        143 => {
            if substate < 6 {
                left = x - 58.0;
                top = (y + z) - 103.0;
                right = left + 91.0;
                bottom = top + 122.0;
                sheet = 2;
            } else {
                left = x - 68.0;
                top = (y + z) - 1.2e+02;
                right = left + 145.0;
                bottom = top + 139.0;
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 92.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 4 {
                u0 = 92.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 5 {
                u0 = 184.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 276.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 6 {
                u0 = 276.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 368.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 8 {
                u0 = 146.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 292.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 438.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0xd < substate {
                u0 = 584.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.3e+02 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        144 => {
            if substate < 6 {
                left = x - 5e+01;
                right = left + 77.0;
                sheet = 2;
            } else {
                left = x - 7e+01;
                right = left + 138.0;
                sheet = 1;
            }
            top = (y + z) - 100.5;
            bottom = top + 124.0;
            if substate < 3 {
                u0 = 368.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 446.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 4 {
                u0 = 446.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 524.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 5 {
                u0 = 524.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 602.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 6 {
                u0 = 602.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 6.8e+02 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 8 {
                u0 = 139.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 278.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 417.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0xd < substate {
                u0 = 556.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        145 => {
            if substate < 6 {
                left = x - 3e+01;
                top = (y + z) - 8e+01;
                right = left + 68.0;
                bottom = top + 105.0;
                sheet = 2;
            } else {
                left = x - 6e+01;
                top = (y + z) - 9e+01;
                right = left + 141.0;
                bottom = top + 114.0;
                sheet = 1;
            }
            if substate < 3 {
                u0 = 6.8e+02 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 749.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 4 {
                u0 = 749.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 818.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 5 {
                u0 = 818.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 887.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 6 {
                u0 = 887.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u1 = 956.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 142.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 8 {
                u0 = 142.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 284.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 10 {
                u0 = 284.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 426.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 426.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 568.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0xd < substate {
                u0 = 568.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 7.1e+02 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        146 => {
            if substate < 6 {
                left = x - 36.0;
                top = (y + z) - 8e+01;
                right = left + 69.0;
                bottom = top + 103.0;
                sheet = 2;
            } else {
                left = x - 76.0;
                top = (y + z) - 99.0;
                right = left + 138.0;
                bottom = top + 137.0;
                sheet = 1;
            }
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 7e+01 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 4 {
                u0 = 7e+01 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 1.4e+02 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 5 {
                u0 = 1.4e+02 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 2.1e+02 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 6 {
                u0 = 2.1e+02 / sheet_w;
                v0 = 268.0 / sheet_h;
                u1 = 2.8e+02 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 8 {
                u0 = 139.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u0 = 278.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 417.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0xd < substate {
                u0 = 556.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        150 | 152 => {
            left = x - (1.0 - z * 0.005) * 6e+01;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            u0 = 0.0 / sheet_w;
            v0 = 385.0 / sheet_h;
            u1 = 139.0 / sheet_w;
            v1 = 5.1e+02 / sheet_h;
            sheet = 10;
        }
        200 => {
            left = x - 4e+01;
            top = (y + z) - 96.0;
            right = left + 74.0;
            bottom = top + 108.0;
            if substate < 4 {
                u0 = 735.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 7 {
                u0 = 8.1e+02 / sheet_w;
                v0 = 75.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 10 {
                u0 = 885.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u1 = 9.6e+02 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 735.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 8.1e+02 / sheet_w;
                v0 = 184.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 885.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u1 = 9.6e+02 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 735.0 / sheet_w;
                v0 = 293.0 / sheet_h;
                u1 = 8.1e+02 / sheet_w;
                v1 = 402.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 8.1e+02 / sheet_w;
                v0 = 293.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 402.0 / sheet_h;
            }
            sheet = 1;
        }
        201 => {
            left = x - 4e+01;
            top = (y + z) - 7e+01;
            right = left + 71.0;
            bottom = top + 83.0;
            if substate < 5 {
                u0 = 735.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u1 = 807.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 4 < substate {
                u0 = 807.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u1 = 879.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
            sheet = 1;
        }
        202 => {
            left = x - 5e+01;
            top = (y + z) - 94.0;
            right = left + 111.0;
            bottom = top + 112.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 9 {
                u0 = 112.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 224.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 224.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 336.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 448.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 448.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 5.6e+02 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 5.6e+02 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 672.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 784.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 784.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 896.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x25 {
                u0 = 0.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x26 {
                u0 = 896.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u1 = 1008.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x27 {
                u0 = 0.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 112.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2b {
                u0 = 112.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 224.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2f {
                u0 = 224.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x33 {
                u0 = 336.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 448.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if 0x32 < substate {
                u0 = 448.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u1 = 5.6e+02 / sheet_w;
                v1 = 951.0 / sheet_h;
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

/// Transcrit de `FUN_004b2df0` par `Tools/gen_body_sprites.py`.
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
            left = x - 46.0;
            top = (y + z) - 78.0;
            right = left + 98.0;
            bottom = top + 91.0;
            if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 98.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 197.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 296.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 395.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 494.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x25 {
                u1 = 494.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 593.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x2b {
                u1 = 593.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 692.0 / sheet_w;
                v1 = 92.0 / sheet_h;
            } else if substate < 0x31 {
                u1 = 692.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 792.0 / sheet_w;
                v1 = 91.0 / sheet_h;
            } else if 0x30 < substate {
                u1 = 791.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 8.9e+02 / sheet_w;
                v1 = 92.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 45.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 1e+02 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u1 = 1e+02 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 201.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 201.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 302.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 302.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 403.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 403.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 504.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 504.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 55.0;
            top = (y + z) - 74.0;
            right = left + 1e+02;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 101.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 9 {
                u0 = 101.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 202.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 202.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 303.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 303.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 404.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 505.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 505.0 / sheet_w;
                v0 = 92.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 182.0 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 42.0;
            top = (y + z) - 8e+01;
            right = left + 84.0;
            bottom = top + 93.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 84.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 9 {
                u1 = 84.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 169.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 169.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 254.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 254.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 339.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 339.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 424.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 424.0 / sheet_w;
                v0 = 182.0 / sheet_h;
                u0 = 509.0 / sheet_w;
                v1 = 276.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 4e+01;
            top = (y + z) - 1.1e+02;
            right = left + 8e+01;
            bottom = top + 129.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 8e+01 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 9 {
                u1 = 8e+01 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 161.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 161.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 242.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 242.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 323.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 323.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 404.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 404.0 / sheet_w;
                v0 = 276.0 / sheet_h;
                u0 = 485.0 / sheet_w;
                v1 = 406.0 / sheet_h;
            }
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 23.0;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 63.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u1 = 63.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 127.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u1 = 127.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 20;
        }
        10 => {
            left = x - 49.0;
            top = (y + z) - 74.0;
            right = left + 105.0;
            bottom = top + 96.0;
            u1 = 881.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 987.0 / sheet_w;
            v1 = 97.0 / sheet_h;
            sheet = 20;
        }
        11 | 12 | 14 | 15 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 49.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u1 = 881.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 987.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u1 = 607.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 711.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u1 = 817.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 509.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 615.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 721.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 827.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 827.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u0 = 933.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u1 = 711.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u0 = 817.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 17 | 19 => {
            left = x - (1.0 - z * 0.005) * 49.0;
            top = (y + z) - (1.0 - z * 0.005) * 74.0;
            right = (1.0 - z * 0.005) * 105.0 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            if substate < 2 {
                u0 = 882.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 988.0 / sheet_w;
                v1 = 97.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 712.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 8 {
                u0 = 818.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 5.1e+02 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 616.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 722.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 828.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 828.0 / sheet_w;
                v0 = 194.0 / sheet_h;
                u1 = 934.0 / sheet_w;
                v1 = 291.0 / sheet_h;
            } else if 0x13 < substate {
                u0 = 712.0 / sheet_w;
                v0 = 97.0 / sheet_h;
                u1 = 818.0 / sheet_w;
                v1 = 194.0 / sheet_h;
            }
            sheet = 20;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 23.0;
            top = (y + z) - (1.0 - z * 0.005) * 114.0;
            right = (1.0 - z * 0.005) * 63.0 + left;
            bottom = (1.0 - z * 0.005) * 137.0 + top;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 64.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if substate < 5 {
                u0 = 64.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 128.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            } else if 4 < substate {
                u0 = 128.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 544.0 / sheet_h;
            }
            sheet = 20;
        }
        21 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u1 = 489.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 721.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u1 = 721.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 837.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 197.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        22 => {
            left = x - 57.5;
            top = (y + z) - 66.0;
            right = left + 115.0;
            bottom = top + 78.0;
            if substate < 3 {
                u0 = 4.9e+02 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 722.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 7 {
                u0 = 722.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 838.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        23 => {
            if substate < 7 {
                left = x - 26.0;
                top = (y + z) - 7e+01;
                right = left + 52.0;
                bottom = top + 101.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 485.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 538.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 5 {
                u1 = 538.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 7 {
                u1 = 591.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 644.0 / sheet_w;
                v1 = 477.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        24 => {
            if substate < 7 {
                left = x - 33.0;
                top = (y + z) - 7e+01;
                right = left + 66.0;
                bottom = top + 112.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 644.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 711.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 5 {
                u1 = 711.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 778.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 7 {
                u1 = 778.0 / sheet_w;
                v0 = 375.0 / sheet_h;
                u0 = 845.0 / sheet_w;
                v1 = 488.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        25 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 191.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 299.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u1 = 299.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u1 = 407.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 515.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        26 => {
            if substate < 7 {
                left = x - 53.5;
                top = (y + z) - 7e+01;
                right = left + 107.0;
                bottom = top + 95.0;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 192.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 3e+02 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 5 {
                u0 = 3e+02 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 7 {
                u0 = 408.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 516.0 / sheet_w;
                v1 = 586.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        27 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u1 = 515.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 605.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u1 = 605.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 695.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u1 = 695.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u0 = 785.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u1 = 837.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 195.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u1 = 311.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        28 => {
            if substate < 7 {
                left = x - 44.5;
                top = (y + z) - 6e+01;
                right = left + 89.0;
                bottom = top + 1.1e+02;
            } else {
                left = x - 57.5;
                top = (y + z) - 66.0;
                right = left + 115.0;
                bottom = top + 78.0;
            }
            if substate < 3 {
                u0 = 516.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 606.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 5 {
                u0 = 606.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 696.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 7 {
                u0 = 696.0 / sheet_w;
                v0 = 4.9e+02 / sheet_h;
                u1 = 786.0 / sheet_w;
                v1 = 601.0 / sheet_h;
            } else if substate < 9 {
                u0 = 838.0 / sheet_w;
                v0 = 292.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 371.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 196.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            } else if 10 < substate {
                u0 = 312.0 / sheet_w;
                v0 = 406.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 485.0 / sheet_h;
            }
            sheet = 20;
        }
        30 => {
            left = (x - 39.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u1 = 845.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 925.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u0 = 847.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u1 = 927.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 33.5) - jitter_x;
            top = ((y + z) - 65.0) - jitter_y;
            right = left + 67.0;
            bottom = top + 75.0;
            u1 = 785.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 853.0 / sheet_w;
            v1 = 566.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 34.0) - jitter_x;
            top = ((y + z) - 73.0) - jitter_y;
            right = left + 68.0;
            bottom = top + 93.0;
            u1 = 853.0 / sheet_w;
            v0 = 4.9e+02 / sheet_h;
            u0 = 922.0 / sheet_w;
            v1 = 584.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            left = x - 77.0;
            top = (y + z) - 1.2e+02;
            right = left + 145.0;
            bottom = top + 139.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 9 {
                u1 = 145.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0xd {
                u1 = 291.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x10 {
                u1 = 437.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 0x13 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x17 {
                u1 = 145.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x1d {
                u1 = 291.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0x21 {
                u1 = 437.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0x20 < substate {
                u1 = 583.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 729.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        40 | 70 | 102 | 130 | 140 => {
            left = x - 8e+01;
            top = (y + z) - 84.0;
            right = left + 145.0;
            bottom = top + 109.0;
            if substate < 0xb {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 146.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 7 {
                u1 = 146.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 293.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 9 {
                u1 = 293.0 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 4.4e+02 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 4.4e+02 / sheet_w;
                v0 = 2.7e+02 / sheet_h;
                u0 = 587.0 / sheet_w;
                v1 = 384.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 146.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 146.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 293.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 293.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 4.4e+02 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 4.4e+02 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 587.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 587.0 / sheet_w;
                v0 = 1.4e+02 / sheet_h;
                u0 = 734.0 / sheet_w;
                v1 = 254.0 / sheet_h;
            }
        }
        42 | 104 => {
            left = x - 62.0;
            top = (y + z) - 104.0;
            right = left + 138.0;
            bottom = top + 137.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 10 {
                u1 = 138.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 277.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 416.0 / sheet_w;
                v0 = 5.1e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 648.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 138.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 277.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 416.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 555.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        43 | 103 => {
            left = x - 81.0;
            top = (y + z) - 9e+01;
            right = left + 141.0;
            bottom = top + 114.0;
            if substate < 0x10 {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 141.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 9 {
                u1 = 141.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 283.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 283.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 425.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 425.0 / sheet_w;
                v0 = 6.5e+02 / sheet_h;
                u0 = 567.0 / sheet_w;
                v1 = 765.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 141.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 141.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 283.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 283.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 425.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 425.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 567.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 567.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 709.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        45 | 46 | 71 | 112 => {
            left = x - (1.0 - z * 0.005) * 78.0;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            if substate < 0xc {
                sheet = 30;
            } else {
                sheet = 21;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 7 {
                u1 = 138.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 277.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 416.0 / sheet_w;
                v0 = 385.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 5.1e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x10 {
                u1 = 138.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x14 {
                u1 = 277.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0x16 {
                u1 = 416.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0x15 < substate {
                u1 = 555.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        48 | 55 | 57 | 58 | 59 => {
            left = x - 42.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u1 = 704.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u1 = 809.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 914.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u1 = 914.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1019.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 30;
        }
        49 | 52 => {
            left = x - 37.0;
            top = (y + z) - 68.0;
            right = left + 97.0;
            bottom = top + 77.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 97.0 / sheet_w;
            v1 = 78.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 34.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 92.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 6 {
                u1 = 92.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 185.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 185.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 278.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 278.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 371.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            } else if 0x11 < substate {
                u1 = 371.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 464.0 / sheet_w;
                v1 = 696.0 / sheet_h;
            }
            sheet = 20;
        }
        51 => {
            left = x - 26.0;
            top = (y + z) - 68.0;
            right = left + 86.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u1 = 97.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0xd {
                u1 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 271.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 271.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 358.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x12 < cycle {
                u1 = 358.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 445.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 34.0;
            top = (y + z) - 77.0;
            right = left + 92.0;
            bottom = top + 94.0;
            u1 = 185.0;
            u0 = 278.0;
            if substate < 3 {
                u1 = 278.0;
                u0 = 371.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 601.0 / sheet_h;
            v1 = 696.0 / sheet_h;
            sheet = 20;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 34.0;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 84.0 + left;
            bottom = (1.0 - z * 0.005) * 127.0 + top;
            cycle = substate % 10;
            if cycle < 4 {
                u1 = 449.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 534.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if cycle < 7 {
                u1 = 534.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 619.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            } else if 6 < cycle {
                u1 = 619.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 704.0 / sheet_w;
                v1 = 128.0 / sheet_h;
            }
            sheet = 30;
        }
        56 => {
            left = x - 42.0;
            top = (y + z) - 67.0;
            right = left + 104.0;
            bottom = top + 77.0;
            if substate < 4 {
                u0 = 704.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 809.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if substate < 8 {
                u0 = 809.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 914.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            } else if 7 < substate {
                u0 = 914.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 78.0 / sheet_h;
            }
            sheet = 30;
        }
        60 => {
            left = z / 4.0 + (x - 28.0);
            top = z / 4.0 + ((y + z) - 67.0);
            right = (left + 103.0) - z / 2.0;
            bottom = (top + 87.0) - z / 2.0;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 103.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 7 {
                u1 = 103.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 207.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 311.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 415.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 519.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 519.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 623.0 / sheet_w;
                v0 = 635.0 / sheet_h;
                u0 = 727.0 / sheet_w;
                v1 = 723.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = z / 4.0 + (x - 5e+01);
            top = z / 4.0 + ((y + 2e+01 + z) - 54.0);
            right = (left + 1e+02) - z / 2.0;
            bottom = (top + 74.0) - z / 2.0;
            if substate < 3 {
                u1 = 8.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate == 3 {
                u1 = 729.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 8.3e+02 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 7 {
                u1 = 8.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 729.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 8.3e+02 / sheet_w;
                v1 = 75.0 / sheet_h;
            } else if 10 < substate {
                u1 = 8.3e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 931.0 / sheet_w;
                v1 = 75.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 39.0) - jitter_x;
            top = ((y + z) - 64.0) - jitter_y;
            right = left + 79.0;
            bottom = top + 86.0;
            u1 = 845.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 925.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 20;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 39.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 64.0) - jitter_y;
            right = (1.0 - z * 0.005) * 79.0 + left;
            bottom = (1.0 - z * 0.005) * 86.0 + top;
            u1 = 845.0 / sheet_w;
            v0 = 375.0 / sheet_h;
            u0 = 925.0 / sheet_w;
            v1 = 462.0 / sheet_h;
            sheet = 20;
        }
        100 | 106 | 110 | 142 | 148 | 151 => {
            left = x - (1.0 - z * 0.005) * 55.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 111.0 + left;
            bottom = (1.0 - z * 0.005) * 112.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u1 = -1.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 2 {
                u1 = 111.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 223.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 3 {
                u1 = 223.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 4 {
                u1 = 335.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 447.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 5 {
                u1 = 447.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 559.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 6 {
                u1 = 559.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if cycle < 7 {
                u1 = 671.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 783.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if 6 < cycle {
                u1 = 783.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            }
            sheet = 21;
        }
        101 | 105 | 107 | 111 | 115 => {
            left = x - (1.0 - z * 0.005) * 55.0;
            top = (y + z) - (1.0 - z * 0.005) * 1e+02;
            right = (1.0 - z * 0.005) * 113.0 + left;
            bottom = (1.0 - z * 0.005) * 123.0 + top;
            cycle = substate % 8;
            if cycle < 1 {
                u1 = -1.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 113.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 2 {
                u1 = 113.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 227.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 3 {
                u1 = 227.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 341.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 4 {
                u1 = 341.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 455.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 5 {
                u1 = 455.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 569.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 6 {
                u1 = 569.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 683.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if cycle < 7 {
                u1 = 683.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 797.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            } else if 6 < cycle {
                u1 = 797.0 / sheet_w;
                v0 = 765.0 / sheet_h;
                u0 = 911.0 / sheet_w;
                v1 = 889.0 / sheet_h;
            }
            sheet = 30;
        }
        120 => {
            left = x - (1.0 - z * 0.005) * 82.0;
            top = (y + z) - (1.0 - z * 0.005) * 110.5;
            right = (1.0 - z * 0.005) * 152.0 + left;
            bottom = (1.0 - z * 0.005) * 144.0 + top;
            if substate < 0xc {
                sheet = 30;
            } else {
                sheet = 22;
            }
            if substate < 3 {
                u1 = 649.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 802.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 7 {
                u1 = 802.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 955.0 / sheet_w;
                v1 = 275.0 / sheet_h;
            } else if substate < 10 {
                u1 = 649.0 / sheet_w;
                v0 = 275.0 / sheet_h;
                u0 = 801.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 802.0 / sheet_w;
                v0 = 275.0 / sheet_h;
                u0 = 955.0 / sheet_w;
                v1 = 4.2e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 152.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 305.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 458.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            } else if 0x19 < substate {
                u1 = 611.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 764.0 / sheet_w;
                v1 = 145.0 / sheet_h;
            }
        }
        141 | 147 => {
            left = x - 26.0;
            top = (y + z) - 68.0;
            right = left + 72.0;
            bottom = top + 87.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u1 = 479.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 552.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0xd {
                u1 = 552.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 625.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 625.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 698.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            } else if 0x12 < cycle {
                u1 = 698.0 / sheet_w;
                v0 = 601.0 / sheet_h;
                u0 = 771.0 / sheet_w;
                v1 = 689.0 / sheet_h;
            }
            sheet = 20;
        }
        143 => {
            if substate < 6 {
                left = x - 23.0;
                top = (y + z) - 103.0;
                right = left + 91.0;
                bottom = top + 122.0;
                sheet = 22;
            } else {
                left = x - 77.0;
                top = (y + z) - 1.2e+02;
                right = left + 145.0;
                bottom = top + 139.0;
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 91.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 4 {
                u1 = 91.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 5 {
                u1 = 183.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 275.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 6 {
                u1 = 275.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 367.0 / sheet_w;
                v1 = 268.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 8 {
                u1 = 145.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 291.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = 437.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            } else if 0xd < substate {
                u1 = 583.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 729.0 / sheet_w;
                v1 = 1.4e+02 / sheet_h;
            }
        }
        144 => {
            if substate < 6 {
                left = x - 27.0;
                right = left + 77.0;
                sheet = 22;
            } else {
                left = x - 68.0;
                right = left + 138.0;
                sheet = 21;
            }
            top = (y + z) - 100.5;
            bottom = top + 124.0;
            if substate < 3 {
                u1 = 367.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 445.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 4 {
                u1 = 445.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 523.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 5 {
                u1 = 523.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 601.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 6 {
                u1 = 601.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 679.0 / sheet_w;
                v1 = 2.7e+02 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 8 {
                u1 = 138.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 277.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = 416.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            } else if 0xd < substate {
                u1 = 555.0 / sheet_w;
                v0 = 255.0 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 3.8e+02 / sheet_h;
            }
        }
        145 => {
            if substate < 6 {
                left = x - 38.0;
                top = (y + z) - 8e+01;
                right = left + 68.0;
                bottom = top + 105.0;
                sheet = 22;
            } else {
                left = x - 81.0;
                top = (y + z) - 9e+01;
                right = left + 141.0;
                bottom = top + 114.0;
                sheet = 21;
            }
            if substate < 3 {
                u1 = 679.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 748.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 4 {
                u1 = 748.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 817.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 5 {
                u1 = 817.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 886.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 6 {
                u1 = 886.0 / sheet_w;
                v0 = 145.0 / sheet_h;
                u0 = 955.0 / sheet_w;
                v1 = 251.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 141.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 8 {
                u1 = 141.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 283.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 10 {
                u1 = 283.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 425.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 425.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 567.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            } else if 0xd < substate {
                u1 = 567.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 709.0 / sheet_w;
                v1 = 635.0 / sheet_h;
            }
        }
        146 => {
            if substate < 6 {
                left = x - 33.0;
                top = (y + z) - 8e+01;
                right = left + 69.0;
                bottom = top + 103.0;
                sheet = 22;
            } else {
                left = x - 62.0;
                top = (y + z) - 99.0;
                right = left + 138.0;
                bottom = top + 137.0;
                sheet = 21;
            }
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 69.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 4 {
                u1 = 69.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 139.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 5 {
                u1 = 139.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 209.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 6 {
                u1 = 209.0 / sheet_w;
                v0 = 268.0 / sheet_h;
                u0 = 279.0 / sheet_w;
                v1 = 372.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 8 {
                u1 = 138.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u1 = 277.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 416.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if 0xd < substate {
                u1 = 555.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            }
        }
        150 | 152 => {
            left = x - (1.0 - z * 0.005) * 78.0;
            top = (y + z) - (1.0 - z * 0.005) * 100.5;
            right = (1.0 - z * 0.005) * 138.0 + left;
            bottom = (1.0 - z * 0.005) * 124.0 + top;
            u1 = -1.0 / sheet_w;
            v0 = 385.0 / sheet_h;
            u0 = 138.0 / sheet_w;
            v1 = 5.1e+02 / sheet_h;
            sheet = 30;
        }
        200 => {
            left = x - 34.0;
            top = (y + z) - 96.0;
            right = left + 74.0;
            bottom = top + 108.0;
            if substate < 4 {
                u1 = 734.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 7 {
                u1 = 809.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 10 {
                u1 = 884.0 / sheet_w;
                v0 = 75.0 / sheet_h;
                u0 = 959.0 / sheet_w;
                v1 = 184.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 734.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 809.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 884.0 / sheet_w;
                v0 = 184.0 / sheet_h;
                u0 = 959.0 / sheet_w;
                v1 = 293.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 734.0 / sheet_w;
                v0 = 293.0 / sheet_h;
                u0 = 809.0 / sheet_w;
                v1 = 402.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 809.0 / sheet_w;
                v0 = 293.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 402.0 / sheet_h;
            }
            sheet = 21;
        }
        201 => {
            left = x - 31.0;
            top = (y + z) - 7e+01;
            right = left + 71.0;
            bottom = top + 83.0;
            if substate < 5 {
                u1 = 734.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u0 = 806.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 4 < substate {
                u1 = 806.0 / sheet_w;
                v0 = 402.0 / sheet_h;
                u0 = 878.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
            sheet = 21;
        }
        202 => {
            left = x - 61.0;
            top = (y + z) - 94.0;
            right = left + 111.0;
            bottom = top + 112.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 9 {
                u1 = 111.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 223.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 223.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 335.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 447.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 447.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 559.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 559.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 671.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 783.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 783.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 895.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x25 {
                u1 = -1.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x26 {
                u1 = 895.0 / sheet_w;
                v0 = 725.0 / sheet_h;
                u0 = 1007.0 / sheet_w;
                v1 = 838.0 / sheet_h;
            } else if substate < 0x27 {
                u1 = -1.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 111.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2b {
                u1 = 111.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 223.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x2f {
                u1 = 223.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if substate < 0x33 {
                u1 = 335.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 447.0 / sheet_w;
                v1 = 951.0 / sheet_h;
            } else if 0x32 < substate {
                u1 = 447.0 / sheet_w;
                v0 = 838.0 / sheet_h;
                u0 = 559.0 / sheet_w;
                v1 = 951.0 / sheet_h;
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
