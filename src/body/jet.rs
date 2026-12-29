//! Le corps de jet : `FUN_0051f1c0` (joueur 0), `FUN_00529c40` (joueur 1),
//! et sa traînée, `FUN_00524aa0` et `FUN_0052f520`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de jet.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_00409af0`, `FUN_00409b60`).
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "J_00.ghp",
        1 => "J_01.ghp",
        2 => "J_02.ghp",
        3 => "J_03.ghp",
        10 => "J_10.ghp",
        0x0f => "CUT_IN_J.ghp",
        0x14 => "J_00_2.ghp",
        0x15 => "J_01_2.ghp",
        0x16 => "J_02_2.ghp",
        0x17 => "J_03_2.ghp",
        0x1e => "J_10_2.ghp",
        0x23 => "CUT_IN_J_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_0051f1c0` par `Tools/gen_body_sprites.py`.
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
    let mut grow_h: f32 = 0.0;
    let mut grow_w: f32 = 0.0;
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
            left = x - 48.0;
            top = (y + z) - 63.0;
            right = left + 96.0;
            bottom = top + 87.0;
            if substate < 8 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 97.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 97.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 194.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 291.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x17 < substate {
                u0 = 291.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 65.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 131.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u1 = 131.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 263.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 263.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 395.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 527.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 527.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 659.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 659.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 791.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 791.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 791.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 65.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 132.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u0 = 132.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 264.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 264.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 396.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 528.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 528.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 6.6e+02 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.6e+02 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 792.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 792.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 49.0;
            top = (y + z) - 85.0;
            right = left + 98.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u0 = 693.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 10 {
                u0 = 594.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 693.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 495.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 594.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 396.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 495.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 297.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 198.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 99.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 58.0;
            top = (y + z) - 8e+01;
            right = left + 117.0;
            bottom = top + 1.2e+02;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 118.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 10 {
                u0 = 118.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 236.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 236.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 354.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 472.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 472.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 5.9e+02 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 5.9e+02 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 708.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 826.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 826.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 944.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            }
            sheet = 0;
        }
        10 => {
            left = x - 51.0;
            top = (y + z) - 103.0;
            right = left + 102.0;
            bottom = top + 127.0;
            u0 = 0.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 102.0 / sheet_w;
            v1 = 607.0 / sheet_h;
            sheet = 0;
        }
        11 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 5e+01) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 102.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 204.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 18 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 5e+01) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 407.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 509.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        13 | 15 | 19 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 5e+01) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 408.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 5.1e+02 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        14 | 17 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 5e+01) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 5.1e+02 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        16 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 5e+01) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 509.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 178.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 178.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 357.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 536.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 536.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 715.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 179.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 179.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 358.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 537.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 537.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 716.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 46.0;
                top = (y + z) - 101.0;
                right = left + 92.0;
                bottom = top + 162.0;
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 93.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 93.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 186.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 45.0;
                top = (y + z) - 68.0;
                right = left + 95.0;
                bottom = top + 143.0;
                if substate < 6 {
                    u0 = 372.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 468.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 468.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 564.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 564.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 6.6e+02 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 6.6e+02 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 756.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    top = (y + z) - 94.0;
                    right = (x - 46.0) + 93.0;
                    bottom = top + 149.0;
                } else {
                    top = (y + z) - 101.0;
                    right = (x - 46.0) + 92.0;
                    bottom = top + 162.0;
                }
                left = x - 46.0;
                if substate < 6 {
                    u1 = 259.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 353.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u1 = 353.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 447.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u0 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    top = (y + z) - 94.0;
                    right = (x - 46.0) + 93.0;
                    bottom = top + 149.0;
                } else {
                    top = (y + z) - 101.0;
                    right = (x - 46.0) + 92.0;
                    bottom = top + 162.0;
                }
                left = x - 46.0;
                if substate < 6 {
                    u0 = 2.6e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 354.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u0 = 354.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 448.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u0 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    left = x - 64.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 45.0;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 129.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 129.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 259.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 563.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 659.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 659.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 755.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    left = x - 64.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 45.0;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 1.3e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 1.3e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 2.6e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 564.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 6.6e+02 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 6.6e+02 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 756.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 731.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 822.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 822.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 913.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 74.0;
                top = (y + z) - 1.1e+02;
                right = left + 1.3e+02;
                bottom = top + 135.0;
                sheet = 10;
            } else {
                left = x - 49.0;
                top = (y + z) - 107.0;
                right = left + 138.0;
                bottom = top + 132.0;
                sheet = 1;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 131.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 9 {
                u0 = 131.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 262.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 262.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 393.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 393.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 524.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 838.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u1 = 977.0 / sheet_w;
                v1 = 755.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 0.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 139.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 278.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 417.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            }
        }
        40 | 70 | 130 => {
            if substate < 0xb {
                left = x - 66.0;
                right = left + 152.0;
                sheet = 10;
            } else {
                left = x - 51.0;
                right = left + 116.0;
                sheet = 1;
            }
            top = (y + z) - 98.0;
            bottom = top + 122.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 7 {
                u0 = 153.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u0 = 306.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 459.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 468.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 585.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 585.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 702.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 702.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 819.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 819.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 936.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                top = (y + z) - 99.0;
                right = (x - 49.0) + 121.0;
                bottom = top + 123.0;
                sheet = 10;
            } else {
                top = (y + z) - 9e+01;
                right = (x - 49.0) + 138.0;
                bottom = top + 114.0;
                sheet = 1;
            }
            left = x - 49.0;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 122.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 10 {
                u0 = 122.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 244.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 244.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 366.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 488.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 0.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 139.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 278.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 417.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 556.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0xf {
                left = x - 92.0;
                top = (y + z) - 101.0;
                right = left + 136.0;
                bottom = top + 154.0;
                sheet = 10;
            } else {
                left = x - 78.0;
                top = (y + z) - 82.0;
                right = left + 1.4e+02;
                bottom = top + 115.0;
                sheet = 2;
            }
            if substate < 4 {
                u0 = 8.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 155.0 / sheet_h;
            } else if substate < 7 {
                u0 = 8.8e+02 / sheet_w;
                v0 = 155.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 3.1e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 8.8e+02 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 465.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 8.8e+02 / sheet_w;
                v0 = 465.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 6.2e+02 / sheet_h;
            } else if substate < 0xf {
                u0 = 8.8e+02 / sheet_w;
                v0 = 6.2e+02 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 775.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 141.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 141.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 282.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 282.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 423.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 423.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 564.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            }
        }
        45 | 46 | 71 => {
            if substate < 0xc {
                grow_w = (1.0 - z * 0.005) * 116.0 - 116.0;
                grow_h = (1.0 - z * 0.005) * 157.0 - 157.0;
                left = (x - 58.0) - grow_w * 0.5;
                top = ((y + z) - 100.5) - grow_h * 0.5;
                right = left + 116.0 + grow_w;
                bottom = top + 157.0 + grow_h;
                sheet = 10;
            } else {
                grow_w = (1.0 - z * 0.005) * 1.4e+02 - 1.4e+02;
                grow_h = (1.0 - z * 0.005) * 141.0 - 141.0;
                left = (x - 4e+01) - grow_w * 0.5;
                top = ((y + z) - 100.5) - grow_h * 0.5;
                right = left + 1.4e+02 + grow_w;
                bottom = top + 141.0 + grow_h;
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 117.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 7 {
                u0 = 117.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 234.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u0 = 234.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 351.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 351.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 468.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 564.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 705.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 705.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 846.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 846.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 987.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u1 = 141.0 / sheet_w;
                v1 = 764.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 141.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u1 = 282.0 / sheet_w;
                v1 = 764.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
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
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 94.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        49 | 52 => {
            left = x - 47.0;
            top = (y + z) - 58.0;
            right = left + 94.0;
            bottom = top + 82.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 95.0 / sheet_w;
            v1 = 83.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 94.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 94.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 188.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if 10 < substate {
                u0 = 188.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 282.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            }
            sheet = 1;
        }
        51 => {
            left = x - 48.0;
            top = (y + z) - 64.0;
            right = left + 96.0;
            bottom = top + 89.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u0 = 95.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0xd {
                u0 = 192.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 289.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 289.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 386.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if 0x12 < cycle {
                u0 = 386.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            u0 = 282.0;
            u1 = 376.0;
            if substate < 3 {
                u0 = 0.0;
                u1 = 94.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 1.3e+02 / sheet_h;
            v1 = 229.0 / sheet_h;
            sheet = 1;
        }
        54 => {
            grow_w = (1.0 - z * 0.005) * 6e+01 - 6e+01;
            grow_h = (1.0 - z * 0.005) * 89.0 - 89.0;
            left = (x - 3e+01) - grow_w * 0.5;
            top = ((y + z) - 44.5) - grow_h * 0.5;
            right = left + 6e+01 + grow_w;
            bottom = top + 89.0 + grow_h;
            u0 = 5.4e+02 / sheet_w;
            v0 = 2.2e+02 / sheet_h;
            u1 = 601.0 / sheet_w;
            v1 = 3.1e+02 / sheet_h;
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
            grow_w = (1.0 - z * 0.005) * 145.0 - 145.0;
            grow_h = (1.0 - z * 0.005) * 132.0 - 132.0;
            left = (x - 72.5) - grow_w * 0.5;
            top = ((y + z) - 86.0) - grow_h * 0.5;
            right = left + 145.0 + grow_w;
            bottom = top + 132.0 + grow_h;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 7 {
                u0 = 146.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 292.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 438.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 584.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 7.3e+02 / sheet_w;
                v1 = 373.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            grow_w = (1.0 - z * 0.005) * 155.0 - 155.0;
            grow_h = (1.0 - z * 0.005) * 9e+01 - 9e+01;
            left = (x - 77.5) - grow_w * 0.5;
            top = ((y + 2e+01 + z) - 65.0) - grow_h * 0.5;
            right = left + 155.0 + grow_w;
            bottom = top + 9e+01 + grow_h;
            if substate < 3 {
                u0 = 156.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate == 3 {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 156.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 7 {
                u0 = 156.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 156.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if 10 < substate {
                u0 = 156.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 61.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 0;
        }
        99 => {
            grow_w = (1.0 - z * 0.005) * 9e+01 - 9e+01;
            grow_h = (1.0 - z * 0.005) * 96.0 - 96.0;
            left = ((x - 42.0) - jitter_x) - grow_w * 0.5;
            top = ((((y + z) - 61.0) - jitter_y) - grow_h) + 0.5;
            right = left + 9e+01 + grow_w;
            bottom = top + 96.0 + grow_h;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 0;
        }
        100 | 101 => {
            left = x - 99.0;
            top = (y + z) - 63.0;
            right = left + 158.0;
            bottom = top + 86.0;
            if substate < 2 {
                u0 = 5.7e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 729.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 4 {
                u0 = 729.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 888.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 6 {
                u0 = 159.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 7 {
                u0 = 318.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 477.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 8 {
                u0 = 477.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 9 {
                u0 = 636.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 795.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x33 {
                u0 = 795.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x37 {
                u0 = 0.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            } else {
                u0 = 159.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            }
            sheet = 2;
        }
        110 | 111 => {
            grow_w = (1.0 - z * 0.005) * 153.0 - 153.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 60.5) - grow_w * 0.5;
            top = ((y + z) - 8e+01) - grow_h * 0.5;
            right = left + 153.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 154.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 5 {
                u0 = 154.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 308.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 7 {
                u0 = 308.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 462.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 8 {
                u0 = 462.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 616.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 7.7e+02 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 7.7e+02 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 0.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 154.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if 0x18 < substate {
                u0 = 154.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 308.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            }
            sheet = 2;
        }
        140 | 143 => {
            grow_w = (1.0 - z * 0.005) * 165.0 - 165.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 7e+01) - grow_w * 0.5;
            top = ((y + z) - 1.1e+02) - grow_h * 0.5;
            right = left + 165.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            if substate < 4 {
                u0 = 3.1e+02 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 476.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 7 {
                u0 = 476.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 642.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 10 {
                u0 = 642.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 808.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 808.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 974.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 166.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 332.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 498.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 664.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x24 {
                u0 = 664.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 8.3e+02 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x27 {
                u0 = 8.3e+02 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 996.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if 0x26 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 2;
        }
        141 => {
            grow_w = (1.0 - z * 0.005) * 165.0 - 165.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 7e+01) - grow_w * 0.5;
            top = ((y + z) - 1.1e+02) - grow_h * 0.5;
            right = left + 165.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            cycle = substate % 7;
            if cycle < 3 {
                u0 = 8.3e+02 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 996.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if cycle < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if 4 < cycle {
                u0 = 166.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 2;
        }
        142 => {
            grow_w = (1.0 - z * 0.005) * 165.0 - 165.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 7e+01) - grow_w * 0.5;
            top = ((y + z) - 1.1e+02) - grow_h * 0.5;
            right = left + 165.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            if substate < 3 {
                u0 = 332.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 5 {
                u0 = 498.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 664.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 7 {
                u0 = 664.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 8.3e+02 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 8 {
                u0 = 8.3e+02 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 996.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 166.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 332.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 166.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 332.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 498.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 664.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if 0x18 < substate {
                u0 = 664.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 8.3e+02 / sheet_w;
                v1 = 988.0 / sheet_h;
            }
            sheet = 2;
        }
        150 | 151 => {
            grow_w = (1.0 - z * 0.005) * 167.0 - 167.0;
            grow_h = (1.0 - z * 0.005) * 1.6e+02 - 1.6e+02;
            left = (x - 53.5) - grow_w * 0.5;
            top = ((y + z) - 1.2e+02) - grow_h * 0.5;
            right = left + 167.0 + grow_w;
            bottom = top + 1.6e+02 + grow_h;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 168.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 7 {
                u0 = 168.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 9 {
                u0 = 336.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 504.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 672.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.4e+02 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 8.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1008.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 168.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 168.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 336.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 504.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            }
            sheet = 3;
        }
        200 => {
            left = x - 54.0;
            top = (y + z) - 73.5;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 4 {
                u0 = 672.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 781.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 7 {
                u0 = 781.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 8.9e+02 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 9 {
                u0 = 8.9e+02 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 999.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 109.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 218.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 327.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if 0xd < substate {
                u0 = 327.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 436.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            }
            sheet = 3;
        }
        201 => {
            left = x - 46.0;
            top = (y + z) - 54.5;
            right = left + 92.0;
            bottom = top + 88.0;
            if substate < 5 {
                u0 = 4.4e+02 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 533.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            } else if 4 < substate {
                u0 = 533.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 626.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            }
            sheet = 3;
        }
        202 => {
            left = x - 3e+01;
            top = (y + z) - 1.1e+02;
            right = left + 78.0;
            bottom = top + 136.0;
            if substate < 6 {
                u0 = 4.5e+02 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 529.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 10 {
                u0 = 529.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 608.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 608.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 687.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if 0xf < substate {
                u0 = 687.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 766.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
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

/// Transcrit de `FUN_00529c40` par `Tools/gen_body_sprites.py`.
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
    let mut grow_h: f32 = 0.0;
    let mut grow_w: f32 = 0.0;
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
            left = x - 48.0;
            top = (y + z) - 63.0;
            right = left + 96.0;
            bottom = top + 87.0;
            if substate < 8 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 96.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 96.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 193.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 2.9e+02 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x17 < substate {
                u1 = 2.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 67.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 131.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u1 = 131.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 263.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 263.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 395.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 527.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 527.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 659.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 659.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 791.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 791.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 791.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 67.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 132.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u0 = 132.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 264.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 264.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 396.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 528.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 528.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 6.6e+02 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.6e+02 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 792.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 792.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 49.0;
            top = (y + z) - 85.0;
            right = left + 98.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u1 = 692.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 791.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 10 {
                u1 = 593.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 692.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 494.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 593.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 395.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 494.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 296.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 197.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 98.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 6e+01;
            top = (y + z) - 8e+01;
            right = left + 117.0;
            bottom = top + 1.2e+02;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 117.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 10 {
                u1 = 117.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 235.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 235.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 353.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 471.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 471.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 589.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 589.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 707.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 825.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 825.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 943.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            }
            sheet = 20;
        }
        10 => {
            left = x - 51.0;
            top = (y + z) - 103.0;
            right = left + 102.0;
            bottom = top + 127.0;
            u1 = -1.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 101.0 / sheet_w;
            v1 = 607.0 / sheet_h;
            sheet = 20;
        }
        11 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 52.0) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 101.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 203.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        12 | 15 | 18 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 52.0) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 407.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 509.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 19 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 52.0) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 408.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 5.1e+02 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        14 | 16 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 52.0) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 509.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        17 => {
            grow_w = (1.0 - z * 0.005) * 101.0 - 101.0;
            grow_h = (1.0 - z * 0.005) * 126.0 - 126.0;
            left = (x - 52.0) - grow_w * 0.5;
            top = ((y + z) - 102.0) - grow_h * 0.5;
            right = left + 101.0 + grow_w;
            bottom = top + 126.0 + grow_h;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 5.1e+02 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 178.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 178.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 357.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 536.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 536.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 715.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 179.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 179.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 358.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 537.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 537.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 716.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 46.0;
                top = (y + z) - 101.0;
                right = left + 92.0;
                bottom = top + 162.0;
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 92.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 92.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 185.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 185.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 278.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 278.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 371.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 5e+01;
                top = (y + z) - 68.0;
                right = left + 95.0;
                bottom = top + 143.0;
                if substate < 6 {
                    u1 = 371.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 467.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 467.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 563.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 563.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 659.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 659.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 755.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 45.0;
                    top = (y + z) - 94.0;
                    right = left + 93.0;
                    bottom = top + 149.0;
                } else {
                    left = x - 46.0;
                    top = (y + z) - 101.0;
                    right = left + 92.0;
                    bottom = top + 162.0;
                }
                if substate < 6 {
                    u1 = 259.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 353.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u1 = 353.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 447.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u1 = 185.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 278.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 278.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 371.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 48.0;
                    top = (y + z) - 94.0;
                    right = left + 93.0;
                    bottom = top + 149.0;
                } else {
                    left = x - 46.0;
                    top = (y + z) - 101.0;
                    right = left + 92.0;
                    bottom = top + 162.0;
                }
                if substate < 6 {
                    u0 = 2.6e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 354.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u0 = 354.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 448.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u1 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 66.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 5e+01;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 129.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 129.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 259.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 563.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 659.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 659.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 755.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 66.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 5e+01;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 1.3e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 1.3e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 2.6e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 564.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 6.6e+02 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 6.6e+02 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 756.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 7.3e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 821.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 821.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 912.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 56.0;
                top = (y + z) - 1.1e+02;
                right = left + 1.3e+02;
                bottom = top + 135.0;
                sheet = 30;
            } else {
                left = x - 89.0;
                top = (y + z) - 107.0;
                right = left + 138.0;
                bottom = top + 132.0;
                sheet = 21;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 1.3e+02 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 9 {
                u1 = 1.3e+02 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 261.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 261.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 392.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 392.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 523.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 837.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u0 = 976.0 / sheet_w;
                v1 = 755.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = -1.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 138.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 277.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 416.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            }
        }
        40 | 70 | 130 => {
            if substate < 0xb {
                left = x - 86.0;
                right = left + 152.0;
                sheet = 30;
            } else {
                left = x - 65.0;
                right = left + 116.0;
                sheet = 21;
            }
            top = (y + z) - 98.0;
            bottom = top + 122.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 7 {
                u1 = 152.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u1 = 305.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 458.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 467.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 584.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 584.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 701.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 701.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 818.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 818.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 935.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 72.0;
                top = (y + z) - 99.0;
                right = left + 121.0;
                bottom = top + 123.0;
                sheet = 30;
            } else {
                left = x - 89.0;
                top = (y + z) - 9e+01;
                right = left + 138.0;
                bottom = top + 114.0;
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 121.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 10 {
                u1 = 121.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 243.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 243.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 365.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 487.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = -1.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 138.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 277.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 416.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 555.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0xf {
                left = x - 44.0;
                top = (y + z) - 101.0;
                right = left + 136.0;
                bottom = top + 154.0;
                sheet = 30;
            } else {
                left = x - 62.0;
                top = (y + z) - 82.0;
                right = left + 1.4e+02;
                bottom = top + 115.0;
                sheet = 22;
            }
            if substate < 4 {
                u1 = 879.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 155.0 / sheet_h;
            } else if substate < 7 {
                u1 = 879.0 / sheet_w;
                v0 = 155.0 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 3.1e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 879.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 465.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 879.0 / sheet_w;
                v0 = 465.0 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 6.2e+02 / sheet_h;
            } else if substate < 0xf {
                u1 = 879.0 / sheet_w;
                v0 = 6.2e+02 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 775.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1.4e+02 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 1.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 281.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 281.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 422.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 422.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 563.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            }
        }
        45 | 46 | 71 => {
            if substate < 0xc {
                grow_w = (1.0 - z * 0.005) * 116.0 - 116.0;
                grow_h = (1.0 - z * 0.005) * 157.0 - 157.0;
                left = (x - 58.0) - grow_w * 0.5;
                top = ((y + z) - 100.5) - grow_h * 0.5;
                right = left + 116.0 + grow_w;
                bottom = top + 157.0 + grow_h;
                sheet = 30;
            } else {
                grow_w = (1.0 - z * 0.005) * 1.4e+02 - 1.4e+02;
                grow_h = (1.0 - z * 0.005) * 141.0 - 141.0;
                left = (x - 1e+02) - grow_w * 0.5;
                top = ((y + z) - 100.5) - grow_h * 0.5;
                right = left + 1.4e+02 + grow_w;
                bottom = top + 141.0 + grow_h;
                sheet = 21;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 116.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 7 {
                u1 = 116.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 233.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u1 = 233.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 3.5e+02 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 3.5e+02 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 467.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 563.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 704.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 704.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 845.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 845.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 986.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u0 = 1.4e+02 / sheet_w;
                v1 = 764.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 1.4e+02 / sheet_w;
                v0 = 622.0 / sheet_h;
                u0 = 281.0 / sheet_w;
                v1 = 764.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 99.0;
                bottom = top + 93.0;
            } else {
                left = x - 51.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
            if substate < 4 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u1 = 779.0 / sheet_w;
                v0 = 94.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        49 | 52 => {
            left = x - 47.0;
            top = (y + z) - 58.0;
            right = left + 94.0;
            bottom = top + 82.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 94.0 / sheet_w;
            v1 = 83.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 93.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 93.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 187.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if 10 < substate {
                u1 = 187.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 281.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            }
            sheet = 21;
        }
        51 => {
            left = x - 48.0;
            top = (y + z) - 64.0;
            right = left + 96.0;
            bottom = top + 89.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u1 = 94.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0xd {
                u1 = 191.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 288.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 288.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 385.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if 0x12 < cycle {
                u1 = 385.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            u1 = 281.0;
            u0 = 375.0;
            if substate < 3 {
                u1 = -1.0;
                u0 = 93.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 1.3e+02 / sheet_h;
            v1 = 229.0 / sheet_h;
            sheet = 21;
        }
        54 => {
            grow_w = (1.0 - z * 0.005) * 6e+01 - 6e+01;
            grow_h = (1.0 - z * 0.005) * 89.0 - 89.0;
            left = (x - 3e+01) - grow_w * 0.5;
            top = ((y + z) - 44.5) - grow_h * 0.5;
            right = left + 6e+01 + grow_w;
            bottom = top + 89.0 + grow_h;
            u1 = 539.0 / sheet_w;
            v0 = 2.2e+02 / sheet_h;
            u0 = 6e+02 / sheet_w;
            v1 = 3.1e+02 / sheet_h;
            sheet = 30;
        }
        56 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 99.0;
                bottom = top + 93.0;
            } else {
                left = x - 51.5;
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
                left = x - 42.5;
                top = (y + z) - 46.5;
                right = left + 92.0;
                bottom = top + 102.0;
            } else {
                left = x - 51.5;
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
                left = x - 42.5;
                top = (y + z) - 46.5;
                right = left + 92.0;
                bottom = top + 102.0;
            } else {
                left = x - 51.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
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
            grow_w = (1.0 - z * 0.005) * 145.0 - 145.0;
            grow_h = (1.0 - z * 0.005) * 132.0 - 132.0;
            left = (x - 72.5) - grow_w * 0.5;
            top = ((y + z) - 86.0) - grow_h * 0.5;
            right = left + 145.0 + grow_w;
            bottom = top + 132.0 + grow_h;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 7 {
                u1 = 145.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 291.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 437.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 583.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 729.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            grow_w = (1.0 - z * 0.005) * 155.0 - 155.0;
            grow_h = (1.0 - z * 0.005) * 9e+01 - 9e+01;
            left = (x - 77.5) - grow_w * 0.5;
            top = ((y + 2e+01 + z) - 65.0) - grow_h * 0.5;
            right = left + 155.0 + grow_w;
            bottom = top + 9e+01 + grow_h;
            if substate < 3 {
                u1 = 155.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate == 3 {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 155.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 7 {
                u1 = 155.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 155.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if 10 < substate {
                u1 = 155.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 61.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 20;
        }
        99 => {
            grow_w = (1.0 - z * 0.005) * 9e+01 - 9e+01;
            grow_h = (1.0 - z * 0.005) * 96.0 - 96.0;
            left = ((x - 42.0) - jitter_x) - grow_w * 0.5;
            top = (((y + z) - 61.0) - jitter_y) - grow_h * 0.5;
            right = left + 9e+01 + grow_w;
            bottom = top + 96.0 + grow_h;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 20;
        }
        100 | 101 => {
            left = x - 59.0;
            top = (y + z) - 63.0;
            right = left + 158.0;
            bottom = top + 86.0;
            if substate < 2 {
                u1 = 569.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 728.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 4 {
                u1 = 728.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 887.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 6 {
                u1 = 158.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 7 {
                u1 = 317.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 476.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 8 {
                u1 = 476.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 9 {
                u1 = 635.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 794.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x33 {
                u1 = 794.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x37 {
                u1 = -1.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            } else {
                u1 = 158.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            }
            sheet = 22;
        }
        110 | 111 => {
            grow_w = (1.0 - z * 0.005) * 153.0 - 153.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 92.5) - grow_w * 0.5;
            top = ((y + z) - 8e+01) - grow_h * 0.5;
            right = left + 153.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 153.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 5 {
                u1 = 153.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 307.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 7 {
                u1 = 307.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 461.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 8 {
                u1 = 461.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 615.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 769.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 769.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = -1.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 153.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if 0x18 < substate {
                u1 = 153.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 307.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            }
            sheet = 22;
        }
        140 | 143 => {
            grow_w = (1.0 - z * 0.005) * 165.0 - 165.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 95.0) - grow_w * 0.5;
            top = ((y + z) - 1.1e+02) - grow_h * 0.5;
            right = left + 165.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            if substate < 4 {
                u1 = 309.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 475.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 7 {
                u1 = 475.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 641.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 10 {
                u1 = 641.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 807.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 807.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 973.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 165.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 331.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 497.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 663.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x24 {
                u1 = 663.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 829.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x27 {
                u1 = 829.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 995.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if 0x26 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 22;
        }
        141 => {
            grow_w = (1.0 - z * 0.005) * 165.0 - 165.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 95.0) - grow_w * 0.5;
            top = ((y + z) - 1.1e+02) - grow_h * 0.5;
            right = left + 165.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            cycle = substate % 7;
            if cycle < 3 {
                u1 = 829.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 995.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if cycle < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if 4 < cycle {
                u1 = 165.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 22;
        }
        142 => {
            grow_w = (1.0 - z * 0.005) * 165.0 - 165.0;
            grow_h = (1.0 - z * 0.005) * 136.0 - 136.0;
            left = (x - 95.0) - grow_w * 0.5;
            top = ((y + z) - 1.1e+02) - grow_h * 0.5;
            right = left + 165.0 + grow_w;
            bottom = top + 136.0 + grow_h;
            if substate < 3 {
                u1 = 331.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 5 {
                u1 = 497.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 663.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 7 {
                u1 = 663.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 829.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 8 {
                u1 = 829.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 995.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 165.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 331.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 165.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 331.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 497.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 663.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if 0x18 < substate {
                u1 = 663.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 829.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            }
            sheet = 22;
        }
        150 | 151 => {
            grow_w = (1.0 - z * 0.005) * 167.0 - 167.0;
            grow_h = (1.0 - z * 0.005) * 1.6e+02 - 1.6e+02;
            left = (x - 113.5) - grow_w * 0.5;
            top = ((y + z) - 1.2e+02) - grow_h * 0.5;
            right = left + 167.0 + grow_w;
            bottom = top + 1.6e+02 + grow_h;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 167.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 7 {
                u1 = 167.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 9 {
                u1 = 335.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 503.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 671.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 839.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 839.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1007.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 167.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 167.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 335.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 503.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            }
            sheet = 23;
        }
        200 => {
            left = x - 54.0;
            top = (y + z) - 73.5;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 4 {
                u1 = 671.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 7.8e+02 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 7 {
                u1 = 7.8e+02 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 889.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 9 {
                u1 = 889.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 998.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 108.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = 217.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 326.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if 0xd < substate {
                u1 = 326.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 435.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            }
            sheet = 23;
        }
        201 => {
            left = x - 46.0;
            top = (y + z) - 54.5;
            right = left + 92.0;
            bottom = top + 88.0;
            if substate < 5 {
                u1 = 439.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 532.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            } else if 4 < substate {
                u1 = 532.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 625.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            }
            sheet = 23;
        }
        202 => {
            left = x - 48.0;
            top = (y + z) - 1.1e+02;
            right = left + 78.0;
            bottom = top + 136.0;
            if substate < 6 {
                u1 = 449.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 528.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 10 {
                u1 = 528.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 607.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 607.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 686.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if 0xf < substate {
                u1 = 686.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 765.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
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

/// Transcrit de `FUN_00524aa0` par `Tools/gen_body_sprites.py`.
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
            left = x - 48.0;
            top = (y + z) - 63.0;
            right = left + 96.0;
            bottom = top + 87.0;
            if substate < 8 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 97.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 97.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 194.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 291.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x17 < substate {
                u0 = 291.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 0;
        }
        1 | 5 | 7 => {
            left = x - 65.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 131.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u1 = 131.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 263.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 263.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 395.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 527.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 527.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 659.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 659.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 791.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 791.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 791.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 0;
        }
        2 | 6 | 8 => {
            left = x - 65.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 132.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u0 = 132.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 264.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 264.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 396.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 528.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 528.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 6.6e+02 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.6e+02 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 792.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 792.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 0;
        }
        3 => {
            left = x - 49.0;
            top = (y + z) - 85.0;
            right = left + 98.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u0 = 693.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 10 {
                u0 = 594.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 693.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 495.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 594.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 396.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 495.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 297.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 198.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 297.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 99.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 198.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u1 = 99.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            }
            sheet = 0;
        }
        4 => {
            left = x - 58.0;
            top = (y + z) - 8e+01;
            right = left + 117.0;
            bottom = top + 1.2e+02;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 118.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 10 {
                u0 = 118.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 236.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 236.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 354.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 472.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 472.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 5.9e+02 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 5.9e+02 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 708.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 826.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 826.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u1 = 944.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            }
            sheet = 0;
        }
        10 => {
            left = x - 51.0;
            top = (y + z) - 103.0;
            right = left + 102.0;
            bottom = top + 127.0;
            u0 = 0.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 102.0 / sheet_w;
            v1 = 607.0 / sheet_h;
            sheet = 0;
        }
        11 => {
            left = x - (1.0 - z * 0.005) * 5e+01;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 102.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 204.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        12 | 18 => {
            left = x - (1.0 - z * 0.005) * 5e+01;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 407.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 509.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        13 | 15 | 19 => {
            left = x - (1.0 - z * 0.005) * 5e+01;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 408.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 5.1e+02 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        14 | 17 => {
            left = x - (1.0 - z * 0.005) * 5e+01;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 5.1e+02 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        16 => {
            left = x - (1.0 - z * 0.005) * 5e+01;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 509.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 0;
        }
        21 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 178.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 178.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 357.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 536.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 536.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 715.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 179.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 179.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 358.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 537.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 537.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 716.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 46.0;
                top = (y + z) - 101.0;
                right = left + 92.0;
                bottom = top + 162.0;
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 93.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 93.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 186.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                left = x - 45.0;
                top = (y + z) - 68.0;
                right = left + 95.0;
                bottom = top + 143.0;
                if substate < 6 {
                    u0 = 372.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 468.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 468.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 564.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 564.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 6.6e+02 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 6.6e+02 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 756.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    top = (y + z) - 94.0;
                    right = (x - 46.0) + 93.0;
                    bottom = top + 149.0;
                } else {
                    top = (y + z) - 101.0;
                    right = (x - 46.0) + 92.0;
                    bottom = top + 162.0;
                }
                left = x - 46.0;
                if substate < 6 {
                    u1 = 259.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 353.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u1 = 353.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 447.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u0 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    top = (y + z) - 94.0;
                    right = (x - 46.0) + 93.0;
                    bottom = top + 149.0;
                } else {
                    top = (y + z) - 101.0;
                    right = (x - 46.0) + 92.0;
                    bottom = top + 162.0;
                }
                left = x - 46.0;
                if substate < 6 {
                    u0 = 2.6e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 354.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u0 = 354.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 448.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u0 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    left = x - 64.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 45.0;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 129.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 129.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 259.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 563.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 659.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 659.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 755.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 5e+01;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 0;
            } else {
                if substate < 9 {
                    left = x - 64.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 45.0;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 1.3e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 1.3e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 2.6e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 564.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 6.6e+02 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 6.6e+02 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 756.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 0;
            }
        }
        30 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        31 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        32 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 731.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 822.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        33 => {
            left = (x - 48.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 822.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 913.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 74.0;
                top = (y + z) - 1.1e+02;
                right = left + 1.3e+02;
                bottom = top + 135.0;
                sheet = 10;
            } else {
                left = x - 49.0;
                top = (y + z) - 107.0;
                right = left + 138.0;
                bottom = top + 132.0;
                sheet = 1;
            }
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 131.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 9 {
                u0 = 131.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 262.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 262.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 393.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 393.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u1 = 524.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 838.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u1 = 977.0 / sheet_w;
                v1 = 755.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 0.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x1d {
                u0 = 139.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 278.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 417.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            }
        }
        40 | 70 | 130 => {
            if substate < 0xb {
                left = x - 66.0;
                right = left + 152.0;
                sheet = 10;
            } else {
                left = x - 51.0;
                right = left + 116.0;
                sheet = 1;
            }
            top = (y + z) - 98.0;
            bottom = top + 122.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 153.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 7 {
                u0 = 153.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u0 = 306.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 459.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 459.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 468.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 585.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 585.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 702.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 702.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 819.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if 0x14 < substate {
                u0 = 819.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 936.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                top = (y + z) - 99.0;
                right = (x - 49.0) + 121.0;
                bottom = top + 123.0;
                sheet = 10;
            } else {
                top = (y + z) - 9e+01;
                right = (x - 49.0) + 138.0;
                bottom = top + 114.0;
                sheet = 1;
            }
            left = x - 49.0;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 122.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 10 {
                u0 = 122.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 244.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 244.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 366.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 366.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u1 = 488.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 0.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 139.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 139.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 278.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 278.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 417.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 417.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 556.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 556.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u1 = 695.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0xf {
                left = x - 92.0;
                top = (y + z) - 101.0;
                right = left + 136.0;
                bottom = top + 154.0;
                sheet = 10;
            } else {
                left = x - 78.0;
                top = (y + z) - 82.0;
                right = left + 1.4e+02;
                bottom = top + 115.0;
                sheet = 2;
            }
            if substate < 4 {
                u0 = 8.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 155.0 / sheet_h;
            } else if substate < 7 {
                u0 = 8.8e+02 / sheet_w;
                v0 = 155.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 3.1e+02 / sheet_h;
            } else if substate < 10 {
                u0 = 8.8e+02 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 465.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 8.8e+02 / sheet_w;
                v0 = 465.0 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 6.2e+02 / sheet_h;
            } else if substate < 0xf {
                u0 = 8.8e+02 / sheet_w;
                v0 = 6.2e+02 / sheet_h;
                u1 = 1019.0 / sheet_w;
                v1 = 775.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 141.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 141.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 282.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 282.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 423.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if 0x20 < substate {
                u0 = 423.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 564.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            }
        }
        45 | 46 | 71 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 58.0;
                top = (y + z) - (1.0 - z * 0.005) * 100.5;
                right = (1.0 - z * 0.005) * 116.0 + left;
                bottom = (1.0 - z * 0.005) * 157.0 + top;
                sheet = 10;
            } else {
                left = x - (1.0 - z * 0.005) * 4e+01;
                top = (y + z) - (1.0 - z * 0.005) * 100.5;
                right = (1.0 - z * 0.005) * 1.4e+02 + left;
                bottom = (1.0 - z * 0.005) * 141.0 + top;
                sheet = 1;
            }
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 117.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 7 {
                u0 = 117.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 234.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u0 = 234.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 351.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 351.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u1 = 468.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 564.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 705.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 705.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 846.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 846.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 987.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u1 = 141.0 / sheet_w;
                v1 = 764.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 141.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u1 = 282.0 / sheet_w;
                v1 = 764.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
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
                u0 = 7.8e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u0 = 7.8e+02 / sheet_w;
                v0 = 94.0 / sheet_h;
                u1 = 8.8e+02 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u0 = 4.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 592.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 10;
        }
        49 | 52 => {
            left = x - 47.0;
            top = (y + z) - 58.0;
            right = left + 94.0;
            bottom = top + 82.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 95.0 / sheet_w;
            v1 = 83.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            if substate < 9 {
                u0 = 0.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 94.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 94.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 188.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if 10 < substate {
                u0 = 188.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u1 = 282.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            }
            sheet = 1;
        }
        51 => {
            left = x - 48.0;
            top = (y + z) - 64.0;
            right = left + 96.0;
            bottom = top + 89.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u0 = 95.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 192.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0xd {
                u0 = 192.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 289.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 289.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 386.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if 0x12 < cycle {
                u0 = 386.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 10;
        }
        53 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            u0 = 282.0;
            u1 = 376.0;
            if substate < 3 {
                u0 = 0.0;
                u1 = 94.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 1.3e+02 / sheet_h;
            v1 = 229.0 / sheet_h;
            sheet = 1;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 3e+01;
            top = (y + z) - (1.0 - z * 0.005) * 44.5;
            right = (1.0 - z * 0.005) * 6e+01 + left;
            bottom = (1.0 - z * 0.005) * 89.0 + top;
            u0 = 5.4e+02 / sheet_w;
            v0 = 2.2e+02 / sheet_h;
            u1 = 601.0 / sheet_w;
            v1 = 3.1e+02 / sheet_h;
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
            left = x - (1.0 - z * 0.005) * 72.5;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 145.0 + left;
            bottom = (1.0 - z * 0.005) * 132.0 + top;
            if substate < 4 {
                u0 = 0.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 146.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 7 {
                u0 = 146.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 292.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 292.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 438.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 584.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if 0x12 < substate {
                u0 = 584.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u1 = 7.3e+02 / sheet_w;
                v1 = 373.0 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 77.5;
            top = (y + 2e+01 + z) - (1.0 - z * 0.005) * 65.0;
            right = (1.0 - z * 0.005) * 155.0 + left;
            bottom = (1.0 - z * 0.005) * 9e+01 + top;
            if substate < 3 {
                u0 = 156.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate == 3 {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 156.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 7 {
                u0 = 156.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 156.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if 10 < substate {
                u0 = 156.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u1 = 312.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 61.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 42.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 61.0) - jitter_y;
            right = (1.0 - z * 0.005) * 9e+01 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 0;
        }
        100 | 101 => {
            left = x - 99.0;
            top = (y + z) - 63.0;
            right = left + 158.0;
            bottom = top + 86.0;
            if substate < 2 {
                u0 = 5.7e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 729.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 4 {
                u0 = 729.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 888.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 6 {
                u0 = 159.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 7 {
                u0 = 318.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 477.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 8 {
                u0 = 477.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 9 {
                u0 = 636.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 795.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x33 {
                u0 = 795.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x37 {
                u0 = 0.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            } else {
                u0 = 159.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            }
            sheet = 2;
        }
        110 | 111 => {
            left = x - (1.0 - z * 0.005) * 60.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 153.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 154.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 5 {
                u0 = 154.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 308.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 7 {
                u0 = 308.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 462.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 8 {
                u0 = 462.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 616.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 616.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 7.7e+02 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 7.7e+02 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 0.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 154.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if 0x18 < substate {
                u0 = 154.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 308.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            }
            sheet = 2;
        }
        140 | 143 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
            right = (1.0 - z * 0.005) * 165.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            if substate < 4 {
                u0 = 3.1e+02 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 476.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 7 {
                u0 = 476.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 642.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 10 {
                u0 = 642.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 808.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 808.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u1 = 974.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 0.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 166.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x1b {
                u0 = 332.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x21 {
                u0 = 498.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 664.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x24 {
                u0 = 664.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 8.3e+02 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x27 {
                u0 = 8.3e+02 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 996.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if 0x26 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 2;
        }
        141 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
            right = (1.0 - z * 0.005) * 165.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            cycle = substate % 7;
            if cycle < 3 {
                u0 = 8.3e+02 / sheet_w;
                v0 = 577.0 / sheet_h;
                u1 = 996.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if cycle < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if 4 < cycle {
                u0 = 166.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 2;
        }
        142 => {
            left = x - (1.0 - z * 0.005) * 7e+01;
            top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
            right = (1.0 - z * 0.005) * 165.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            if substate < 3 {
                u0 = 332.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 5 {
                u0 = 498.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 664.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 7 {
                u0 = 664.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 8.3e+02 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 8 {
                u0 = 8.3e+02 / sheet_w;
                v0 = 714.0 / sheet_h;
                u1 = 996.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 166.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 332.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 166.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 166.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 332.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 332.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 498.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 498.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 664.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if 0x18 < substate {
                u0 = 664.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u1 = 8.3e+02 / sheet_w;
                v1 = 988.0 / sheet_h;
            }
            sheet = 2;
        }
        150 | 151 => {
            left = x - (1.0 - z * 0.005) * 53.5;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 167.0 + left;
            bottom = (1.0 - z * 0.005) * 1.6e+02 + top;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 168.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 7 {
                u0 = 168.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 9 {
                u0 = 336.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 504.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 672.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 8.4e+02 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 8.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1008.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 168.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 168.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 336.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 336.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 504.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if 0x15 < substate {
                u0 = 504.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 672.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            }
            sheet = 3;
        }
        200 => {
            left = x - 54.0;
            top = (y + z) - 73.5;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 4 {
                u0 = 672.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 781.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 7 {
                u0 = 781.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 8.9e+02 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 9 {
                u0 = 8.9e+02 / sheet_w;
                v0 = 161.0 / sheet_h;
                u1 = 999.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 109.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 109.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 218.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xe {
                u0 = 218.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 327.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if 0xd < substate {
                u0 = 327.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 436.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            }
            sheet = 3;
        }
        201 => {
            left = x - 46.0;
            top = (y + z) - 54.5;
            right = left + 92.0;
            bottom = top + 88.0;
            if substate < 5 {
                u0 = 4.4e+02 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 533.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            } else if 4 < substate {
                u0 = 533.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u1 = 626.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            }
            sheet = 3;
        }
        202 => {
            left = x - 3e+01;
            top = (y + z) - 1.1e+02;
            right = left + 78.0;
            bottom = top + 136.0;
            if substate < 6 {
                u0 = 4.5e+02 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 529.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 10 {
                u0 = 529.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 608.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 608.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 687.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if 0xf < substate {
                u0 = 687.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u1 = 766.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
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

/// Transcrit de `FUN_0052f520` par `Tools/gen_body_sprites.py`.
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
            left = x - 48.0;
            top = (y + z) - 63.0;
            right = left + 96.0;
            bottom = top + 87.0;
            if substate < 8 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 96.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 96.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 193.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 2.9e+02 / sheet_w;
                v1 = 88.0 / sheet_h;
            } else if 0x17 < substate {
                u1 = 2.9e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 88.0 / sheet_h;
            }
            sheet = 20;
        }
        1 | 5 | 7 => {
            left = x - 67.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 131.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u1 = 131.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 263.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 263.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 395.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 527.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 527.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 659.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 659.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 791.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 791.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 791.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 20;
        }
        2 | 6 | 8 => {
            left = x - 67.0;
            top = (y + z) - 7e+01;
            right = left + 131.0;
            bottom = top + 89.0;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 132.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 10 {
                u0 = 132.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 264.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 264.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 396.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 396.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 528.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 528.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 6.6e+02 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 6.6e+02 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 792.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 792.0 / sheet_w;
                v0 = 96.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 186.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 792.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 924.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 20;
        }
        3 => {
            left = x - 49.0;
            top = (y + z) - 85.0;
            right = left + 98.0;
            bottom = top + 1.3e+02;
            if substate < 5 {
                u1 = 692.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 791.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 10 {
                u1 = 593.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 692.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 494.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 593.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 395.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 494.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 296.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 395.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 197.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 296.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 98.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 197.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 192.0 / sheet_h;
                u0 = 98.0 / sheet_w;
                v1 = 323.0 / sheet_h;
            }
            sheet = 20;
        }
        4 => {
            left = x - 6e+01;
            top = (y + z) - 8e+01;
            right = left + 117.0;
            bottom = top + 1.2e+02;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 117.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 10 {
                u1 = 117.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 235.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 235.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 353.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 471.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 471.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 589.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 589.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 707.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 825.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 825.0 / sheet_w;
                v0 = 352.0 / sheet_h;
                u0 = 943.0 / sheet_w;
                v1 = 473.0 / sheet_h;
            }
            sheet = 20;
        }
        10 => {
            left = x - 51.0;
            top = (y + z) - 103.0;
            right = left + 102.0;
            bottom = top + 127.0;
            u1 = -1.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 101.0 / sheet_w;
            v1 = 607.0 / sheet_h;
            sheet = 20;
        }
        11 => {
            left = x - (1.0 - z * 0.005) * 52.0;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 101.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 203.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        12 | 15 | 18 => {
            left = x - (1.0 - z * 0.005) * 52.0;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 407.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 509.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        13 | 19 => {
            left = x - (1.0 - z * 0.005) * 52.0;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 408.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 5.1e+02 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        14 | 16 => {
            left = x - (1.0 - z * 0.005) * 52.0;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 509.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 203.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u1 = 305.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 407.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        17 => {
            left = x - (1.0 - z * 0.005) * 52.0;
            top = (y + z) - (1.0 - z * 0.005) * 102.0;
            right = (1.0 - z * 0.005) * 101.0 + left;
            bottom = (1.0 - z * 0.005) * 126.0 + top;
            if substate < 2 {
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 5.1e+02 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 612.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 204.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 306.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            } else if 0x10 < substate {
                u0 = 306.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 408.0 / sheet_w;
                v1 = 607.0 / sheet_h;
            }
            sheet = 20;
        }
        21 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 178.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 178.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 357.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 357.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 536.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 536.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u0 = 715.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        22 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u0 = 0.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u1 = 102.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 89.0;
                top = (y + z) - 67.0;
                right = left + 178.0;
                bottom = top + 95.0;
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 179.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 179.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 358.0 / sheet_w;
                    v1 = 703.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 358.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 537.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 537.0 / sheet_w;
                    v0 = 608.0 / sheet_h;
                    u1 = 716.0 / sheet_w;
                    v1 = 704.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        23 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 46.0;
                top = (y + z) - 101.0;
                right = left + 92.0;
                bottom = top + 162.0;
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 92.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 92.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 185.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 185.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 278.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 278.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 371.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        24 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                left = x - 5e+01;
                top = (y + z) - 68.0;
                right = left + 95.0;
                bottom = top + 143.0;
                if substate < 6 {
                    u1 = 371.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 467.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 467.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 563.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 563.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 659.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 659.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 755.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        25 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 45.0;
                    top = (y + z) - 94.0;
                    right = left + 93.0;
                    bottom = top + 149.0;
                } else {
                    left = x - 46.0;
                    top = (y + z) - 101.0;
                    right = left + 92.0;
                    bottom = top + 162.0;
                }
                if substate < 6 {
                    u1 = 259.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 353.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u1 = 353.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 447.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u1 = 185.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 278.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 278.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 371.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        26 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 48.0;
                    top = (y + z) - 94.0;
                    right = left + 93.0;
                    bottom = top + 149.0;
                } else {
                    left = x - 46.0;
                    top = (y + z) - 101.0;
                    right = left + 92.0;
                    bottom = top + 162.0;
                }
                if substate < 6 {
                    u0 = 2.6e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 354.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 9 {
                    u0 = 354.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 448.0 / sheet_w;
                    v1 = 1.02e+03 / sheet_h;
                } else if substate < 0xc {
                    u1 = 186.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 279.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 279.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 372.0 / sheet_w;
                    v1 = 867.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        27 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 66.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 5e+01;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u1 = -1.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 129.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u1 = 129.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u0 = 259.0 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u1 = 563.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 659.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u1 = 659.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u0 = 755.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        28 => {
            if substate < 2 {
                left = x - 52.0;
                top = (y + z) - 102.0;
                right = left + 101.0;
                bottom = top + 126.0;
                u1 = -1.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 101.0 / sheet_w;
                v1 = 607.0 / sheet_h;
                sheet = 20;
            } else {
                if substate < 9 {
                    left = x - 66.0;
                    top = (y + z) - 63.0;
                    right = left + 129.0;
                    bottom = top + 126.0;
                } else {
                    left = x - 5e+01;
                    top = (y + z) - 88.0;
                    right = left + 95.0;
                    bottom = top + 143.0;
                }
                if substate < 6 {
                    u0 = 0.0 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 1.3e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 9 {
                    u0 = 1.3e+02 / sheet_w;
                    v0 = 8.7e+02 / sheet_h;
                    u1 = 2.6e+02 / sheet_w;
                    v1 = 997.0 / sheet_h;
                } else if substate < 0xc {
                    u0 = 564.0 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 6.6e+02 / sheet_w;
                    v1 = 848.0 / sheet_h;
                } else if 0xb < substate {
                    u0 = 6.6e+02 / sheet_w;
                    v0 = 704.0 / sheet_h;
                    u1 = 756.0 / sheet_w;
                    v1 = 848.0 / sheet_h;
                }
                sheet = 20;
            }
        }
        30 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        31 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u0 = 6.4e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u1 = 731.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        32 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 7.3e+02 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 821.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        33 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 71.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 821.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 912.0 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 56.0;
                top = (y + z) - 1.1e+02;
                right = left + 1.3e+02;
                bottom = top + 135.0;
                sheet = 30;
            } else {
                left = x - 89.0;
                top = (y + z) - 107.0;
                right = left + 138.0;
                bottom = top + 132.0;
                sheet = 21;
            }
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 1.3e+02 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 9 {
                u1 = 1.3e+02 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 261.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 261.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 392.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 392.0 / sheet_w;
                v0 = 2.2e+02 / sheet_h;
                u0 = 523.0 / sheet_w;
                v1 = 356.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 837.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u0 = 976.0 / sheet_w;
                v1 = 755.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = -1.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x1d {
                u1 = 138.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 277.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 416.0 / sheet_w;
                v0 = 764.0 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 897.0 / sheet_h;
            }
        }
        40 | 70 | 130 => {
            if substate < 0xb {
                left = x - 86.0;
                right = left + 152.0;
                sheet = 30;
            } else {
                left = x - 65.0;
                right = left + 116.0;
                sheet = 21;
            }
            top = (y + z) - 98.0;
            bottom = top + 122.0;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 152.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 7 {
                u1 = 152.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 305.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 9 {
                u1 = 305.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 458.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 458.0 / sheet_w;
                v0 = 9e+01 / sheet_h;
                u0 = 611.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 467.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 584.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 584.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 701.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 701.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 818.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            } else if 0x14 < substate {
                u1 = 818.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 935.0 / sheet_w;
                v1 = 123.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 72.0;
                top = (y + z) - 99.0;
                right = left + 121.0;
                bottom = top + 123.0;
                sheet = 30;
            } else {
                left = x - 89.0;
                top = (y + z) - 9e+01;
                right = left + 138.0;
                bottom = top + 114.0;
                sheet = 21;
            }
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 121.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 10 {
                u1 = 121.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 243.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 243.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 365.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 365.0 / sheet_w;
                v0 = 5.2e+02 / sheet_h;
                u0 = 487.0 / sheet_w;
                v1 = 644.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = -1.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 138.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 138.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 277.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 277.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 416.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 416.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 555.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 555.0 / sheet_w;
                v0 = 9e+02 / sheet_h;
                u0 = 694.0 / sheet_w;
                v1 = 1015.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0xf {
                left = x - 44.0;
                top = (y + z) - 101.0;
                right = left + 136.0;
                bottom = top + 154.0;
                sheet = 30;
            } else {
                left = x - 62.0;
                top = (y + z) - 82.0;
                right = left + 1.4e+02;
                bottom = top + 115.0;
                sheet = 22;
            }
            if substate < 4 {
                u1 = 879.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 155.0 / sheet_h;
            } else if substate < 7 {
                u1 = 879.0 / sheet_w;
                v0 = 155.0 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 3.1e+02 / sheet_h;
            } else if substate < 10 {
                u1 = 879.0 / sheet_w;
                v0 = 3.1e+02 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 465.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 879.0 / sheet_w;
                v0 = 465.0 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 6.2e+02 / sheet_h;
            } else if substate < 0xf {
                u1 = 879.0 / sheet_w;
                v0 = 6.2e+02 / sheet_h;
                u0 = 1018.0 / sheet_w;
                v1 = 775.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1.4e+02 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 1.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 281.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 281.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 422.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            } else if 0x20 < substate {
                u1 = 422.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 563.0 / sheet_w;
                v1 = 116.0 / sheet_h;
            }
        }
        45 | 46 | 71 => {
            if substate < 0xc {
                left = x - (1.0 - z * 0.005) * 58.0;
                top = (y + z) - (1.0 - z * 0.005) * 100.5;
                right = (1.0 - z * 0.005) * 116.0 + left;
                bottom = (1.0 - z * 0.005) * 157.0 + top;
                sheet = 30;
            } else {
                left = x - (1.0 - z * 0.005) * 1e+02;
                top = (y + z) - (1.0 - z * 0.005) * 100.5;
                right = (1.0 - z * 0.005) * 1.4e+02 + left;
                bottom = (1.0 - z * 0.005) * 141.0 + top;
                sheet = 21;
            }
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 116.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 7 {
                u1 = 116.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 233.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 10 {
                u1 = 233.0 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 3.5e+02 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 3.5e+02 / sheet_w;
                v0 = 3.6e+02 / sheet_h;
                u0 = 467.0 / sheet_w;
                v1 = 518.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 563.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 704.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 704.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 845.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 845.0 / sheet_w;
                v0 = 4.8e+02 / sheet_h;
                u0 = 986.0 / sheet_w;
                v1 = 622.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 622.0 / sheet_h;
                u0 = 1.4e+02 / sheet_w;
                v1 = 764.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 1.4e+02 / sheet_w;
                v0 = 622.0 / sheet_h;
                u0 = 281.0 / sheet_w;
                v1 = 764.0 / sheet_h;
            }
        }
        48 | 55 | 59 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 99.0;
                bottom = top + 93.0;
            } else {
                left = x - 51.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
            if substate < 4 {
                u1 = 779.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 94.0 / sheet_h;
            } else if substate < 8 {
                u1 = 779.0 / sheet_w;
                v0 = 94.0 / sheet_h;
                u0 = 879.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 7 < substate {
                u1 = 489.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 591.0 / sheet_w;
                v1 = 76.0 / sheet_h;
            }
            sheet = 30;
        }
        49 | 52 => {
            left = x - 47.0;
            top = (y + z) - 58.0;
            right = left + 94.0;
            bottom = top + 82.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 94.0 / sheet_w;
            v1 = 83.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            if substate < 9 {
                u1 = -1.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 93.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 93.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 187.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            } else if 10 < substate {
                u1 = 187.0 / sheet_w;
                v0 = 1.3e+02 / sheet_h;
                u0 = 281.0 / sheet_w;
                v1 = 229.0 / sheet_h;
            }
            sheet = 21;
        }
        51 => {
            left = x - 48.0;
            top = (y + z) - 64.0;
            right = left + 96.0;
            bottom = top + 89.0;
            cycle = substate % 0x18;
            if cycle < 5 {
                u1 = 94.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 191.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0xd {
                u1 = 191.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 288.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 288.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 385.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            } else if 0x12 < cycle {
                u1 = 385.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 9e+01 / sheet_h;
            }
            sheet = 30;
        }
        53 => {
            left = x - 48.0;
            top = (y + z) - 72.0;
            right = left + 93.0;
            bottom = top + 98.0;
            u1 = 281.0;
            u0 = 375.0;
            if substate < 3 {
                u1 = -1.0;
                u0 = 93.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 1.3e+02 / sheet_h;
            v1 = 229.0 / sheet_h;
            sheet = 21;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 3e+01;
            top = (y + z) - (1.0 - z * 0.005) * 44.5;
            right = (1.0 - z * 0.005) * 6e+01 + left;
            bottom = (1.0 - z * 0.005) * 89.0 + top;
            u1 = 539.0 / sheet_w;
            v0 = 2.2e+02 / sheet_h;
            u0 = 6e+02 / sheet_w;
            v1 = 3.1e+02 / sheet_h;
            sheet = 30;
        }
        56 => {
            if substate < 8 {
                left = x - 49.5;
                top = (y + z) - 46.5;
                right = left + 99.0;
                bottom = top + 93.0;
            } else {
                left = x - 51.5;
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
                left = x - 42.5;
                top = (y + z) - 46.5;
                right = left + 92.0;
                bottom = top + 102.0;
            } else {
                left = x - 51.5;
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
                left = x - 42.5;
                top = (y + z) - 46.5;
                right = left + 92.0;
                bottom = top + 102.0;
            } else {
                left = x - 51.5;
                top = (y + z) - 46.5;
                right = left + 101.0;
                bottom = top + 75.0;
            }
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
            left = x - (1.0 - z * 0.005) * 72.5;
            top = (y + z) - (1.0 - z * 0.005) * 86.0;
            right = (1.0 - z * 0.005) * 145.0 + left;
            bottom = (1.0 - z * 0.005) * 132.0 + top;
            if substate < 4 {
                u1 = -1.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 145.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 7 {
                u1 = 145.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 291.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 291.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 437.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 583.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            } else if 0x12 < substate {
                u1 = 583.0 / sheet_w;
                v0 = 2.4e+02 / sheet_h;
                u0 = 729.0 / sheet_w;
                v1 = 373.0 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 77.5;
            top = (y + 2e+01 + z) - (1.0 - z * 0.005) * 65.0;
            right = (1.0 - z * 0.005) * 155.0 + left;
            bottom = (1.0 - z * 0.005) * 9e+01 + top;
            if substate < 3 {
                u1 = 155.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate == 3 {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 155.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 7 {
                u1 = 155.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 155.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            } else if 10 < substate {
                u1 = 155.0 / sheet_w;
                v0 = 3.8e+02 / sheet_h;
                u0 = 311.0 / sheet_w;
                v1 = 471.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 42.0) - jitter_x;
            top = ((y + z) - 61.0) - jitter_y;
            right = left + 9e+01;
            bottom = top + 96.0;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        99 => {
            left = (x - (1.0 - z * 0.005) * 42.0) - jitter_x;
            top = ((y + z) - (1.0 - z * 0.005) * 61.0) - jitter_y;
            right = (1.0 - z * 0.005) * 9e+01 + left;
            bottom = (1.0 - z * 0.005) * 96.0 + top;
            u1 = 639.0 / sheet_w;
            v0 = 4.8e+02 / sheet_h;
            u0 = 7.3e+02 / sheet_w;
            v1 = 576.0 / sheet_h;
            sheet = 20;
        }
        100 | 101 => {
            left = x - 59.0;
            top = (y + z) - 63.0;
            right = left + 158.0;
            bottom = top + 86.0;
            if substate < 2 {
                u1 = 569.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 728.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 4 {
                u1 = 728.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 887.0 / sheet_w;
                v1 = 87.0 / sheet_h;
            } else if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 6 {
                u1 = 158.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 7 {
                u1 = 317.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 476.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 8 {
                u1 = 476.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 9 {
                u1 = 635.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 794.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x33 {
                u1 = 794.0 / sheet_w;
                v0 = 1.2e+02 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 207.0 / sheet_h;
            } else if substate < 0x37 {
                u1 = -1.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            } else {
                u1 = 158.0 / sheet_w;
                v0 = 207.0 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 294.0 / sheet_h;
            }
            sheet = 22;
        }
        110 | 111 => {
            left = x - (1.0 - z * 0.005) * 92.5;
            top = (y + z) - (1.0 - z * 0.005) * 8e+01;
            right = (1.0 - z * 0.005) * 153.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 153.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 5 {
                u1 = 153.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 307.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 7 {
                u1 = 307.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 461.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 8 {
                u1 = 461.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 615.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 615.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 769.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 769.0 / sheet_w;
                v0 = 3e+02 / sheet_h;
                u0 = 923.0 / sheet_w;
                v1 = 437.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = -1.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 153.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if 0x18 < substate {
                u1 = 153.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 307.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            }
            sheet = 22;
        }
        140 | 143 => {
            left = x - (1.0 - z * 0.005) * 95.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
            right = (1.0 - z * 0.005) * 165.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            if substate < 4 {
                u1 = 309.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 475.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 7 {
                u1 = 475.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 641.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 10 {
                u1 = 641.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 807.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 807.0 / sheet_w;
                v0 = 4.4e+02 / sheet_h;
                u0 = 973.0 / sheet_w;
                v1 = 577.0 / sheet_h;
            } else if substate < 0xd {
                u1 = -1.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 165.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x1b {
                u1 = 331.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x21 {
                u1 = 497.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 663.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x24 {
                u1 = 663.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 829.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if substate < 0x27 {
                u1 = 829.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 995.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if 0x26 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 22;
        }
        141 => {
            left = x - (1.0 - z * 0.005) * 95.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
            right = (1.0 - z * 0.005) * 165.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            cycle = substate % 7;
            if cycle < 3 {
                u1 = 829.0 / sheet_w;
                v0 = 577.0 / sheet_h;
                u0 = 995.0 / sheet_w;
                v1 = 714.0 / sheet_h;
            } else if cycle < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if 4 < cycle {
                u1 = 165.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            }
            sheet = 22;
        }
        142 => {
            left = x - (1.0 - z * 0.005) * 95.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.1e+02;
            right = (1.0 - z * 0.005) * 165.0 + left;
            bottom = (1.0 - z * 0.005) * 136.0 + top;
            if substate < 3 {
                u1 = 331.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 5 {
                u1 = 497.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 663.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 7 {
                u1 = 663.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 829.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 8 {
                u1 = 829.0 / sheet_w;
                v0 = 714.0 / sheet_h;
                u0 = 995.0 / sheet_w;
                v1 = 851.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 165.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 331.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 165.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 165.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 331.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 331.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 497.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 497.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 663.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            } else if 0x18 < substate {
                u1 = 663.0 / sheet_w;
                v0 = 851.0 / sheet_h;
                u0 = 829.0 / sheet_w;
                v1 = 988.0 / sheet_h;
            }
            sheet = 22;
        }
        150 | 151 => {
            left = x - (1.0 - z * 0.005) * 113.5;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 167.0 + left;
            bottom = (1.0 - z * 0.005) * 1.6e+02 + top;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 167.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 7 {
                u1 = 167.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 9 {
                u1 = 335.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 503.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 671.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 839.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 839.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1007.0 / sheet_w;
                v1 = 161.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 167.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 167.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 335.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 335.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 503.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            } else if 0x15 < substate {
                u1 = 503.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 671.0 / sheet_w;
                v1 = 322.0 / sheet_h;
            }
            sheet = 23;
        }
        200 => {
            left = x - 54.0;
            top = (y + z) - 73.5;
            right = left + 108.0;
            bottom = top + 107.0;
            if substate < 4 {
                u1 = 671.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 7.8e+02 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 7 {
                u1 = 7.8e+02 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 889.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 9 {
                u1 = 889.0 / sheet_w;
                v0 = 161.0 / sheet_h;
                u0 = 998.0 / sheet_w;
                v1 = 269.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 108.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 108.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 217.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if substate < 0xe {
                u1 = 217.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 326.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            } else if 0xd < substate {
                u1 = 326.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 435.0 / sheet_w;
                v1 = 4.3e+02 / sheet_h;
            }
            sheet = 23;
        }
        201 => {
            left = x - 46.0;
            top = (y + z) - 54.5;
            right = left + 92.0;
            bottom = top + 88.0;
            if substate < 5 {
                u1 = 439.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 532.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            } else if 4 < substate {
                u1 = 532.0 / sheet_w;
                v0 = 322.0 / sheet_h;
                u0 = 625.0 / sheet_w;
                v1 = 411.0 / sheet_h;
            }
            sheet = 23;
        }
        202 => {
            left = x - 48.0;
            top = (y + z) - 1.1e+02;
            right = left + 78.0;
            bottom = top + 136.0;
            if substate < 6 {
                u1 = 449.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 528.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 10 {
                u1 = 528.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 607.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 607.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 686.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
            } else if 0xf < substate {
                u1 = 686.0 / sheet_w;
                v0 = 8.7e+02 / sheet_h;
                u0 = 765.0 / sheet_w;
                v1 = 1007.0 / sheet_h;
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
