//! Le corps de la sorte 6 : `FUN_00698d00` (joueur 0), `FUN_006a2b30`
//! (joueur 1), et sa traînée, `FUN_0069dee0` et `FUN_006a7d10`.

use super::{Body, BodyFrame};
use crate::rng::Rng;

/// Le dessin de la sorte 6.
pub const BODY: Body = Body {
    sheet,
    draw: [p0, p1],
    trail: [trail_p0, trail_p1],
};

/// Le fichier de la feuille d'un emplacement (`FUN_00409f50`, `FUN_00409ff0`) :
/// ses feuilles `B`.
fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "B_00.ghp",
        1 => "B_01.ghp",
        2 => "B_02.ghp",
        3 => "B_03.ghp",
        4 => "B_04.ghp",
        5 => "B_05.ghp",
        6 => "B_06.ghp",
        10 => "B_10.ghp",
        0x0f => "CUT_IN_B.ghp",
        0x14 => "B_00_2.ghp",
        0x15 => "B_01_2.ghp",
        0x16 => "B_02_2.ghp",
        0x17 => "B_03_2.ghp",
        0x18 => "B_04_2.ghp",
        0x19 => "B_05_2.ghp",
        0x1a => "B_06_2.ghp",
        0x1e => "B_10_2.ghp",
        0x23 => "CUT_IN_B_2.ghp",
        _ => return None,
    })
}

/// Transcrit de `FUN_00698d00` par `Tools/gen_body_sprites.py`.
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
            left = x - 105.0;
            top = (y + z) - 1.2e+02;
            right = left + 178.0;
            bottom = top + 152.0;
            cycle = substate % 0x42;
            if cycle < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 179.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 179.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 358.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x1a {
                u0 = 358.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 537.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x21 {
                u0 = 537.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 716.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 716.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 895.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x34 {
                u0 = 537.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 716.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x3b {
                u0 = 358.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 537.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if 0x3a < cycle {
                u0 = 179.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 358.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            }
            sheet = 0;
        }
        1 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 0;
        }
        2 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 0;
        }
        3 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 0;
        }
        4 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 0;
        }
        5 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 0;
        }
        6 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 0;
        }
        7 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 0;
        }
        8 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 1.2e+02;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            u0 = 542.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 721.0 / sheet_w;
            v1 = 179.0 / sheet_h;
            sheet = 1;
        }
        10 => {
            left = x - 122.0;
            top = (y + z) - 106.0;
            right = left + 183.0;
            bottom = top + 141.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 184.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            sheet = 1;
        }
        11 | 13 | 14 | 15 | 17 | 19 | 162 => {
            left = x - (1.0 - z * 0.005) * 1.2e+02;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            if substate < 2 {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 363.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            } else if 10 < substate {
                u0 = 363.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 542.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 1;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 9e+01;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 134.0 + left;
            bottom = (1.0 - z * 0.005) * 187.0 + top;
            if substate < 2 {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 9 {
                u0 = 723.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 858.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 8 < substate {
                left = x - (1.0 - z * 0.005) * 1.2e+02;
                top = (y + z) - (1.0 - z * 0.005) * 148.0;
                right = (1.0 - z * 0.005) * 178.0 + left;
                bottom = (1.0 - z * 0.005) * 178.0 + top;
                u0 = 363.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 542.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 1;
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
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 1.5e+02;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u0 = 656.0 / sheet_w;
                v0 = 189.0 / sheet_h;
                u1 = 897.0 / sheet_w;
                v1 = 367.0 / sheet_h;
                sheet = 1;
            }
        }
        22 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 0.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 207.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        23 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 207.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        24 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 414.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 621.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        25 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 1.5e+02;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u0 = 415.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u1 = 656.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 1;
            }
        }
        26 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 0.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u1 = 207.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 1;
            }
        }
        27 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 1.5e+02;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u0 = 656.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u1 = 897.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 1;
            }
        }
        28 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 207.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 1;
            }
        }
        30 => {
            left = (x - 58.0) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u1 = 794.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u0 = 953.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 3;
        }
        31 => {
            left = (x - 1e+02) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u0 = 795.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u1 = 954.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 3;
        }
        32 => {
            left = (x - 6e+01) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 136.0;
            bottom = top + 179.0;
            u0 = 267.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 404.0 / sheet_w;
            v1 = 723.0 / sheet_h;
            sheet = 4;
        }
        33 => {
            left = (x - 66.0) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 137.0;
            bottom = top + 144.0;
            u0 = 404.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 542.0 / sheet_w;
            v1 = 688.0 / sheet_h;
            sheet = 4;
        }
        38 | 45 | 71 | 120 | 150 | 151 => {
            cycle = substate % 0x19;
            if cycle < 0xb {
                left = x - (1.0 - z * 0.005) * 76.0;
                top = (y + z) - (1.0 - z * 0.005) * 105.0;
                right = (1.0 - z * 0.005) * 177.0 + left;
                bottom = (1.0 - z * 0.005) * 165.0 + top;
            } else {
                left = x - (1.0 - z * 0.005) * 1e+02;
                top = (y + z) - (1.0 - z * 0.005) * 118.0;
                right = (1.0 - z * 0.005) * 156.0 + left;
                bottom = (1.0 - z * 0.005) * 161.0 + top;
            }
            sheet = 3;
            if cycle < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 178.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xb {
                u0 = 178.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 356.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 356.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 513.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0xe {
                u0 = 513.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 6.7e+02 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 6.7e+02 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 827.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 827.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 984.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x15 {
                u0 = 0.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u1 = 157.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if cycle < 0x17 {
                u0 = 157.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u1 = 314.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 0x16 < cycle {
                u0 = 314.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u1 = 471.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 56.0;
                top = (y + z) - 1.1e+02;
                right = left + 179.0;
                bottom = top + 162.0;
            } else {
                left = x - 1e+02;
                top = (y + z) - 1.2e+02;
                right = left + 158.0;
                bottom = top + 156.0;
            }
            sheet = 3;
            if substate < 7 {
                u0 = 645.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u1 = 825.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 825.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u1 = 1005.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 159.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 318.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 477.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 477.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1c {
                u0 = 636.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 795.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 795.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 0.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            } else if 0x21 < substate {
                u0 = 159.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            }
        }
        40 | 70 | 110 => {
            if substate < 0xd {
                left = x - 75.0;
                top = (y + z) - 111.0;
                right = left + 1.9e+02;
                bottom = top + 161.0;
            } else {
                left = x - 135.0;
                top = (y + z) - 1.1e+02;
                right = left + 193.0;
                bottom = top + 158.0;
            }
            sheet = 2;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 191.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 191.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 382.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xc {
                top = (y + z) - 127.0;
                bottom = top + 161.0;
                u0 = 382.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 573.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 573.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 767.0 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 767.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 961.0 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 194.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 388.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 582.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 582.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 776.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 0x17 < substate {
                u0 = 776.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 9.7e+02 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 7e+01;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            } else if substate < 0x14 {
                left = x - 1.1e+02;
                top = (y + z) - 134.0;
                right = left + 266.0;
                bottom = top + 184.0;
            } else {
                left = x - 1.1e+02;
                top = (y + z) - 134.0;
                right = left + 213.0;
                bottom = top + 181.0;
            }
            sheet = 4;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 7 {
                u0 = 208.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 416.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 624.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 832.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 214.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 481.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 481.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 748.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 0.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 214.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 428.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 642.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0x12 {
                left = x - 1.1e+02;
                top = (y + z) - 125.0;
                right = left + 213.0;
                bottom = top + 181.0;
            } else if substate < 0x16 {
                left = x - 122.0;
                top = (y + z) - 126.0;
                right = left + 266.0;
                bottom = top + 184.0;
            } else {
                left = x - 6e+01;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            }
            sheet = 4;
            if substate < 7 {
                u0 = 428.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 642.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 214.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 0.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 642.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 856.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 748.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 1015.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 543.0 / sheet_h;
                u1 = 267.0 / sheet_w;
                v1 = 728.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 416.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 208.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x24 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if 0x23 < substate {
                left = x - 116.0;
                top = (y + z) - 135.0;
                right = left + 213.0;
                bottom = top + 181.0;
                u0 = 0.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 5.4e+02 / sheet_h;
            }
        }
        46 => {
            if substate < 0xb {
                left = x - 7e+01;
                top = (y + z) - 111.0;
                right = left + 177.0;
                bottom = top + 154.0;
            } else {
                left = x - 135.0;
                top = (y + z) - 1.1e+02;
                right = left + 195.0;
                bottom = top + 157.0;
            }
            sheet = 2;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 178.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 178.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 356.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 356.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 552.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 748.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 748.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 944.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 196.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 196.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 392.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 392.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 588.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 588.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 784.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 784.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 9.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        47 => {
            if substate < 0xb {
                left = x - 7e+01;
                top = (y + z) - 111.0;
                right = left + 172.0;
                bottom = top + 159.0;
            } else {
                left = x - 125.0;
                top = (y + z) - 1.2e+02;
                right = left + 1.6e+02;
                bottom = top + 166.0;
            }
            sheet = 3;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 173.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xb {
                u0 = 173.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 346.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 346.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 507.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 507.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 668.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 668.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 829.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 829.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.9e+02 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 0.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 161.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 161.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 322.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 322.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 483.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 644.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 1.2e+02;
            top = (y + z) - 1.2e+02;
            right = left + 188.0;
            bottom = top + 1.5e+02;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 189.0 / sheet_w;
            v1 = 151.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 106.0;
            top = (y + z) - 124.0;
            right = left + 178.0;
            bottom = top + 152.0;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u1 = 179.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 179.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u1 = 358.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 0.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u1 = 179.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            }
            sheet = 1;
        }
        51 => {
            left = x - 7e+01;
            top = (y + z) - 115.0;
            right = left + 184.0;
            bottom = top + 163.0;
            sheet = 2;
            cycle = substate % 0x51;
            if cycle < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x15 {
                u0 = 185.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x1f {
                u0 = 3.7e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x29 {
                u0 = 555.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x33 {
                u0 = 7.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 925.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x3d {
                u0 = 555.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x47 {
                u0 = 3.7e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x46 < cycle {
                u0 = 185.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        53 => {
            left = (x - 1e+02) - jitter_x;
            top = ((y + z) - 1.1e+02) - jitter_y;
            right = left + 147.0;
            bottom = top + 176.0;
            u0 = 359.0 / sheet_w;
            v0 = 551.0 / sheet_h;
            u1 = 507.0 / sheet_w;
            v1 = 728.0 / sheet_h;
            sheet = 1;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 82.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 1.6e+02 + top;
            u0 = 471.0 / sheet_w;
            v0 = 821.0 / sheet_h;
            u1 = 6.5e+02 / sheet_w;
            v1 = 982.0 / sheet_h;
            sheet = 3;
        }
        59 => {
            if substate < 3 {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if 2 < substate {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 0.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 207.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 1.4e+02;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 213.0 + left;
            bottom = (1.0 - z * 0.005) * 206.0 + top;
            if substate < 4 {
                u0 = 537.0 / sheet_w;
                v0 = 546.0 / sheet_h;
                u1 = 751.0 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 7 {
                u0 = 751.0 / sheet_w;
                v0 = 546.0 / sheet_h;
                u1 = 965.0 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 1.9e+02 / sheet_w;
                v0 = 753.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if substate < 0x13 {
                u0 = 404.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if 0x12 < substate {
                u0 = 618.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u1 = 832.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 1e+02;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 189.0 + left;
            bottom = (1.0 - z * 0.005) * 141.0 + top;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate == 3 {
                u0 = 0.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if 10 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 847.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 122.0) - jitter_x;
            top = ((y + z) - 106.0) - jitter_y;
            right = left + 183.0;
            bottom = top + 141.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 184.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 1;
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
        100 => {
            left = x - 1.3e+02;
            top = (y + z) - 135.0;
            right = left + 218.0;
            bottom = top + 186.0;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 219.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 219.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 438.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 657.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 657.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 876.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 0.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 219.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x17 {
                left = x - 1.6e+02;
                top = (y + z) - 125.0;
                right = left + 278.0;
                bottom = top + 166.0;
                u0 = 219.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x2b {
                pick = i32::from(rng.next_u15()) % 2;
                u0 = 438.0;
                u1 = 657.0;
                if pick == 0 {
                    u0 = 219.0;
                    u1 = 438.0;
                }
                u1 = u1 / sheet_w;
                u0 = u0 / sheet_w;
                v0 = 187.0 / sheet_h;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x48 {
                u0 = 219.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4b {
                u0 = 657.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 876.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4e {
                u0 = 0.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u1 = 219.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if substate < 0x51 {
                u0 = 219.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if 0x50 < substate {
                u0 = 438.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u1 = 657.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            }
            sheet = 5;
        }
        140 => {
            left = x - 98.0;
            top = (y + z) - 175.0;
            right = left + 205.0;
            bottom = top + 212.0;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 8 {
                u0 = 206.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 10 {
                u0 = 412.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 618.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 824.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x11 {
                left = x - 88.0;
                top = (y + z) - 195.0;
                right = left + 185.0;
                bottom = top + 232.0;
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x13 {
                left = x - 118.0;
                top = (y + z) - 155.0;
                right = left + 245.0;
                bottom = top + 192.0;
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x1f {
                edge = x - 98.0;
                pick = i32::from(rng.next_u15()) % 4;
                left = ((pick as f32) + edge) - 2.0;
                edge = (y + z) - 175.0;
                pick = i32::from(rng.next_u15()) % 4;
                top = ((pick as f32) + edge) - 2.0;
                right = left + 205.0;
                bottom = top + 212.0;
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x47 {
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4c {
                u0 = 412.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4f {
                u0 = 618.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 824.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x52 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0x55 {
                u0 = 206.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x54 < substate {
                u0 = 412.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            if substate < 0x4f {
                sheet = 5;
            } else {
                sheet = 6;
            }
        }
        160 => {
            left = x - 1.4e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u0 = 341.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 8 {
                u0 = 682.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 341.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 682.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 341.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 682.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 341.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if 0x17 < substate {
                left = (jitter_x - 5.0) * 0.5 + (x - 1.4e+02);
                top = ((y + z) - 133.0) - (jitter_y + 3.0) * 0.5;
                right = left + 3.4e+02;
                bottom = top + 212.0;
                pick = i32::from(rng.next_u15()) % 2;
                if pick == 0 {
                    u0 = 341.0 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u1 = 682.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                } else {
                    u0 = 682.0 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u1 = 1023.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                }
            }
            sheet = 10;
        }
        161 => {
            left = x - 1.4e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u0 = 341.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 682.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 341.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 682.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 341.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 0.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x26 {
                u0 = 682.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x25 < substate {
                u0 = 341.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            sheet = 10;
        }
        200 => {
            left = x - 5e+01;
            top = (y + z) - 118.0;
            right = left + 134.0;
            bottom = top + 154.0;
            u0 = 685.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 8.2e+02 / sheet_w;
            v1 = 698.0 / sheet_h;
            sheet = 4;
        }
        201 => {
            left = x - 7e+01;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 1.8e+02;
            u0 = 542.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 685.0 / sheet_w;
            v1 = 724.0 / sheet_h;
            sheet = 4;
        }
        202 => {
            left = x - 115.0;
            top = (y + z) - 165.0;
            right = left + 176.0;
            bottom = top + 1.9e+02;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 177.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 177.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 354.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 531.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if (substate < 0x3d) || (0x87 < substate) {
                u0 = 531.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x3f {
                left = x - 1.2e+02;
                top = (y + z) - 155.0;
                right = left + 181.0;
                bottom = top + 1.8e+02;
                u0 = 708.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x5b {
                u0 = 708.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x60 {
                u0 = 0.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 177.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x65 {
                u0 = 177.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6a {
                u0 = 354.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 531.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6f {
                u0 = 531.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x74 {
                u0 = 708.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x79 {
                u0 = 0.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 177.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x7e {
                u0 = 177.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x83 {
                u0 = 354.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 531.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x88 {
                u0 = 531.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            }
            sheet = 6;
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

/// Transcrit de `FUN_006a2b30` par `Tools/gen_body_sprites.py`.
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
            left = x - 73.0;
            top = (y + z) - 1.2e+02;
            right = left + 178.0;
            bottom = top + 152.0;
            cycle = substate % 0x42;
            if cycle < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 178.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 178.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 357.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x1a {
                u1 = 357.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 536.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x21 {
                u1 = 536.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 715.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 715.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 894.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x34 {
                u1 = 536.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 715.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x3b {
                u1 = 357.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 536.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if 0x3a < cycle {
                u1 = 178.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 357.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            }
            sheet = 20;
        }
        1 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 20;
        }
        2 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 20;
        }
        3 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 20;
        }
        4 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 20;
        }
        5 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 20;
        }
        6 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 20;
        }
        7 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 20;
        }
        8 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 58.0;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            u1 = 541.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 7.2e+02 / sheet_w;
            v1 = 179.0 / sheet_h;
            sheet = 21;
        }
        10 => {
            left = x - 61.0;
            top = (y + z) - 106.0;
            right = left + 183.0;
            bottom = top + 141.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 183.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            sheet = 21;
        }
        11 | 13 | 14 | 15 | 17 | 19 | 162 => {
            left = x - (1.0 - z * 0.005) * 58.0;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            if substate < 2 {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 183.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 362.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            } else if 10 < substate {
                u1 = 362.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 541.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 21;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 44.0;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 134.0 + left;
            bottom = (1.0 - z * 0.005) * 187.0 + top;
            if substate < 2 {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 9 {
                u1 = 722.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 857.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 8 < substate {
                left = x - (1.0 - z * 0.005) * 58.0;
                top = (y + z) - (1.0 - z * 0.005) * 148.0;
                right = (1.0 - z * 0.005) * 178.0 + left;
                bottom = (1.0 - z * 0.005) * 178.0 + top;
                u1 = 362.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 541.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 21;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 25.0;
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
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = -1.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 206.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        22 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 9e+01;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u1 = 655.0 / sheet_w;
                v0 = 189.0 / sheet_h;
                u0 = 896.0 / sheet_w;
                v1 = 367.0 / sheet_h;
                sheet = 21;
            }
        }
        23 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = 206.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        24 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = 413.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 622.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        25 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = -1.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u0 = 206.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 21;
            }
        }
        26 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 9e+01;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u1 = 414.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u0 = 655.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 21;
            }
        }
        27 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = 206.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 21;
            }
        }
        28 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 9e+01;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u1 = 655.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u0 = 896.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 21;
            }
        }
        30 => {
            left = (x - 58.0) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u1 = 794.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u0 = 953.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 23;
        }
        31 => {
            left = (x - 1e+02) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u0 = 795.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u1 = 954.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 23;
        }
        32 => {
            left = (x - 76.0) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 136.0;
            bottom = top + 179.0;
            u1 = 266.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 403.0 / sheet_w;
            v1 = 723.0 / sheet_h;
            sheet = 24;
        }
        33 => {
            left = (x - 71.0) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 137.0;
            bottom = top + 144.0;
            u1 = 403.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 541.0 / sheet_w;
            v1 = 688.0 / sheet_h;
            sheet = 24;
        }
        38 | 45 | 71 | 120 | 150 | 151 => {
            cycle = substate % 0x19;
            if cycle < 0xb {
                left = x - (1.0 - z * 0.005) * 101.0;
                top = (y + z) - (1.0 - z * 0.005) * 105.0;
                right = (1.0 - z * 0.005) * 177.0 + left;
                bottom = (1.0 - z * 0.005) * 165.0 + top;
            } else {
                left = x - (1.0 - z * 0.005) * 56.0;
                top = (y + z) - (1.0 - z * 0.005) * 118.0;
                right = (1.0 - z * 0.005) * 156.0 + left;
                bottom = (1.0 - z * 0.005) * 161.0 + top;
            }
            sheet = 23;
            if cycle < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 177.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xb {
                u1 = 177.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 355.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 355.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 512.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0xe {
                u1 = 512.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 669.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 669.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 826.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 826.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 983.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x15 {
                u1 = -1.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u0 = 156.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if cycle < 0x17 {
                u1 = 156.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u0 = 313.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 0x16 < cycle {
                u1 = 313.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u0 = 4.7e+02 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 123.0;
                top = (y + z) - 1.1e+02;
                right = left + 179.0;
                bottom = top + 162.0;
            } else {
                left = x - 58.0;
                top = (y + z) - 1.2e+02;
                right = left + 158.0;
                bottom = top + 156.0;
            }
            sheet = 23;
            if substate < 7 {
                u1 = 644.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u0 = 824.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 824.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u0 = 1004.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 158.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 317.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 476.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 476.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1c {
                u1 = 635.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 794.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 794.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = -1.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            } else if 0x21 < substate {
                u1 = 158.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            }
        }
        40 | 70 | 110 => {
            if substate < 0xd {
                left = x - 115.0;
                top = (y + z) - 111.0;
                right = left + 1.9e+02;
                bottom = top + 161.0;
            } else {
                left = x - 58.0;
                top = (y + z) - 1.1e+02;
                right = left + 193.0;
                bottom = top + 158.0;
            }
            sheet = 22;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 1.9e+02 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 1.9e+02 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 381.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xc {
                top = (y + z) - 127.0;
                bottom = top + 161.0;
                u1 = 381.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 572.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 572.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 766.0 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 766.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 9.6e+02 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 193.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 387.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 581.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 581.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 775.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 0x17 < substate {
                u1 = 775.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 969.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 137.0;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            } else if substate < 0x14 {
                left = x - 156.0;
                top = (y + z) - 134.0;
                right = left + 266.0;
                bottom = top + 184.0;
            } else {
                left = x - 103.0;
                top = (y + z) - 134.0;
                right = left + 213.0;
                bottom = top + 181.0;
            }
            sheet = 24;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 7 {
                u1 = 207.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 415.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 623.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 831.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 213.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 4.8e+02 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 4.8e+02 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 747.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = -1.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 213.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 427.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 641.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0x12 {
                left = x - 103.0;
                top = (y + z) - 125.0;
                right = left + 213.0;
                bottom = top + 181.0;
            } else if substate < 0x16 {
                left = x - 143.0;
                top = (y + z) - 126.0;
                right = left + 265.0;
                bottom = top + 184.0;
            } else {
                left = x - 147.0;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            }
            sheet = 24;
            if substate < 7 {
                u1 = 427.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 641.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 213.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xf {
                u1 = -1.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 641.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 855.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 747.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 1014.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 543.0 / sheet_h;
                u0 = 266.0 / sheet_w;
                v1 = 728.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 415.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = 207.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x24 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if 0x23 < substate {
                left = x - 116.0;
                top = (y + z) - 135.0;
                right = left + 213.0;
                bottom = top + 181.0;
                u1 = -1.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 5.4e+02 / sheet_h;
            }
        }
        46 => {
            if substate < 0xb {
                left = x - 107.0;
                top = (y + z) - 111.0;
                right = left + 177.0;
                bottom = top + 154.0;
            } else {
                left = x - 6e+01;
                top = (y + z) - 1.1e+02;
                right = left + 195.0;
                bottom = top + 157.0;
            }
            sheet = 22;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 177.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 177.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 355.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 355.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 551.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 747.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 747.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 943.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 195.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 195.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 391.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 391.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 587.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 587.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 783.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 783.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 979.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        47 => {
            if substate < 0xb {
                left = x - 102.0;
                top = (y + z) - 111.0;
                right = left + 172.0;
                bottom = top + 159.0;
            } else {
                left = x - 35.0;
                top = (y + z) - 1.2e+02;
                right = left + 1.6e+02;
                bottom = top + 166.0;
            }
            sheet = 23;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 172.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xb {
                u1 = 172.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 345.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 345.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 506.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 506.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 667.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 667.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 828.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 828.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 989.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = -1.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 1.6e+02 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 1.6e+02 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 321.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 321.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 482.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 643.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 68.0;
            top = (y + z) - 1.2e+02;
            right = left + 188.0;
            bottom = top + 1.5e+02;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 188.0 / sheet_w;
            v1 = 151.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 72.0;
            top = (y + z) - 124.0;
            right = left + 178.0;
            bottom = top + 152.0;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u0 = 178.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 178.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u0 = 357.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if 0xc < substate {
                u1 = -1.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u0 = 178.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            }
            sheet = 21;
        }
        51 => {
            left = x - 114.0;
            top = (y + z) - 115.0;
            right = left + 184.0;
            bottom = top + 163.0;
            sheet = 22;
            cycle = substate % 0x51;
            if cycle < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x15 {
                u1 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 369.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x1f {
                u1 = 369.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x29 {
                u1 = 554.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x33 {
                u1 = 739.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 924.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x3d {
                u1 = 554.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x47 {
                u1 = 369.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x46 < cycle {
                u1 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 369.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        53 => {
            left = (x - 47.0) - jitter_x;
            top = ((y + z) - 1.1e+02) - jitter_y;
            right = left + 147.0;
            bottom = top + 176.0;
            u1 = 357.0 / sheet_w;
            v0 = 551.0 / sheet_h;
            u0 = 505.0 / sheet_w;
            v1 = 728.0 / sheet_h;
            sheet = 21;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 96.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 1.6e+02 + top;
            u1 = 4.7e+02 / sheet_w;
            v0 = 821.0 / sheet_h;
            u0 = 649.0 / sheet_w;
            v1 = 982.0 / sheet_h;
            sheet = 23;
        }
        59 => {
            if substate < 3 {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if 2 < substate {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = -1.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 206.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 73.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 213.0 + left;
            bottom = (1.0 - z * 0.005) * 206.0 + top;
            if substate < 4 {
                u1 = 536.0 / sheet_w;
                v0 = 546.0 / sheet_h;
                u0 = 7.5e+02 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 7 {
                u1 = 7.5e+02 / sheet_w;
                v0 = 546.0 / sheet_h;
                u0 = 964.0 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 189.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u0 = 403.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if substate < 0x13 {
                u1 = 403.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if 0x12 < substate {
                u1 = 617.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u0 = 831.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 89.0;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 189.0 + left;
            bottom = (1.0 - z * 0.005) * 141.0 + top;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate == 3 {
                u1 = -1.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if 10 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 847.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 61.0) - jitter_x;
            top = ((y + z) - 106.0) - jitter_y;
            right = left + 183.0;
            bottom = top + 141.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 183.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            fade = ((10 - substate) as f64 * 0.1) as f32;
            sheet = 21;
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
        100 => {
            left = x - 88.0;
            top = (y + z) - 135.0;
            right = left + 218.0;
            bottom = top + 186.0;
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 218.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 218.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 437.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 656.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 656.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 875.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = -1.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 218.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x17 {
                left = x - 1.6e+02;
                top = (y + z) - 125.0;
                right = left + 278.0;
                bottom = top + 166.0;
                u1 = 218.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x2b {
                pick = i32::from(rng.next_u15()) % 2;
                u1 = 437.0;
                u0 = 656.0;
                if pick == 0 {
                    u1 = 218.0;
                    u0 = 437.0;
                }
                u0 = u0 / sheet_w;
                u1 = u1 / sheet_w;
                v0 = 187.0 / sheet_h;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x48 {
                u1 = 218.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4b {
                u1 = 656.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 875.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4e {
                u1 = -1.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u0 = 218.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if substate < 0x51 {
                u1 = 218.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if 0x50 < substate {
                u1 = 437.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u0 = 656.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            }
            sheet = 25;
        }
        140 => {
            left = x - 107.0;
            top = (y + z) - 175.0;
            right = left + 205.0;
            bottom = top + 212.0;
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 8 {
                u1 = 205.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 10 {
                u1 = 411.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 617.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 823.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x11 {
                left = x - 88.0;
                top = (y + z) - 195.0;
                right = left + 185.0;
                bottom = top + 232.0;
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x13 {
                left = x - 118.0;
                top = (y + z) - 155.0;
                right = left + 245.0;
                bottom = top + 192.0;
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x1f {
                edge = x - 98.0;
                pick = i32::from(rng.next_u15()) % 4;
                left = ((pick as f32) + edge) - 2.0;
                edge = (y + z) - 175.0;
                pick = i32::from(rng.next_u15()) % 4;
                top = ((pick as f32) + edge) - 2.0;
                right = left + 205.0;
                bottom = top + 212.0;
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x47 {
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4c {
                u1 = 411.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4f {
                u1 = 617.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 823.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x52 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0x55 {
                u1 = 205.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x54 < substate {
                u1 = 411.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            if substate < 0x4f {
                sheet = 25;
            } else {
                sheet = 26;
            }
        }
        160 => {
            left = x - 2e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 8 {
                u1 = 681.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 3.4e+02 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 681.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 681.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if 0x17 < substate {
                left = (jitter_x - 5.0) * 0.5 + (x - 2e+02);
                top = ((y + z) - 133.0) - (jitter_y + 3.0) * 0.5;
                right = left + 3.4e+02;
                bottom = top + 212.0;
                pick = i32::from(rng.next_u15()) % 2;
                if pick == 0 {
                    u1 = 3.4e+02 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u0 = 681.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                } else {
                    u1 = 681.0 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u0 = 1022.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                }
            }
            sheet = 30;
        }
        161 => {
            left = x - 2e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 681.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 681.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 3.4e+02 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = -1.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x26 {
                u1 = 681.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x25 < substate {
                u1 = 3.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            sheet = 30;
        }
        200 => {
            left = x - 84.0;
            top = (y + z) - 118.0;
            right = left + 134.0;
            bottom = top + 154.0;
            u1 = 684.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 819.0 / sheet_w;
            v1 = 698.0 / sheet_h;
            sheet = 24;
        }
        201 => {
            left = x - 72.0;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 1.8e+02;
            u1 = 541.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 684.0 / sheet_w;
            v1 = 724.0 / sheet_h;
            sheet = 24;
        }
        202 => {
            left = x - 61.0;
            top = (y + z) - 165.0;
            right = left + 176.0;
            bottom = top + 1.9e+02;
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 176.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 176.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 353.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 5.3e+02 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if (substate < 0x3d) || (0x87 < substate) {
                u1 = 5.3e+02 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x3f {
                left = x - 1.2e+02;
                top = (y + z) - 155.0;
                right = left + 181.0;
                bottom = top + 1.8e+02;
                u1 = 707.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x5b {
                u1 = 707.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x60 {
                u1 = -1.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 176.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x65 {
                u1 = 176.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6a {
                u1 = 353.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 5.3e+02 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6f {
                u1 = 5.3e+02 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x74 {
                u1 = 707.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x79 {
                u1 = -1.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 176.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x7e {
                u1 = 176.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x83 {
                u1 = 353.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 5.3e+02 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x88 {
                u1 = 5.3e+02 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            }
            sheet = 26;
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

/// Transcrit de `FUN_0069dee0` par `Tools/gen_body_sprites.py`.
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
    fade: f32,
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
            left = x - 105.0;
            top = (y + z) - 1.2e+02;
            right = left + 178.0;
            bottom = top + 152.0;
            cycle = substate % 0x42;
            if cycle < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 179.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 179.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 358.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x1a {
                u0 = 358.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 537.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x21 {
                u0 = 537.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 716.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x2d {
                u0 = 716.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 895.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x34 {
                u0 = 537.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 716.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x3b {
                u0 = 358.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 537.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if 0x3a < cycle {
                u0 = 179.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 358.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            }
            sheet = 0;
        }
        1 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 0;
        }
        2 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 0;
        }
        3 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 0;
        }
        4 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 0;
        }
        5 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 225.0;
            u1 = 4.5e+02;
            if pick == 0 {
                u0 = 0.0;
                u1 = 225.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 0;
        }
        6 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 0;
        }
        7 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 0;
        }
        8 => {
            left = x - 1.3e+02;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u0 = 675.0;
            u1 = 9e+02;
            if pick == 0 {
                u0 = 4.5e+02;
                u1 = 675.0;
            }
            u1 = u1 / sheet_w;
            u0 = u0 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 0;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 1.2e+02;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            u0 = 542.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 721.0 / sheet_w;
            v1 = 179.0 / sheet_h;
            sheet = 1;
        }
        10 => {
            left = x - 122.0;
            top = (y + z) - 106.0;
            right = left + 183.0;
            bottom = top + 141.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 184.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            sheet = 1;
        }
        11 | 13 | 14 | 15 | 17 | 19 | 162 => {
            left = x - (1.0 - z * 0.005) * 1.2e+02;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            if substate < 2 {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 363.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            } else if 10 < substate {
                u0 = 363.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 542.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 1;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 9e+01;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 134.0 + left;
            bottom = (1.0 - z * 0.005) * 187.0 + top;
            if substate < 2 {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 9 {
                u0 = 723.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 858.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 8 < substate {
                left = x - (1.0 - z * 0.005) * 1.2e+02;
                top = (y + z) - (1.0 - z * 0.005) * 148.0;
                right = (1.0 - z * 0.005) * 178.0 + left;
                bottom = (1.0 - z * 0.005) * 178.0 + top;
                u0 = 363.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 542.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 1;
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
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 1.5e+02;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u0 = 656.0 / sheet_w;
                v0 = 189.0 / sheet_h;
                u1 = 897.0 / sheet_w;
                v1 = 367.0 / sheet_h;
                sheet = 1;
            }
        }
        22 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 0.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 207.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        23 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 207.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        24 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 414.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 621.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        25 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 1.5e+02;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u0 = 415.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u1 = 656.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 1;
            }
        }
        26 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 0.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u1 = 207.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 1;
            }
        }
        27 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 1.5e+02;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u0 = 656.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u1 = 897.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 1;
            }
        }
        28 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if substate < 0xf {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 207.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u1 = 414.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 1;
            }
        }
        30 => {
            left = (x - 58.0) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u1 = 794.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u0 = 953.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 3;
        }
        31 => {
            left = (x - 1e+02) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u0 = 795.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u1 = 954.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 3;
        }
        32 => {
            left = (x - 6e+01) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 136.0;
            bottom = top + 179.0;
            u0 = 267.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 404.0 / sheet_w;
            v1 = 723.0 / sheet_h;
            sheet = 4;
        }
        33 => {
            left = (x - 66.0) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 137.0;
            bottom = top + 144.0;
            u0 = 404.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 542.0 / sheet_w;
            v1 = 688.0 / sheet_h;
            sheet = 4;
        }
        38 | 45 | 71 | 120 | 150 | 151 => {
            cycle = substate % 0x19;
            if cycle < 0xb {
                left = x - (1.0 - z * 0.005) * 76.0;
                top = (y + z) - (1.0 - z * 0.005) * 105.0;
                right = (1.0 - z * 0.005) * 177.0 + left;
                bottom = (1.0 - z * 0.005) * 165.0 + top;
            } else {
                left = x - (1.0 - z * 0.005) * 1e+02;
                top = (y + z) - (1.0 - z * 0.005) * 118.0;
                right = (1.0 - z * 0.005) * 156.0 + left;
                bottom = (1.0 - z * 0.005) * 161.0 + top;
            }
            sheet = 3;
            if cycle < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 178.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xb {
                u0 = 178.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 356.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xc {
                u0 = 356.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 513.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0xe {
                u0 = 513.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 6.7e+02 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x10 {
                u0 = 6.7e+02 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 827.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x13 {
                u0 = 827.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u1 = 984.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x15 {
                u0 = 0.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u1 = 157.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if cycle < 0x17 {
                u0 = 157.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u1 = 314.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 0x16 < cycle {
                u0 = 314.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u1 = 471.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 56.0;
                top = (y + z) - 1.1e+02;
                right = left + 179.0;
                bottom = top + 162.0;
            } else {
                left = x - 1e+02;
                top = (y + z) - 1.2e+02;
                right = left + 158.0;
                bottom = top + 156.0;
            }
            sheet = 3;
            if substate < 7 {
                u0 = 645.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u1 = 825.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 825.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u1 = 1005.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 159.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 318.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 477.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x19 {
                u0 = 477.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 636.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1c {
                u0 = 636.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 795.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 795.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u1 = 954.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 0.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u1 = 159.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            } else if 0x21 < substate {
                u0 = 159.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u1 = 318.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            }
        }
        40 | 70 | 110 => {
            if substate < 0xd {
                left = x - 75.0;
                top = (y + z) - 111.0;
                right = left + 1.9e+02;
                bottom = top + 161.0;
            } else {
                left = x - 135.0;
                top = (y + z) - 1.1e+02;
                right = left + 193.0;
                bottom = top + 158.0;
            }
            sheet = 2;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 191.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 191.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 382.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xc {
                top = (y + z) - 127.0;
                bottom = top + 161.0;
                u0 = 382.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 573.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 573.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 767.0 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 767.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u1 = 961.0 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 0.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 194.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 194.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 388.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 388.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 582.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 582.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 776.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 0x17 < substate {
                u0 = 776.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u1 = 9.7e+02 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 7e+01;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            } else if substate < 0x14 {
                left = x - 1.1e+02;
                top = (y + z) - 134.0;
                right = left + 266.0;
                bottom = top + 184.0;
            } else {
                left = x - 1.1e+02;
                top = (y + z) - 134.0;
                right = left + 213.0;
                bottom = top + 181.0;
            }
            sheet = 4;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 7 {
                u0 = 208.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 416.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 624.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 832.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 214.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 481.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 481.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 748.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 0.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x23 {
                u0 = 214.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if 0x22 < substate {
                u0 = 428.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 642.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0x12 {
                left = x - 1.1e+02;
                top = (y + z) - 125.0;
                right = left + 213.0;
                bottom = top + 181.0;
            } else if substate < 0x16 {
                left = x - 122.0;
                top = (y + z) - 126.0;
                right = left + 266.0;
                bottom = top + 184.0;
            } else {
                left = x - 6e+01;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            }
            sheet = 4;
            if substate < 7 {
                u0 = 428.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 642.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 214.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 428.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 0.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 642.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u1 = 856.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 748.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 1015.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 543.0 / sheet_h;
                u1 = 267.0 / sheet_w;
                v1 = 728.0 / sheet_h;
            } else if substate < 0x1f {
                u0 = 416.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 624.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 208.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 416.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x24 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 208.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if 0x23 < substate {
                left = x - 116.0;
                top = (y + z) - 135.0;
                right = left + 213.0;
                bottom = top + 181.0;
                u0 = 0.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u1 = 214.0 / sheet_w;
                v1 = 5.4e+02 / sheet_h;
            }
        }
        46 => {
            if substate < 0xb {
                left = x - 7e+01;
                top = (y + z) - 111.0;
                right = left + 177.0;
                bottom = top + 154.0;
            } else {
                left = x - 135.0;
                top = (y + z) - 1.1e+02;
                right = left + 195.0;
                bottom = top + 157.0;
            }
            sheet = 2;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 178.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 178.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 356.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 356.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 552.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 552.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 748.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 748.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u1 = 944.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 0.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 196.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 196.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 392.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 392.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 588.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 588.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 784.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 784.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u1 = 9.8e+02 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        47 => {
            if substate < 0xb {
                left = x - 7e+01;
                top = (y + z) - 111.0;
                right = left + 172.0;
                bottom = top + 159.0;
            } else {
                left = x - 125.0;
                top = (y + z) - 1.2e+02;
                right = left + 1.6e+02;
                bottom = top + 166.0;
            }
            sheet = 3;
            if substate < 5 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 173.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xb {
                u0 = 173.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 346.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xc {
                u0 = 346.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 507.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 507.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 668.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xf {
                u0 = 668.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 829.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x11 {
                u0 = 829.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 9.9e+02 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 0.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 161.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 161.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 322.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x17 {
                u0 = 322.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 483.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if 0x16 < substate {
                u0 = 483.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u1 = 644.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 1.2e+02;
            top = (y + z) - 1.2e+02;
            right = left + 188.0;
            bottom = top + 1.5e+02;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 189.0 / sheet_w;
            v1 = 151.0 / sheet_h;
            sheet = 10;
        }
        50 => {
            left = x - 106.0;
            top = (y + z) - 124.0;
            right = left + 178.0;
            bottom = top + 152.0;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u1 = 179.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 179.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u1 = 358.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if 0xc < substate {
                u0 = 0.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u1 = 179.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            }
            sheet = 1;
        }
        51 => {
            left = x - 7e+01;
            top = (y + z) - 115.0;
            right = left + 184.0;
            bottom = top + 163.0;
            sheet = 2;
            cycle = substate % 0x51;
            if cycle < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 185.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x15 {
                u0 = 185.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x1f {
                u0 = 3.7e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x29 {
                u0 = 555.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x33 {
                u0 = 7.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 925.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x3d {
                u0 = 555.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 7.4e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x47 {
                u0 = 3.7e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 555.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x46 < cycle {
                u0 = 185.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 3.7e+02 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        53 => {
            left = (x - 1e+02) - jitter_x;
            top = ((y + z) - 1.1e+02) - jitter_y;
            right = left + 147.0;
            bottom = top + 176.0;
            u0 = 359.0 / sheet_w;
            v0 = 551.0 / sheet_h;
            u1 = 507.0 / sheet_w;
            v1 = 728.0 / sheet_h;
            sheet = 1;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 82.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 1.6e+02 + top;
            u0 = 471.0 / sheet_w;
            v0 = 821.0 / sheet_h;
            u1 = 6.5e+02 / sheet_w;
            v1 = 982.0 / sheet_h;
            sheet = 3;
        }
        59 => {
            if substate < 3 {
                left = x - 122.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 184.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 1;
            } else if 2 < substate {
                left = x - 105.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u0 = 0.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u1 = 207.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 1;
            }
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 1.4e+02;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 213.0 + left;
            bottom = (1.0 - z * 0.005) * 206.0 + top;
            if substate < 4 {
                u0 = 537.0 / sheet_w;
                v0 = 546.0 / sheet_h;
                u1 = 751.0 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 7 {
                u0 = 751.0 / sheet_w;
                v0 = 546.0 / sheet_h;
                u1 = 965.0 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 0xd {
                u0 = 1.9e+02 / sheet_w;
                v0 = 753.0 / sheet_h;
                u1 = 404.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if substate < 0x13 {
                u0 = 404.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if 0x12 < substate {
                u0 = 618.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u1 = 832.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            }
            sheet = 1;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 1e+02;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 189.0 + left;
            bottom = (1.0 - z * 0.005) * 141.0 + top;
            if substate < 3 {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate == 3 {
                u0 = 0.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if substate < 7 {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 0.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if 10 < substate {
                u0 = 0.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u1 = 1.9e+02 / sheet_w;
                v1 = 847.0 / sheet_h;
            }
            sheet = 1;
        }
        98 => {
            left = (x - 122.0) - jitter_x;
            top = ((y + z) - 106.0) - jitter_y;
            right = left + 183.0;
            bottom = top + 141.0;
            u0 = 0.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u1 = 184.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            sheet = 1;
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
        100 => {
            left = x - 1.3e+02;
            top = (y + z) - 135.0;
            right = left + 218.0;
            bottom = top + 186.0;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 219.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 219.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 438.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 657.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x13 {
                u0 = 657.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 876.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x15 {
                u0 = 0.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 219.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x17 {
                left = x - 1.6e+02;
                top = (y + z) - 125.0;
                right = left + 278.0;
                bottom = top + 166.0;
                u0 = 219.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x2b {
                pick = i32::from(rng.next_u15()) % 2;
                u0 = 438.0;
                u1 = 657.0;
                if pick == 0 {
                    u0 = 219.0;
                    u1 = 438.0;
                }
                u1 = u1 / sheet_w;
                u0 = u0 / sheet_w;
                v0 = 187.0 / sheet_h;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x48 {
                u0 = 219.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4b {
                u0 = 657.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u1 = 876.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4e {
                u0 = 0.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u1 = 219.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if substate < 0x51 {
                u0 = 219.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u1 = 438.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if 0x50 < substate {
                u0 = 438.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u1 = 657.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            }
            sheet = 5;
        }
        140 => {
            left = x - 98.0;
            top = (y + z) - 175.0;
            right = left + 205.0;
            bottom = top + 212.0;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 8 {
                u0 = 206.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 10 {
                u0 = 412.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 618.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u1 = 824.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 0.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x11 {
                left = x - 88.0;
                top = (y + z) - 195.0;
                right = left + 185.0;
                bottom = top + 232.0;
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x13 {
                left = x - 118.0;
                top = (y + z) - 155.0;
                right = left + 245.0;
                bottom = top + 192.0;
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x1f {
                edge = x - 98.0;
                pick = i32::from(rng.next_u15()) % 4;
                left = ((pick as f32) + edge) - 2.0;
                edge = (y + z) - 175.0;
                pick = i32::from(rng.next_u15()) % 4;
                top = ((pick as f32) + edge) - 2.0;
                right = left + 205.0;
                bottom = top + 212.0;
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x47 {
                u0 = 206.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4c {
                u0 = 412.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4f {
                u0 = 618.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u1 = 824.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x52 {
                u0 = 0.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 206.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0x55 {
                u0 = 206.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 412.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x54 < substate {
                u0 = 412.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 618.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            if substate < 0x4f {
                sheet = 5;
            } else {
                sheet = 6;
            }
        }
        160 => {
            left = x - 1.4e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u0 = 341.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 8 {
                u0 = 682.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xc {
                u0 = 341.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 682.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 0.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 341.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x14 {
                u0 = 682.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0x18 {
                u0 = 341.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if 0x17 < substate {
                left = (jitter_x - 5.0) * 0.5 + (x - 1.4e+02);
                top = ((y + z) - 133.0) - (jitter_y + 3.0) * 0.5;
                right = left + 3.4e+02;
                bottom = top + 212.0;
                pick = i32::from(rng.next_u15()) % 2;
                if pick == 0 {
                    u0 = 341.0 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u1 = 682.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                } else {
                    u0 = 682.0 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u1 = 1023.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                }
            }
            sheet = 10;
        }
        161 => {
            left = x - 1.4e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u0 = 341.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 10 {
                u0 = 0.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0xe {
                u0 = 682.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u0 = 341.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u0 = 0.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x1a {
                u0 = 682.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x1e {
                u0 = 341.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x22 {
                u0 = 0.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 341.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x26 {
                u0 = 682.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 1023.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x25 < substate {
                u0 = 341.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u1 = 682.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            sheet = 10;
        }
        200 => {
            left = x - 5e+01;
            top = (y + z) - 118.0;
            right = left + 134.0;
            bottom = top + 154.0;
            u0 = 685.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 8.2e+02 / sheet_w;
            v1 = 698.0 / sheet_h;
            sheet = 4;
        }
        201 => {
            left = x - 7e+01;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 1.8e+02;
            u0 = 542.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u1 = 685.0 / sheet_w;
            v1 = 724.0 / sheet_h;
            sheet = 4;
        }
        202 => {
            left = x - 115.0;
            top = (y + z) - 165.0;
            right = left + 176.0;
            bottom = top + 1.9e+02;
            if substate < 6 {
                u0 = 0.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 177.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0xb {
                u0 = 177.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x10 {
                u0 = 354.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 531.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if (substate < 0x3d) || (0x87 < substate) {
                u0 = 531.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x3f {
                left = x - 1.2e+02;
                top = (y + z) - 155.0;
                right = left + 181.0;
                bottom = top + 1.8e+02;
                u0 = 708.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x5b {
                u0 = 708.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x60 {
                u0 = 0.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 177.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x65 {
                u0 = 177.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6a {
                u0 = 354.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 531.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6f {
                u0 = 531.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x74 {
                u0 = 708.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u1 = 885.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x79 {
                u0 = 0.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 177.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x7e {
                u0 = 177.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 354.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x83 {
                u0 = 354.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 531.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x88 {
                u0 = 531.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u1 = 708.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            }
            sheet = 6;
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

/// Transcrit de `FUN_006a7d10` par `Tools/gen_body_sprites.py`.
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
    fade: f32,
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
            left = x - 73.0;
            top = (y + z) - 1.2e+02;
            right = left + 178.0;
            bottom = top + 152.0;
            cycle = substate % 0x42;
            if cycle < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 178.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 178.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 357.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x1a {
                u1 = 357.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 536.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x21 {
                u1 = 536.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 715.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x2d {
                u1 = 715.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 894.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x34 {
                u1 = 536.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 715.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if cycle < 0x3b {
                u1 = 357.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 536.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            } else if 0x3a < cycle {
                u1 = 178.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 357.0 / sheet_w;
                v1 = 153.0 / sheet_h;
            }
            sheet = 20;
        }
        1 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 20;
        }
        2 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 20;
        }
        3 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 552.0 / sheet_h;
            v1 = 748.0 / sheet_h;
            sheet = 20;
        }
        4 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 20;
        }
        5 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 356.0 / sheet_h;
            v1 = 552.0 / sheet_h;
            sheet = 20;
        }
        6 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 224.0;
            u0 = 449.0;
            if pick == 0 {
                u1 = -1.0;
                u0 = 224.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 20;
        }
        7 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 1.6e+02 / sheet_h;
            v1 = 356.0 / sheet_h;
            sheet = 20;
        }
        8 => {
            left = x - 94.0;
            top = (y + z) - 143.0;
            right = left + 224.0;
            bottom = top + 195.0;
            pick = i32::from(rng.next_u15()) % 2;
            u1 = 674.0;
            u0 = 899.0;
            if pick == 0 {
                u1 = 449.0;
                u0 = 674.0;
            }
            u0 = u0 / sheet_w;
            u1 = u1 / sheet_w;
            v0 = 748.0 / sheet_h;
            v1 = 944.0 / sheet_h;
            sheet = 20;
        }
        9 => {
            left = x - (1.0 - z * 0.005) * 58.0;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            u1 = 541.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 7.2e+02 / sheet_w;
            v1 = 179.0 / sheet_h;
            sheet = 21;
        }
        10 => {
            left = x - 61.0;
            top = (y + z) - 106.0;
            right = left + 183.0;
            bottom = top + 141.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 183.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            sheet = 21;
        }
        11 | 13 | 14 | 15 | 17 | 19 | 162 => {
            left = x - (1.0 - z * 0.005) * 58.0;
            top = (y + z) - (1.0 - z * 0.005) * 148.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 178.0 + top;
            if substate < 2 {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 183.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 362.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            } else if 10 < substate {
                u1 = 362.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 541.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 21;
        }
        12 | 16 | 18 => {
            left = x - (1.0 - z * 0.005) * 44.0;
            top = (y + z) - (1.0 - z * 0.005) * 155.0;
            right = (1.0 - z * 0.005) * 134.0 + left;
            bottom = (1.0 - z * 0.005) * 187.0 + top;
            if substate < 2 {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
            } else if substate < 9 {
                u1 = 722.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 857.0 / sheet_w;
                v1 = 188.0 / sheet_h;
            } else if 8 < substate {
                left = x - (1.0 - z * 0.005) * 58.0;
                top = (y + z) - (1.0 - z * 0.005) * 148.0;
                right = (1.0 - z * 0.005) * 178.0 + left;
                bottom = (1.0 - z * 0.005) * 178.0 + top;
                u1 = 362.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 541.0 / sheet_w;
                v1 = 179.0 / sheet_h;
            }
            sheet = 21;
        }
        20 => {
            left = x - (1.0 - z * 0.005) * 25.0;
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
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = -1.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 206.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        22 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 9e+01;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u1 = 655.0 / sheet_w;
                v0 = 189.0 / sheet_h;
                u0 = 896.0 / sheet_w;
                v1 = 367.0 / sheet_h;
                sheet = 21;
            }
        }
        23 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = 206.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        24 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = 413.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 622.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        25 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = -1.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u0 = 206.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 21;
            }
        }
        26 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 9e+01;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u1 = 414.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u0 = 655.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 21;
            }
        }
        27 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = 206.0 / sheet_w;
                v0 = 365.0 / sheet_h;
                u0 = 413.0 / sheet_w;
                v1 = 5.5e+02 / sheet_h;
                sheet = 21;
            }
        }
        28 => {
            if (substate < 2) || (0xe < substate) {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if substate < 0xf {
                left = x - 9e+01;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 2.4e+02;
                bottom = top + 177.0;
                u1 = 655.0 / sheet_w;
                v0 = 367.0 / sheet_h;
                u0 = 896.0 / sheet_w;
                v1 = 545.0 / sheet_h;
                sheet = 21;
            }
        }
        30 => {
            left = (x - 58.0) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u1 = 794.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u0 = 953.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 23;
        }
        31 => {
            left = (x - 1e+02) - jitter_x;
            top = ((y + z) - 1.2e+02) - jitter_y;
            right = left + 158.0;
            bottom = top + 156.0;
            u0 = 795.0 / sheet_w;
            v0 = 335.0 / sheet_h;
            u1 = 954.0 / sheet_w;
            v1 = 492.0 / sheet_h;
            sheet = 23;
        }
        32 => {
            left = (x - 76.0) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 136.0;
            bottom = top + 179.0;
            u1 = 266.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 403.0 / sheet_w;
            v1 = 723.0 / sheet_h;
            sheet = 24;
        }
        33 => {
            left = (x - 71.0) - jitter_x;
            top = ((y + z) - 9e+01) - jitter_y;
            right = left + 137.0;
            bottom = top + 144.0;
            u1 = 403.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 541.0 / sheet_w;
            v1 = 688.0 / sheet_h;
            sheet = 24;
        }
        38 | 45 | 71 | 120 | 150 | 151 => {
            cycle = substate % 0x19;
            if cycle < 0xb {
                left = x - (1.0 - z * 0.005) * 101.0;
                top = (y + z) - (1.0 - z * 0.005) * 105.0;
                right = (1.0 - z * 0.005) * 177.0 + left;
                bottom = (1.0 - z * 0.005) * 165.0 + top;
            } else {
                left = x - (1.0 - z * 0.005) * 56.0;
                top = (y + z) - (1.0 - z * 0.005) * 118.0;
                right = (1.0 - z * 0.005) * 156.0 + left;
                bottom = (1.0 - z * 0.005) * 161.0 + top;
            }
            sheet = 23;
            if cycle < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 177.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xb {
                u1 = 177.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 355.0 / sheet_w;
                v1 = 821.0 / sheet_h;
            } else if cycle < 0xc {
                u1 = 355.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 512.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0xe {
                u1 = 512.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 669.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x10 {
                u1 = 669.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 826.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x13 {
                u1 = 826.0 / sheet_w;
                v0 = 655.0 / sheet_h;
                u0 = 983.0 / sheet_w;
                v1 = 817.0 / sheet_h;
            } else if cycle < 0x15 {
                u1 = -1.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u0 = 156.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if cycle < 0x17 {
                u1 = 156.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u0 = 313.0 / sheet_w;
                v1 = 983.0 / sheet_h;
            } else if 0x16 < cycle {
                u1 = 313.0 / sheet_w;
                v0 = 821.0 / sheet_h;
                u0 = 4.7e+02 / sheet_w;
                v1 = 983.0 / sheet_h;
            }
        }
        39 | 41 => {
            if substate < 0x10 {
                left = x - 123.0;
                top = (y + z) - 1.1e+02;
                right = left + 179.0;
                bottom = top + 162.0;
            } else {
                left = x - 58.0;
                top = (y + z) - 1.2e+02;
                right = left + 158.0;
                bottom = top + 156.0;
            }
            sheet = 23;
            if substate < 7 {
                u1 = 644.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u0 = 824.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 824.0 / sheet_w;
                v0 = 168.0 / sheet_h;
                u0 = 1004.0 / sheet_w;
                v1 = 331.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 158.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 317.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 476.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x19 {
                u1 = 476.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 635.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1c {
                u1 = 635.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 794.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 794.0 / sheet_w;
                v0 = 335.0 / sheet_h;
                u0 = 953.0 / sheet_w;
                v1 = 492.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = -1.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u0 = 158.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            } else if 0x21 < substate {
                u1 = 158.0 / sheet_w;
                v0 = 492.0 / sheet_h;
                u0 = 317.0 / sheet_w;
                v1 = 649.0 / sheet_h;
            }
        }
        40 | 70 | 110 => {
            if substate < 0xd {
                left = x - 115.0;
                top = (y + z) - 111.0;
                right = left + 1.9e+02;
                bottom = top + 161.0;
            } else {
                left = x - 58.0;
                top = (y + z) - 1.1e+02;
                right = left + 193.0;
                bottom = top + 158.0;
            }
            sheet = 22;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 1.9e+02 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 1.9e+02 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 381.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xc {
                top = (y + z) - 127.0;
                bottom = top + 161.0;
                u1 = 381.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 572.0 / sheet_w;
                v1 = 327.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 572.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 766.0 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 766.0 / sheet_w;
                v0 = 165.0 / sheet_h;
                u0 = 9.6e+02 / sheet_w;
                v1 = 324.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = -1.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 193.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 193.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 387.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = 387.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 581.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 581.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 775.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            } else if 0x17 < substate {
                u1 = 775.0 / sheet_w;
                v0 = 327.0 / sheet_h;
                u0 = 969.0 / sheet_w;
                v1 = 486.0 / sheet_h;
            }
        }
        42 => {
            if substate < 0x10 {
                left = x - 137.0;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            } else if substate < 0x14 {
                left = x - 156.0;
                top = (y + z) - 134.0;
                right = left + 266.0;
                bottom = top + 184.0;
            } else {
                left = x - 103.0;
                top = (y + z) - 134.0;
                right = left + 213.0;
                bottom = top + 181.0;
            }
            sheet = 24;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 7 {
                u1 = 207.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 415.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 623.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 831.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 213.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 4.8e+02 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 4.8e+02 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 747.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = -1.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x23 {
                u1 = 213.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if 0x22 < substate {
                u1 = 427.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 641.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            }
        }
        43 => {
            if substate < 0x12 {
                left = x - 103.0;
                top = (y + z) - 125.0;
                right = left + 213.0;
                bottom = top + 181.0;
            } else if substate < 0x16 {
                left = x - 143.0;
                top = (y + z) - 126.0;
                right = left + 265.0;
                bottom = top + 184.0;
            } else {
                left = x - 147.0;
                top = (y + z) - 126.0;
                right = left + 207.0;
                bottom = top + 175.0;
            }
            sheet = 24;
            if substate < 7 {
                u1 = 427.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 641.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 213.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 427.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0xf {
                u1 = -1.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 641.0 / sheet_w;
                v0 = 176.0 / sheet_h;
                u0 = 855.0 / sheet_w;
                v1 = 358.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 747.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 1014.0 / sheet_w;
                v1 = 543.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 543.0 / sheet_h;
                u0 = 266.0 / sheet_w;
                v1 = 728.0 / sheet_h;
            } else if substate < 0x1f {
                u1 = 415.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 623.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = 207.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 415.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if substate < 0x24 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 207.0 / sheet_w;
                v1 = 176.0 / sheet_h;
            } else if 0x23 < substate {
                left = x - 116.0;
                top = (y + z) - 135.0;
                right = left + 213.0;
                bottom = top + 181.0;
                u1 = -1.0 / sheet_w;
                v0 = 358.0 / sheet_h;
                u0 = 213.0 / sheet_w;
                v1 = 5.4e+02 / sheet_h;
            }
        }
        46 => {
            if substate < 0xb {
                left = x - 107.0;
                top = (y + z) - 111.0;
                right = left + 177.0;
                bottom = top + 154.0;
            } else {
                left = x - 6e+01;
                top = (y + z) - 1.1e+02;
                right = left + 195.0;
                bottom = top + 157.0;
            }
            sheet = 22;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 177.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 177.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 355.0 / sheet_w;
                v1 = 642.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 355.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 551.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 551.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 747.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 747.0 / sheet_w;
                v0 = 487.0 / sheet_h;
                u0 = 943.0 / sheet_w;
                v1 = 645.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = -1.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 195.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 195.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 391.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 391.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 587.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 587.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 783.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 783.0 / sheet_w;
                v0 = 645.0 / sheet_h;
                u0 = 979.0 / sheet_w;
                v1 = 803.0 / sheet_h;
            }
        }
        47 => {
            if substate < 0xb {
                left = x - 102.0;
                top = (y + z) - 111.0;
                right = left + 172.0;
                bottom = top + 159.0;
            } else {
                left = x - 35.0;
                top = (y + z) - 1.2e+02;
                right = left + 1.6e+02;
                bottom = top + 166.0;
            }
            sheet = 23;
            if substate < 5 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 172.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xb {
                u1 = 172.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 345.0 / sheet_w;
                v1 = 1.6e+02 / sheet_h;
            } else if substate < 0xc {
                u1 = 345.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 506.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 506.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 667.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0xf {
                u1 = 667.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 828.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x11 {
                u1 = 828.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 989.0 / sheet_w;
                v1 = 167.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = -1.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 1.6e+02 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = 1.6e+02 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 321.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if substate < 0x17 {
                u1 = 321.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 482.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            } else if 0x16 < substate {
                u1 = 482.0 / sheet_w;
                v0 = 167.0 / sheet_h;
                u0 = 643.0 / sheet_w;
                v1 = 334.0 / sheet_h;
            }
        }
        48 | 49 | 52 | 55 | 56 | 57 | 58 => {
            left = x - 68.0;
            top = (y + z) - 1.2e+02;
            right = left + 188.0;
            bottom = top + 1.5e+02;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 188.0 / sheet_w;
            v1 = 151.0 / sheet_h;
            sheet = 30;
        }
        50 => {
            left = x - 72.0;
            top = (y + z) - 124.0;
            right = left + 178.0;
            bottom = top + 152.0;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u0 = 178.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 178.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u0 = 357.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            } else if 0xc < substate {
                u1 = -1.0 / sheet_w;
                v0 = 551.0 / sheet_h;
                u0 = 178.0 / sheet_w;
                v1 = 704.0 / sheet_h;
            }
            sheet = 21;
        }
        51 => {
            left = x - 114.0;
            top = (y + z) - 115.0;
            right = left + 184.0;
            bottom = top + 163.0;
            sheet = 22;
            cycle = substate % 0x51;
            if cycle < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 184.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x15 {
                u1 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 369.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x1f {
                u1 = 369.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x29 {
                u1 = 554.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x33 {
                u1 = 739.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 924.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x3d {
                u1 = 554.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 739.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if cycle < 0x47 {
                u1 = 369.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 554.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            } else if 0x46 < cycle {
                u1 = 184.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 369.0 / sheet_w;
                v1 = 164.0 / sheet_h;
            }
        }
        53 => {
            left = (x - 47.0) - jitter_x;
            top = ((y + z) - 1.1e+02) - jitter_y;
            right = left + 147.0;
            bottom = top + 176.0;
            u1 = 357.0 / sheet_w;
            v0 = 551.0 / sheet_h;
            u0 = 505.0 / sheet_w;
            v1 = 728.0 / sheet_h;
            sheet = 21;
        }
        54 => {
            left = x - (1.0 - z * 0.005) * 96.0;
            top = (y + z) - (1.0 - z * 0.005) * 106.0;
            right = (1.0 - z * 0.005) * 178.0 + left;
            bottom = (1.0 - z * 0.005) * 1.6e+02 + top;
            u1 = 4.7e+02 / sheet_w;
            v0 = 821.0 / sheet_h;
            u0 = 649.0 / sheet_w;
            v1 = 982.0 / sheet_h;
            sheet = 23;
        }
        59 => {
            if substate < 3 {
                left = x - 61.0;
                top = (y + z) - 106.0;
                right = left + 183.0;
                bottom = top + 141.0;
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 183.0 / sheet_w;
                v1 = 142.0 / sheet_h;
                sheet = 21;
            } else if 2 < substate {
                left = x - 101.0;
                top = ((y + z) - 145.0) + (substate as f32);
                right = left + 206.0;
                bottom = top + 184.0;
                u1 = -1.0 / sheet_w;
                v0 = 1.8e+02 / sheet_h;
                u0 = 206.0 / sheet_w;
                v1 = 365.0 / sheet_h;
                sheet = 21;
            }
        }
        60 => {
            left = x - (1.0 - z * 0.005) * 73.0;
            top = (y + z) - (1.0 - z * 0.005) * 1.2e+02;
            right = (1.0 - z * 0.005) * 213.0 + left;
            bottom = (1.0 - z * 0.005) * 206.0 + top;
            if substate < 4 {
                u1 = 536.0 / sheet_w;
                v0 = 546.0 / sheet_h;
                u0 = 7.5e+02 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 7 {
                u1 = 7.5e+02 / sheet_w;
                v0 = 546.0 / sheet_h;
                u0 = 964.0 / sheet_w;
                v1 = 753.0 / sheet_h;
            } else if substate < 0xd {
                u1 = 189.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u0 = 403.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if substate < 0x13 {
                u1 = 403.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            } else if 0x12 < substate {
                u1 = 617.0 / sheet_w;
                v0 = 753.0 / sheet_h;
                u0 = 831.0 / sheet_w;
                v1 = 9.6e+02 / sheet_h;
            }
            sheet = 21;
        }
        61 => {
            left = x - (1.0 - z * 0.005) * 89.0;
            top = (y + z) - (1.0 - z * 0.005) * 7e+01;
            right = (1.0 - z * 0.005) * 189.0 + left;
            bottom = (1.0 - z * 0.005) * 141.0 + top;
            if substate < 3 {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate == 3 {
                u1 = -1.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if substate < 7 {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 847.0 / sheet_h;
            } else if substate < 0xb {
                u1 = -1.0 / sheet_w;
                v0 = 847.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 989.0 / sheet_h;
            } else if 10 < substate {
                u1 = -1.0 / sheet_w;
                v0 = 705.0 / sheet_h;
                u0 = 189.0 / sheet_w;
                v1 = 847.0 / sheet_h;
            }
            sheet = 21;
        }
        98 => {
            left = (x - 61.0) - jitter_x;
            top = ((y + z) - 106.0) - jitter_y;
            right = left + 183.0;
            bottom = top + 141.0;
            u1 = -1.0 / sheet_w;
            v0 = 0.0 / sheet_h;
            u0 = 183.0 / sheet_w;
            v1 = 142.0 / sheet_h;
            sheet = 21;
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
        100 => {
            left = x - 88.0;
            top = (y + z) - 135.0;
            right = left + 218.0;
            bottom = top + 186.0;
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 218.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 218.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 437.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 656.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x13 {
                u1 = 656.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 875.0 / sheet_w;
                v1 = 187.0 / sheet_h;
            } else if substate < 0x15 {
                u1 = -1.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 218.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x17 {
                left = x - 1.6e+02;
                top = (y + z) - 125.0;
                right = left + 278.0;
                bottom = top + 166.0;
                u1 = 218.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x2b {
                pick = i32::from(rng.next_u15()) % 2;
                u1 = 437.0;
                u0 = 656.0;
                if pick == 0 {
                    u1 = 218.0;
                    u0 = 437.0;
                }
                u0 = u0 / sheet_w;
                u1 = u1 / sheet_w;
                v0 = 187.0 / sheet_h;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x48 {
                u1 = 218.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4b {
                u1 = 656.0 / sheet_w;
                v0 = 187.0 / sheet_h;
                u0 = 875.0 / sheet_w;
                v1 = 374.0 / sheet_h;
            } else if substate < 0x4e {
                u1 = -1.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u0 = 218.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if substate < 0x51 {
                u1 = 218.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u0 = 437.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            } else if 0x50 < substate {
                u1 = 437.0 / sheet_w;
                v0 = 374.0 / sheet_h;
                u0 = 656.0 / sheet_w;
                v1 = 561.0 / sheet_h;
            }
            sheet = 25;
        }
        140 => {
            left = x - 107.0;
            top = (y + z) - 175.0;
            right = left + 205.0;
            bottom = top + 212.0;
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 8 {
                u1 = 205.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 10 {
                u1 = 411.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 617.0 / sheet_w;
                v0 = 561.0 / sheet_h;
                u0 = 823.0 / sheet_w;
                v1 = 774.0 / sheet_h;
            } else if substate < 0xe {
                u1 = -1.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x11 {
                left = x - 88.0;
                top = (y + z) - 195.0;
                right = left + 185.0;
                bottom = top + 232.0;
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x13 {
                left = x - 118.0;
                top = (y + z) - 155.0;
                right = left + 245.0;
                bottom = top + 192.0;
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x1f {
                edge = x - 98.0;
                pick = i32::from(rng.next_u15()) % 4;
                left = ((pick as f32) + edge) - 2.0;
                edge = (y + z) - 175.0;
                pick = i32::from(rng.next_u15()) % 4;
                top = ((pick as f32) + edge) - 2.0;
                right = left + 205.0;
                bottom = top + 212.0;
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x47 {
                u1 = 205.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4c {
                u1 = 411.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x4f {
                u1 = 617.0 / sheet_w;
                v0 = 774.0 / sheet_h;
                u0 = 823.0 / sheet_w;
                v1 = 987.0 / sheet_h;
            } else if substate < 0x52 {
                u1 = -1.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 205.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 0x55 {
                u1 = 205.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 411.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x54 < substate {
                u1 = 411.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 617.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            if substate < 0x4f {
                sheet = 25;
            } else {
                sheet = 26;
            }
        }
        160 => {
            left = x - 2e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 8 {
                u1 = 681.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xc {
                u1 = 3.4e+02 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 681.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = -1.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x14 {
                u1 = 681.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0x18 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if 0x17 < substate {
                left = (jitter_x - 5.0) * 0.5 + (x - 2e+02);
                top = ((y + z) - 133.0) - (jitter_y + 3.0) * 0.5;
                right = left + 3.4e+02;
                bottom = top + 212.0;
                pick = i32::from(rng.next_u15()) % 2;
                if pick == 0 {
                    u1 = 3.4e+02 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u0 = 681.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                } else {
                    u1 = 681.0 / sheet_w;
                    v0 = 639.0 / sheet_h;
                    u0 = 1022.0 / sheet_w;
                    v1 = 852.0 / sheet_h;
                }
            }
            sheet = 30;
        }
        161 => {
            left = x - 2e+02;
            top = (y + z) - 133.0;
            right = left + 3.4e+02;
            bottom = top + 212.0;
            if substate < 6 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 10 {
                u1 = -1.0 / sheet_w;
                v0 = 639.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 852.0 / sheet_h;
            } else if substate < 0xe {
                u1 = 681.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x12 {
                u1 = 3.4e+02 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x16 {
                u1 = -1.0 / sheet_w;
                v0 = 426.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 639.0 / sheet_h;
            } else if substate < 0x1a {
                u1 = 681.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x1e {
                u1 = 3.4e+02 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x22 {
                u1 = -1.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 3.4e+02 / sheet_w;
                v1 = 426.0 / sheet_h;
            } else if substate < 0x26 {
                u1 = 681.0 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 1022.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            } else if 0x25 < substate {
                u1 = 3.4e+02 / sheet_w;
                v0 = 0.0 / sheet_h;
                u0 = 681.0 / sheet_w;
                v1 = 213.0 / sheet_h;
            }
            sheet = 30;
        }
        200 => {
            left = x - 84.0;
            top = (y + z) - 118.0;
            right = left + 134.0;
            bottom = top + 154.0;
            u1 = 684.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 819.0 / sheet_w;
            v1 = 698.0 / sheet_h;
            sheet = 24;
        }
        201 => {
            left = x - 72.0;
            top = (y + z) - 1.4e+02;
            right = left + 142.0;
            bottom = top + 1.8e+02;
            u1 = 541.0 / sheet_w;
            v0 = 543.0 / sheet_h;
            u0 = 684.0 / sheet_w;
            v1 = 724.0 / sheet_h;
            sheet = 24;
        }
        202 => {
            left = x - 61.0;
            top = (y + z) - 165.0;
            right = left + 176.0;
            bottom = top + 1.9e+02;
            if substate < 6 {
                u1 = -1.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 176.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0xb {
                u1 = 176.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x10 {
                u1 = 353.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 5.3e+02 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if (substate < 0x3d) || (0x87 < substate) {
                u1 = 5.3e+02 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x3f {
                left = x - 1.2e+02;
                top = (y + z) - 155.0;
                right = left + 181.0;
                bottom = top + 1.8e+02;
                u1 = 707.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x5b {
                u1 = 707.0 / sheet_w;
                v0 = 213.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 404.0 / sheet_h;
            } else if substate < 0x60 {
                u1 = -1.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 176.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x65 {
                u1 = 176.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6a {
                u1 = 353.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 5.3e+02 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x6f {
                u1 = 5.3e+02 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x74 {
                u1 = 707.0 / sheet_w;
                v0 = 404.0 / sheet_h;
                u0 = 884.0 / sheet_w;
                v1 = 595.0 / sheet_h;
            } else if substate < 0x79 {
                u1 = -1.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 176.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x7e {
                u1 = 176.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 353.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x83 {
                u1 = 353.0 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 5.3e+02 / sheet_w;
                v1 = 786.0 / sheet_h;
            } else if substate < 0x88 {
                u1 = 5.3e+02 / sheet_w;
                v0 = 595.0 / sheet_h;
                u0 = 707.0 / sheet_w;
                v1 = 786.0 / sheet_h;
            }
            sheet = 26;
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
