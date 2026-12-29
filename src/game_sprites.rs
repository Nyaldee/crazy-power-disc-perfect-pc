//! Les sprites dessinés par une fonction du jeu chacun : dans le match, le
//! décor, le tableau de score et le premier plan des stages
//! ([`crate::stage_view`]), l'arbitre, les effets ([`crate::effects_view`]), la
//! file d'affichage et les objets ; hors match, la sélection des combattants,
//! l'intro et l'écran VS ([`crate::screens`]). Chaque fonction est
//! transcrite instruction par instruction par `Tools/gen_game_sprites.py`
//! (à relancer plutôt qu'à retoucher à la main) ; elle demande la taille de
//! sa feuille, reçoit les arguments du jeu qu'elle lit, et rend le sprite à
//! poser.
//!
//! Régénérer : `python -I Tools/gen_game_sprites.py <fichier.c> src/game_sprites.rs @Tools/game_sprites.txt`,
//! puis `rustfmt`. Le pseudo-C vient de `Tools\ghidra.bat … DecompileAt.java`
//! sur les adresses du manifeste `Tools/game_sprites.txt` ; une fonction de
//! plus s'y ajoute en fin de liste.

use crate::render::Blend;
use crate::rng::Rng;

/// Un sprite : les quatre coins à l'écran (haut-gauche,
/// haut-droit, bas-gauche, bas-droit, comme les sommets du jeu), leurs
/// coordonnées de texture (rapportées à la taille de la feuille), la
/// couleur et le mélange, et l'emplacement de la feuille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameSprite {
    pub slot: u8,
    pub corners: [[f32; 2]; 4],
    pub uv: [[f32; 2]; 4],
    pub color: [f32; 4],
    pub blend: Blend,
}

/// Le fichier de chaque emplacement de feuille utilisé par ces sprites. Ceux
/// qui dépendent de la partie n'y sont pas : la bannière d'un coup spécial
/// (`0x0f`, `0x23`) est la feuille de la sorte du joueur
/// ([`crate::body::Body::sheet`]), et la feuille du stage (`0x46`) dépend du
/// stage ([`crate::stage_view`]).
pub fn sheet(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0x29 => "DISK_01.ghp",
        0x32 => "JUDGE_GIRL_00.ghp",
        0x33 => "JUDGE_GIRL_01.ghp",
        0x34 => "JUDGE_GIRL_02.ghp",
        0x3c => "SYSTEM_00.ghp",
        0x3d => "SYSTEM_01.ghp",
        0x3e => "kyaraselect.ghp",
        0x3f => "SYSTEM_02.ghp",
        0x40 => "kyaraselect1.ghp",
        0x50 => "Kankyaku_00.ghp",
        0x5a => "EFFECT_00.ghp",
        0x5b => "EFFECT_01.ghp",
        0x5c => "EFFECT_02.ghp",
        0x5d => "EFFECT_03.ghp",
        0x5e => "EFFECT_04.ghp",
        0x5f => "EFFECT_05.ghp",
        _ => return None,
    })
}

/// Le mélange que donnent les états de rendu `SRCBLEND` et `DESTBLEND` du
/// jeu, quand une fonction les pose sous condition.
fn blend_of(src: i32, dst: i32) -> Option<Blend> {
    Some(match (src, dst) {
        (5, 6) => Blend::Normal,
        (1, 4) => Blend::Darken,
        (5, 2) => Blend::Add,
        (3, 2) => Blend::Glow,
        (6, 4) => Blend::Inverse,
        (3, 5) => Blend::Veil,
        (2, 5) => Blend::Haze,
        (5, 1) => Blend::Replace,
        _ => return None,
    })
}

/// Tourne les coins d'un quad de `angle` (radians) autour de l'origine,
/// puis les décale de `to`. Le jeu range le sommet dans la ligne de
/// translation d'une matrice identité et la multiplie par une rotation
/// (`D3DXMatrixRotationZ`) : le sommet devient `(x·cos − y·sin,
/// x·sin + y·cos)`.
fn rotate(corners: [[f32; 2]; 4], angle: f32, to: [f32; 2]) -> [[f32; 2]; 4] {
    let (sin, cos) = angle.sin_cos();
    corners.map(|[x, y]| [x * cos - y * sin + to[0], x * sin + y * cos + to[1]])
}

/// Transcrit de `FUN_0083d3f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083d3f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -141.0 + param_1;
    local_2c = -497.0 + param_3;
    local_28 = local_1c + 922.0;
    local_c = local_2c + 1023.0;
    local_18 = 0.0;
    local_20 = 0.0;
    local_10 = 923.0 / local_14;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008418f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008418f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -666.0;
    local_a8 = 596.0 + 0.0;
    local_c = 665.0 + -666.0;
    local_18 = 1462.0;
    local_10 = 2048.0;
    if param_3 == 360.0 {
        local_18 = 2047.0;
        local_10 = 1461.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_a0 = 358.0 / local_a4;
    local_b0 = 1024.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_3 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083ceb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083ceb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -174.0;
    local_a8 = 104.0 + 0.0;
    local_c = 174.0 + -174.0;
    local_a0 = 288.0 / local_a4;
    local_b0 = 463.0 / local_a4;
    local_18 = 105.0;
    local_10 = 210.0;
    if param_4 == 360.0 {
        local_18 = 209.0;
        local_10 = 104.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00838910` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00838910(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -151.0;
    local_b0 = 75.0 + 0.0;
    local_10 = 151.0 + -151.0;
    local_8 = param_3 % 0x1a;
    local_a8 = 0.0 / local_ac;
    local_b8 = 152.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 5 {
            local_1c = 595.0 / local_18;
            local_14 = 519.0 / local_18;
        } else if (local_8 < 9) || (0x14 < local_8) {
            local_1c = 671.0 / local_18;
            local_14 = 595.0 / local_18;
        } else if local_8 < 0x15 {
            local_1c = 747.0 / local_18;
            local_14 = 671.0 / local_18;
        }
    } else if local_8 < 7 {
        local_1c = 520.0 / local_18;
        local_14 = 596.0 / local_18;
    } else if (local_8 < 0xd) || (0x18 < local_8) {
        local_1c = 596.0 / local_18;
        local_14 = 672.0 / local_18;
    } else if local_8 < 0x19 {
        local_1c = 672.0 / local_18;
        local_14 = 748.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00838330` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00838330(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -151.0;
    local_b0 = 75.0 + 0.0;
    local_10 = 151.0 + -151.0;
    local_8 = param_3 % 0x27;
    local_a8 = 0.0 / local_ac;
    local_b8 = 152.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 9 {
            local_1c = 367.0 / local_18;
            local_14 = 291.0 / local_18;
        } else if (local_8 < 0x11) || (0x1e < local_8) {
            local_1c = 443.0 / local_18;
            local_14 = 367.0 / local_18;
        } else if local_8 < 0x1f {
            local_1c = 519.0 / local_18;
            local_14 = 443.0 / local_18;
        }
    } else if local_8 < 9 {
        local_1c = 292.0 / local_18;
        local_14 = 368.0 / local_18;
    } else if (local_8 < 0x11) || (0x1e < local_8) {
        local_1c = 368.0 / local_18;
        local_14 = 444.0 / local_18;
    } else if local_8 < 0x1f {
        local_1c = 444.0 / local_18;
        local_14 = 520.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083a490` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083a490(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -127.0;
    local_b0 = 73.0 + 0.0;
    local_10 = 127.0 + -127.0;
    local_8 = param_3 % 0x1f;
    local_a8 = 152.0 / local_ac;
    local_b8 = 280.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 7 {
            local_1c = 370.0 / local_18;
            local_14 = 296.0 / local_18;
        } else if (local_8 < 0xd) || (0x18 < local_8) {
            local_1c = 444.0 / local_18;
            local_14 = 370.0 / local_18;
        } else if local_8 < 0x19 {
            local_1c = 518.0 / local_18;
            local_14 = 444.0 / local_18;
        }
    } else if local_8 < 7 {
        local_1c = 297.0 / local_18;
        local_14 = 371.0 / local_18;
    } else if (local_8 < 0xd) || (0x18 < local_8) {
        local_1c = 371.0 / local_18;
        local_14 = 445.0 / local_18;
    } else if local_8 < 0x19 {
        local_1c = 445.0 / local_18;
        local_14 = 519.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00839970` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00839970(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -135.0;
    local_a8 = 74.0 + 0.0;
    local_c = 135.0 + -135.0;
    local_a0 = 152.0 / local_a4;
    local_b0 = 288.0 / local_a4;
    local_18 = 0.0;
    local_10 = 75.0;
    if param_4 == 360.0 {
        local_18 = 74.0;
        local_10 = -1.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083b050` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083b050(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -124.0;
    local_b0 = 67.0 + 0.0;
    local_10 = 124.0 + -124.0;
    local_8 = param_3 % 0xaf;
    local_a8 = 280.0 / local_ac;
    local_b8 = 405.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 0x79 {
            local_1c = 345.0;
            local_14 = 277.0;
            if local_8 % 0x1e < 0x10 {
                local_1c = 277.0;
                local_14 = 209.0;
            }
            local_14 = local_14 / local_18;
            local_1c = local_1c / local_18;
        } else if (local_8 < 0x81) || (0xaa < local_8) {
            local_1c = 413.0 / local_18;
            local_14 = 345.0 / local_18;
        } else if local_8 < 0xab {
            if local_8 % 0x14 < 0xb {
                local_1c = 481.0 / local_18;
                local_14 = 413.0 / local_18;
            } else {
                local_1c = 549.0 / local_18;
                local_14 = 481.0 / local_18;
            }
        }
    } else if local_8 < 0x79 {
        local_1c = 278.0;
        local_14 = 346.0;
        if local_8 % 0x1e < 0x10 {
            local_1c = 210.0;
            local_14 = 278.0;
        }
        local_14 = local_14 / local_18;
        local_1c = local_1c / local_18;
    } else if (local_8 < 0x81) || (0xaa < local_8) {
        local_1c = 346.0 / local_18;
        local_14 = 414.0 / local_18;
    } else if local_8 < 0xab {
        if local_8 % 0x14 < 0xb {
            local_1c = 414.0 / local_18;
            local_14 = 482.0 / local_18;
        } else {
            local_1c = 482.0 / local_18;
            local_14 = 550.0 / local_18;
        }
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083c970` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083c970(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -174.0;
    local_a8 = 104.0 + 0.0;
    local_c = 174.0 + -174.0;
    local_a0 = 288.0 / local_a4;
    local_b0 = 463.0 / local_a4;
    local_18 = 0.0;
    local_10 = 105.0;
    if param_4 == 360.0 {
        local_18 = 104.0;
        local_10 = -1.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00837840` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00837840(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -101.0;
    local_a8 = 31.0 + 0.0;
    local_c = 101.0 + -101.0;
    local_18 = 32.0 / local_14;
    local_a0 = 0.0 / local_a4;
    local_10 = 64.0 / local_14;
    local_b0 = 102.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00838ef0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00838ef0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -142.0;
    local_a8 = 63.0 + 0.0;
    local_c = 142.0 + -142.0;
    local_a0 = 0.0 / local_a4;
    local_b0 = 143.0 / local_a4;
    local_18 = 748.0;
    local_10 = 812.0;
    if param_4 == 360.0 {
        local_18 = 811.0;
        local_10 = 747.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00837d50` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00837d50(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -151.0;
    local_b0 = 75.0 + 0.0;
    local_10 = 151.0 + -151.0;
    local_8 = param_3 % 0x1f;
    local_a8 = 0.0 / local_ac;
    local_b8 = 152.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 7 {
            local_1c = 139.0 / local_18;
            local_14 = 63.0 / local_18;
        } else if (local_8 < 0xd) || (0x18 < local_8) {
            local_1c = 215.0 / local_18;
            local_14 = 139.0 / local_18;
        } else if local_8 < 0x19 {
            local_1c = 291.0 / local_18;
            local_14 = 215.0 / local_18;
        }
    } else if local_8 < 7 {
        local_1c = 64.0 / local_18;
        local_14 = 140.0 / local_18;
    } else if (local_8 < 0xd) || (0x18 < local_8) {
        local_1c = 140.0 / local_18;
        local_14 = 216.0 / local_18;
    } else if local_8 < 0x19 {
        local_1c = 216.0 / local_18;
        local_14 = 292.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083c430` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083c430(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -133.0;
    local_a8 = 120.0 + 0.0;
    local_c = 133.0 + -133.0;
    local_a0 = 152.0 / local_a4;
    local_b0 = 285.0 / local_a4;
    local_18 = 741.0;
    local_10 = 862.0;
    if param_4 == 360.0 {
        local_18 = 861.0;
        local_10 = 740.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083aa70` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083aa70(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -127.0;
    local_b0 = 73.0 + 0.0;
    local_10 = 127.0 + -127.0;
    local_8 = param_3 % 0x1f;
    local_a8 = 152.0 / local_ac;
    local_b8 = 280.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 7 {
            local_1c = 592.0 / local_18;
            local_14 = 518.0 / local_18;
        } else if (local_8 < 0xd) || (0x18 < local_8) {
            local_1c = 666.0 / local_18;
            local_14 = 592.0 / local_18;
        } else if local_8 < 0x19 {
            local_1c = 740.0 / local_18;
            local_14 = 666.0 / local_18;
        }
    } else if local_8 < 7 {
        local_1c = 519.0 / local_18;
        local_14 = 593.0 / local_18;
    } else if (local_8 < 0xd) || (0x18 < local_8) {
        local_1c = 593.0 / local_18;
        local_14 = 667.0 / local_18;
    } else if local_8 < 0x19 {
        local_1c = 667.0 / local_18;
        local_14 = 741.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00839eb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00839eb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -127.0;
    local_b0 = 73.0 + 0.0;
    local_10 = 127.0 + -127.0;
    local_8 = param_3 % 0x1f;
    local_a8 = 152.0 / local_ac;
    local_b8 = 280.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 7 {
            local_1c = 148.0 / local_18;
            local_14 = 74.0 / local_18;
        } else if (local_8 < 0xd) || (0x18 < local_8) {
            local_1c = 222.0 / local_18;
            local_14 = 148.0 / local_18;
        } else if local_8 < 0x19 {
            local_1c = 296.0 / local_18;
            local_14 = 222.0 / local_18;
        }
    } else if local_8 < 7 {
        local_1c = 75.0 / local_18;
        local_14 = 149.0 / local_18;
    } else if (local_8 < 0xd) || (0x18 < local_8) {
        local_1c = 149.0 / local_18;
        local_14 = 223.0 / local_18;
    } else if local_8 < 0x19 {
        local_1c = 223.0 / local_18;
        local_14 = 297.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083b6f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083b6f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -124.0;
    local_b0 = 67.0 + 0.0;
    local_10 = 124.0 + -124.0;
    local_8 = param_3 % 0xe1;
    local_a8 = 280.0 / local_ac;
    local_b8 = 405.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 0xa1 {
            local_1c = 685.0;
            local_14 = 617.0;
            if local_8 % 0x28 < 0x15 {
                local_1c = 617.0;
                local_14 = 549.0;
            }
            local_14 = local_14 / local_18;
            local_1c = local_1c / local_18;
        } else if (local_8 < 0xa9) || (0xdc < local_8) {
            local_1c = 753.0 / local_18;
            local_14 = 685.0 / local_18;
        } else if local_8 < 0xdd {
            if local_8 % 0x1e < 0x10 {
                local_1c = 821.0 / local_18;
                local_14 = 753.0 / local_18;
            } else {
                local_1c = 889.0 / local_18;
                local_14 = 821.0 / local_18;
            }
        }
    } else if local_8 < 0xa1 {
        local_1c = 618.0;
        local_14 = 686.0;
        if local_8 % 0x28 < 0x15 {
            local_1c = 550.0;
            local_14 = 618.0;
        }
        local_14 = local_14 / local_18;
        local_1c = local_1c / local_18;
    } else if (local_8 < 0xa9) || (0xdc < local_8) {
        local_1c = 686.0 / local_18;
        local_14 = 754.0 / local_18;
    } else if local_8 < 0xdd {
        if local_8 % 0x1e < 0x10 {
            local_1c = 754.0 / local_18;
            local_14 = 822.0 / local_18;
        } else {
            local_1c = 822.0 / local_18;
            local_14 = 890.0 / local_18;
        }
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083bd90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083bd90(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: i32 = 0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = -124.0;
    local_b0 = 67.0 + 0.0;
    local_10 = 124.0 + -124.0;
    local_8 = param_3 % 0x91;
    local_a8 = 405.0 / local_ac;
    local_b8 = 530.0 / local_ac;
    if param_4 == 360.0 {
        if local_8 < 0x65 {
            local_1c = 345.0;
            local_14 = 277.0;
            if local_8 % 0x1e < 0x10 {
                local_1c = 277.0;
                local_14 = 209.0;
            }
            local_14 = local_14 / local_18;
            local_1c = local_1c / local_18;
        } else if (local_8 < 0x6d) || (0x8c < local_8) {
            local_1c = 413.0 / local_18;
            local_14 = 345.0 / local_18;
        } else if local_8 < 0x8d {
            if local_8 % 0x14 < 0xb {
                local_1c = 481.0 / local_18;
                local_14 = 413.0 / local_18;
            } else {
                local_1c = 549.0 / local_18;
                local_14 = 481.0 / local_18;
            }
        }
    } else if local_8 < 0x65 {
        local_1c = 278.0;
        local_14 = 346.0;
        if local_8 % 0x1e < 0x10 {
            local_1c = 210.0;
            local_14 = 278.0;
        }
        local_14 = local_14 / local_18;
        local_1c = local_1c / local_18;
    } else if (local_8 < 0x6d) || (0x8c < local_8) {
        local_1c = 346.0 / local_18;
        local_14 = 414.0 / local_18;
    } else if local_8 < 0x8d {
        if local_8 % 0x14 < 0xb {
            local_1c = 414.0 / local_18;
            local_14 = 482.0 / local_18;
        } else {
            local_1c = 482.0 / local_18;
            local_14 = 550.0 / local_18;
        }
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00837330` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00837330(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -107.0;
    local_a8 = 31.0 + 0.0;
    local_c = 107.0 + -107.0;
    local_18 = 0.0 / local_14;
    local_a0 = 0.0 / local_a4;
    local_10 = 32.0 / local_14;
    local_b0 = 108.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00839430` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00839430(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x50);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -127.0;
    local_a8 = 89.0 + 0.0;
    local_c = 127.0 + -127.0;
    local_a0 = 0.0 / local_a4;
    local_b0 = 128.0 / local_a4;
    local_18 = 812.0;
    local_10 = 902.0;
    if param_4 == 360.0 {
        local_18 = 901.0;
        local_10 = 811.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x50,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083e360` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083e360(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -10.0 + param_1;
    local_2c = -20.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 573.0;
    local_c = local_2c + 99.0;
    local_18 = 1150.0 / local_14;
    local_20 = 64.0 / local_24;
    local_10 = 1724.0 / local_14;
    local_30 = 164.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0083e740` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083e740(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -10.0 + param_1;
    local_2c = -20.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 573.0;
    local_c = local_2c + 99.0;
    local_18 = 1150.0 / local_14;
    local_20 = 64.0 / local_24;
    local_10 = 1724.0 / local_14;
    local_30 = 164.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0083f6c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083f6c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 535.0 + param_1 + param_4;
    local_2c = 130.0 + param_3;
    local_28 = local_1c + 185.0;
    local_c = local_2c + 312.0;
    local_18 = 1150.0 / local_14;
    local_20 = 164.0 / local_24;
    local_10 = 1336.0 / local_14;
    local_30 = 477.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0083eb20` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083eb20(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
    param_9: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 23.0) + param_1 + param_4;
    local_2c = (param_7 as f32) + param_3;
    local_28 = local_1c + 23.0;
    local_c = (param_9 as f32) + param_3;
    local_18 = 1336.0 / local_14;
    local_20 = 164.0 / local_24;
    local_10 = 1360.0 / local_14;
    local_30 = 513.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0083faa0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083faa0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 562.0 + param_1 + param_4;
    local_2c = 48.0 + param_3;
    local_28 = local_1c + 219.0;
    local_c = local_2c + 92.0;
    local_10 = 922.0 / local_14;
    local_20 = 621.0 / local_24;
    local_18 = 1142.0 / local_14;
    local_30 = 714.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083fe80` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083fe80(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -142.0 + param_1 + param_4;
    local_2c = 48.0 + param_3;
    local_28 = local_1c + 219.0;
    local_c = local_2c + 92.0;
    local_18 = 923.0 / local_14;
    local_20 = 621.0 / local_24;
    local_10 = 1143.0 / local_14;
    local_30 = 714.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083d7c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083d7c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 64.0 + param_1;
    local_2c = -54.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 512.0;
    local_c = local_2c + 63.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1436.0 / local_14;
    local_30 = 64.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083df80` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083df80(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
    param_9: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 3.0) + param_1 + param_4;
    local_2c = ((param_7 as f32) + param_3) - 20.0;
    local_28 = local_1c + 6.0;
    local_c = ((param_9 as f32) + param_3) - 20.0;
    local_18 = 1143.0 / local_14;
    local_20 = 64.0 / local_24;
    local_10 = 1150.0 / local_14;
    local_30 = 350.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00840260` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00840260(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 139.0 + param_1;
    local_2c = -166.0 + param_3 + (param_6 as f32);
    local_28 = local_1c + 362.0;
    local_c = local_2c + 143.0;
    local_18 = 923.0 / local_14;
    local_20 = 477.0 / local_24;
    local_10 = 1286.0 / local_14;
    local_30 = 621.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00840640` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00840640(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1;
    local_2c = param_2;
    local_28 = param_1 + 25.0;
    local_c = param_2 + 34.0;
    match param_3 {
        0 => {
            local_18 = 641.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 667.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        1 => {
            local_18 = 667.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 693.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        2 => {
            local_18 = 693.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 719.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        3 => {
            local_18 = 719.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 745.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        4 => {
            local_18 = 745.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 771.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        5 => {
            local_18 = 771.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 797.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        6 => {
            local_18 = 797.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 823.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        7 => {
            local_18 = 823.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 849.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        8 => {
            local_18 = 849.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 875.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        9 => {
            local_18 = 875.0 / local_14;
            local_20 = 220.0 / local_24;
            local_10 = 901.0 / local_14;
            local_30 = 255.0 / local_24;
        }
        _ => return None,
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00841220` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00841220(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_c: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    if param_4 == 0.0 {
        local_c = param_3 % 0x18;
    } else {
        local_c = 0x17 - param_3 % 0x18;
    }
    local_20 = -9.0;
    local_b4 = -10.0;
    local_b0 = 18.0 + -9.0;
    local_10 = 15.0 + -10.0;
    local_a8 = 0.0 / local_ac;
    local_b8 = 16.0 / local_ac;
    if local_c < 2 {
        local_1c = 1440.0 / local_18;
        local_14 = 1459.0 / local_18;
    } else if local_c < 4 {
        local_1c = 1459.0 / local_18;
        local_14 = 1478.0 / local_18;
    } else if local_c < 6 {
        local_1c = 1478.0 / local_18;
        local_14 = 1497.0 / local_18;
    } else if local_c < 8 {
        local_1c = 1497.0 / local_18;
        local_14 = 1516.0 / local_18;
    } else if local_c < 10 {
        local_1c = 1516.0 / local_18;
        local_14 = 1535.0 / local_18;
    } else if local_c < 0xc {
        local_1c = 1535.0 / local_18;
        local_14 = 1554.0 / local_18;
    } else if local_c < 0xe {
        local_1c = 1554.0 / local_18;
        local_14 = 1573.0 / local_18;
    } else if local_c < 0x10 {
        local_1c = 1573.0 / local_18;
        local_14 = 1592.0 / local_18;
    } else if local_c < 0x12 {
        local_1c = 1592.0 / local_18;
        local_14 = 1611.0 / local_18;
    } else if local_c < 0x14 {
        local_1c = 1611.0 / local_18;
        local_14 = 1630.0 / local_18;
    } else if local_c < 0x16 {
        local_1c = 1630.0 / local_18;
        local_14 = 1649.0 / local_18;
    } else if 0x15 < local_c {
        local_1c = 1649.0 / local_18;
        local_14 = 1668.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00840c30` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00840c30(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1;
    local_2c = param_2;
    local_28 = param_1 + 12.0;
    local_c = param_2 + 18.0;
    match param_3 {
        0 => {
            local_18 = 641.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 654.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        1 => {
            local_18 = 654.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 667.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        2 => {
            local_18 = 667.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 680.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        3 => {
            local_18 = 680.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 693.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        4 => {
            local_18 = 693.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 706.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        5 => {
            local_18 = 706.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 719.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        6 => {
            local_18 = 719.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 732.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        7 => {
            local_18 = 732.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 745.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        8 => {
            local_18 = 745.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 758.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        9 => {
            local_18 = 758.0 / local_14;
            local_20 = 255.0 / local_24;
            local_10 = 771.0 / local_14;
            local_30 = 274.0 / local_24;
        }
        _ => return None,
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083ef00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083ef00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 562.0 + param_1 + param_4;
    local_2c = 48.0 + param_3;
    local_28 = local_1c + 219.0;
    local_c = local_2c + 403.0;
    local_10 = 922.0 / local_14;
    local_20 = 64.0 / local_24;
    local_18 = 1142.0 / local_14;
    local_30 = 468.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083f2e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083f2e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -142.0 + param_1 + param_4;
    local_2c = 48.0 + param_3;
    local_28 = local_1c + 219.0;
    local_c = local_2c + 403.0;
    local_18 = 923.0 / local_14;
    local_20 = 64.0 / local_24;
    local_10 = 1143.0 / local_14;
    local_30 = 468.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0083dba0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0083dba0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
    param_9: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 64.0 + param_1;
    local_2c = -41.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 512.0;
    local_c = local_2c + 63.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1436.0 / local_14;
    local_30 = 64.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, param_9],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00765b40` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00765b40(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x32);
    let mut local_10: f32 = 0.0;
    let mut local_14: i32 = 0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    match param_3 {
        0 => {
            local_20 = -104.0 + param_1;
            local_30 = -124.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 124.0;
            local_1c = 0.0 / local_18;
            local_24 = 0.0 / local_28;
            local_10 = 208.0 / local_18;
            local_34 = 125.0 / local_28;
            local_14 = 0x32;
        }
        1 => {
            local_20 = -104.0 + param_1;
            local_30 = -124.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 124.0;
            local_1c = 208.0 / local_18 + 0.0;
            local_24 = 0.0 / local_28;
            local_10 = 416.0 / local_18;
            local_34 = 125.0 / local_28;
            local_14 = 0x32;
        }
        2 => {
            local_20 = -104.0 + param_1;
            local_30 = -124.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 124.0;
            local_1c = 416.0 / local_18 + 0.0;
            local_24 = 0.0 / local_28;
            local_10 = 624.0 / local_18;
            local_34 = 125.0 / local_28;
            local_14 = 0x32;
        }
        3 => {
            local_20 = -108.0 + param_1;
            local_30 = -125.0 + param_2;
            local_2c = local_20 + 215.0;
            local_c = local_30 + 125.0;
            if param_4 < 5 {
                local_1c = 625.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 841.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 9 {
                local_1c = 0.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0xd {
                local_1c = 216.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x11 {
                local_1c = 432.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x15 {
                local_1c = 648.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 864.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x19 {
                local_1c = 0.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x1d {
                local_1c = 216.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x21 {
                local_1c = 432.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x25 {
                local_1c = 648.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 864.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x29 {
                local_1c = 0.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 504.0 / local_28;
            } else if param_4 < 0x2d {
                local_1c = 216.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 504.0 / local_28;
            } else if param_4 < 0x31 {
                local_1c = 432.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 504.0 / local_28;
            } else if param_4 < 0x35 {
                local_1c = 648.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 864.0 / local_18;
                local_34 = 504.0 / local_28;
            } else if param_4 < 0x39 {
                local_1c = 0.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 630.0 / local_28;
            } else if param_4 < 0x3d {
                local_1c = 216.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 630.0 / local_28;
            } else if 0x3c < param_4 {
                local_1c = 432.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 630.0 / local_28;
            }
            local_14 = 0x32;
        }
        4 => {
            local_20 = -106.0 + param_1;
            local_30 = -125.0 + param_2;
            local_2c = local_20 + 215.0;
            local_c = local_30 + 125.0;
            if param_4 < 5 {
                local_1c = 0.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 9 {
                local_1c = 216.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 0xd {
                local_1c = 432.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 0x11 {
                local_1c = 648.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 864.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 0x15 {
                local_1c = 0.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x19 {
                local_1c = 216.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x1d {
                local_1c = 432.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x21 {
                local_1c = 648.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 864.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x25 {
                local_1c = 0.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x29 {
                local_1c = 216.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x2d {
                local_1c = 432.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x31 {
                local_1c = 648.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 864.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x35 {
                local_1c = 0.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 216.0 / local_18;
                local_34 = 504.0 / local_28;
            } else if param_4 < 0x39 {
                local_1c = 216.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 432.0 / local_18;
                local_34 = 504.0 / local_28;
            } else if param_4 < 0x3d {
                local_1c = 432.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 648.0 / local_18;
                local_34 = 504.0 / local_28;
            } else if 0x3c < param_4 {
                local_1c = 648.0 / local_18;
                local_24 = 378.0 / local_28;
                local_10 = 864.0 / local_18;
                local_34 = 504.0 / local_28;
            }
            local_14 = 0x33;
        }
        5 => {
            local_20 = -104.0 + param_1;
            local_30 = -124.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 124.0;
            if param_4 < 5 {
                local_1c = 650.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 858.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 9 {
                local_1c = 0.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0xd {
                local_1c = 208.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0x11 {
                local_1c = 416.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0x15 {
                local_1c = 624.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0x19 {
                local_1c = 0.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 880.0 / local_28;
            } else if param_4 < 0x47 {
                local_1c = 208.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 880.0 / local_28;
            } else if param_4 < 0x4c {
                local_1c = 416.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 880.0 / local_28;
            } else if 0x4b < param_4 {
                local_1c = 624.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 880.0 / local_28;
            }
            local_14 = 0x32;
        }
        6 => {
            local_20 = -102.0 + param_1;
            local_30 = -124.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 124.0;
            if param_4 < 5 {
                local_1c = 0.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 9 {
                local_1c = 208.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 0xd {
                local_1c = 416.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 0x11 {
                local_1c = 624.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 0x15 {
                local_1c = 0.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if param_4 < 0x19 {
                local_1c = 208.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if param_4 < 0x47 {
                local_1c = 416.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if param_4 < 0x4c {
                local_1c = 624.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if 0x4b < param_4 {
                local_1c = 0.0 / local_18;
                local_24 = 754.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 879.0 / local_28;
            }
            local_14 = 0x33;
        }
        7 => {
            local_20 = -104.0 + param_1;
            local_30 = -124.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 124.0;
            if param_4 < 5 {
                local_1c = 650.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 858.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 9 {
                local_1c = 0.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0xd {
                local_1c = 208.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0x11 {
                local_1c = 416.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0x15 {
                local_1c = 624.0 / local_18;
                local_24 = 630.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 755.0 / local_28;
            } else if param_4 < 0x19 {
                local_1c = 0.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 880.0 / local_28;
            } else if param_4 < 0xab {
                local_1c = 208.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 880.0 / local_28;
            } else if param_4 < 0xb0 {
                local_1c = 416.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 880.0 / local_28;
            } else if 0xaf < param_4 {
                local_1c = 624.0 / local_18;
                local_24 = 755.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 880.0 / local_28;
            }
            local_14 = 0x32;
        }
        8 => {
            local_20 = -102.0 + param_1;
            local_30 = -124.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 124.0;
            if param_4 < 5 {
                local_1c = 0.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 9 {
                local_1c = 208.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 0xd {
                local_1c = 416.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 0x11 {
                local_1c = 624.0 / local_18;
                local_24 = 504.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 629.0 / local_28;
            } else if param_4 < 0x15 {
                local_1c = 0.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if param_4 < 0x19 {
                local_1c = 208.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if param_4 < 0xab {
                local_1c = 416.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if param_4 < 0xb0 {
                local_1c = 624.0 / local_18;
                local_24 = 629.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 754.0 / local_28;
            } else if 0xaf < param_4 {
                local_1c = 0.0 / local_18;
                local_24 = 754.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 879.0 / local_28;
            }
            local_14 = 0x33;
        }
        9 => {
            local_20 = -104.0 + param_1;
            local_30 = -125.0 + param_2;
            local_2c = local_20 + 207.0;
            local_c = local_30 + 125.0;
            if param_4 < 7 {
                local_1c = 0.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 0xd {
                local_1c = 208.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 0x13 {
                local_1c = 416.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 624.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 0x19 {
                local_1c = 624.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if param_4 < 0x1f {
                local_1c = 624.0 / local_18;
                local_24 = 126.0 / local_28;
                local_10 = 832.0 / local_18;
                local_34 = 252.0 / local_28;
            } else if param_4 < 0x33 {
                local_1c = 208.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x39 {
                local_1c = 0.0 / local_18;
                local_24 = 252.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 378.0 / local_28;
            } else if param_4 < 0x3f {
                local_1c = 0.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 208.0 / local_18;
                local_34 = 126.0 / local_28;
            } else if 0x3e < param_4 {
                local_1c = 208.0 / local_18;
                local_24 = 0.0 / local_28;
                local_10 = 416.0 / local_18;
                local_34 = 126.0 / local_28;
            }
            local_14 = 0x34;
        }
        _ => return None,
    }
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_c],
        [local_2c, local_c],
    ];
    uv = [
        [local_1c, local_24],
        [local_10, local_24],
        [local_1c, local_34],
        [local_10, local_34],
    ];
    Some(GameSprite {
        slot: local_14 as u8,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00479fe0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00479fe0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_20 = (param_3 / 4.0 + (param_1 - 87.0)) - ((param_4 / 4) as f32);
    local_30 = (param_3 / 4.0 + (param_2 - 77.0) + param_3) - (param_4 as f32);
    local_2c = ((local_20 + 174.0) - param_3 / 2.0) + (param_4 as f32);
    local_10 = ((local_30 + 154.0) - param_3 / 2.0) + ((param_4 / 4) as f32);
    local_1c = 510.0 / local_18;
    local_24 = 190.0 / local_28;
    local_14 = 598.0 / local_18;
    local_34 = 268.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    if param_5 == 0 {
        uv = [
            [local_14, local_24],
            [local_1c, local_24],
            [local_14, local_34],
            [local_1c, local_34],
        ];
    } else {
        uv = [
            [local_1c, local_24],
            [local_14, local_24],
            [local_1c, local_34],
            [local_14, local_34],
        ];
    }
    local_8 = (param_4 as f32) * 0.5 * 0.1;
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [0.4, 0.8 - local_8, 1.0 - local_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0047ac00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047ac00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_20 = param_3 / 4.0 + (param_1 - 132.0) + ((param_4 << 1) as f32);
    local_30 = (param_3 / 4.0 + (param_2 - 90.0) + param_3) - ((param_4 << 1) as f32);
    local_2c = ((local_20 + 264.0) - param_3 / 2.0) - ((param_4 << 1) as f32);
    local_10 = ((local_30 + 180.0) - param_3 / 2.0) + ((param_4 << 2) as f32);
    local_1c = 870.0 / local_18;
    local_24 = 190.0 / local_28;
    local_14 = 1003.0 / local_18;
    local_34 = 298.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    if param_5 == 0 {
        uv = [
            [local_14, local_24],
            [local_1c, local_24],
            [local_14, local_34],
            [local_1c, local_34],
        ];
    } else {
        uv = [
            [local_1c, local_24],
            [local_14, local_24],
            [local_1c, local_34],
            [local_14, local_34],
        ];
    }
    local_8 = (param_4 as f32) * 0.5 * 0.1;
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [1.0 - local_8, 1.0 - local_8, 1.0 - local_8, 1.0 - local_8],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0047b110` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047b110(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_20 = param_1 - (1.0 - param_3 * 0.005) * 113.0;
    local_30 = param_2 - (1.0 - param_3 * 0.005) * 130.0;
    local_2c = (1.0 - param_3 * 0.005) * 226.0 + local_20;
    local_10 = (1.0 - param_3 * 0.005) * 260.0 + local_30;
    if param_4 < 4 {
        local_1c = 0.0 / local_18;
        local_24 = 410.0 / local_28;
        local_14 = 114.0 / local_18;
        local_34 = 541.0 / local_28;
    } else if param_4 < 8 {
        local_1c = 114.0 / local_18;
        local_24 = 410.0 / local_28;
        local_14 = 228.0 / local_18;
        local_34 = 541.0 / local_28;
    } else if param_4 < 0xb {
        local_1c = 228.0 / local_18;
        local_24 = 410.0 / local_28;
        local_14 = 342.0 / local_18;
        local_34 = 541.0 / local_28;
    } else if param_4 < 0xe {
        local_1c = 342.0 / local_18;
        local_24 = 410.0 / local_28;
        local_14 = 456.0 / local_18;
        local_34 = 541.0 / local_28;
    } else if 0xd < param_4 {
        local_1c = 456.0 / local_18;
        local_24 = 410.0 / local_28;
        local_14 = 570.0 / local_18;
        local_34 = 541.0 / local_28;
    }
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    if param_5 == 0 {
        uv = [
            [local_14, local_24],
            [local_1c, local_24],
            [local_14, local_34],
            [local_1c, local_34],
        ];
    } else {
        uv = [
            [local_1c, local_24],
            [local_14, local_24],
            [local_1c, local_34],
            [local_14, local_34],
        ];
    }
    local_8 = (param_4 as f32) * 0.5 * 0.1;
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [1.0 - local_8, 1.0 - local_8, 1.0, 1.0 - local_8 / 2.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0047a4e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047a4e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 100.0 + -86.0;
    local_b4 = param_3 / 100.0 + -96.0;
    local_b0 = (local_20 + 172.0) - param_3 / 50.0;
    local_10 = (local_b4 + 192.0) - param_3 / 50.0;
    if param_4 < 4 {
        local_1c = 0.0 / local_18;
        local_a8 = 290.0 / local_ac;
        local_14 = 109.0 / local_18;
        local_b8 = 410.0 / local_ac;
    } else if param_4 < 6 {
        local_1c = 109.0 / local_18;
        local_a8 = 290.0 / local_ac;
        local_14 = 218.0 / local_18;
        local_b8 = 410.0 / local_ac;
    } else if param_4 < 8 {
        local_1c = 218.0 / local_18;
        local_a8 = 290.0 / local_ac;
        local_14 = 327.0 / local_18;
        local_b8 = 410.0 / local_ac;
    } else if param_4 < 10 {
        local_1c = 327.0 / local_18;
        local_a8 = 290.0 / local_ac;
        local_14 = 436.0 / local_18;
        local_b8 = 410.0 / local_ac;
    } else if param_4 < 0xc {
        local_1c = 436.0 / local_18;
        local_a8 = 290.0 / local_ac;
        local_14 = 545.0 / local_18;
        local_b8 = 410.0 / local_ac;
    } else if param_4 < 0xe {
        local_1c = 545.0 / local_18;
        local_a8 = 290.0 / local_ac;
        local_14 = 654.0 / local_18;
        local_b8 = 410.0 / local_ac;
    } else if 0xd < param_4 {
        local_1c = 654.0 / local_18;
        local_a8 = 290.0 / local_ac;
        local_14 = 763.0 / local_18;
        local_b8 = 410.0 / local_ac;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [1.0 - local_8, 1.0 - local_8, 1.0, 1.0 - local_8 / 2.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0047b6d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047b6d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 100.0 + -235.0;
    local_b4 = param_3 / 100.0 + -100.0 + ((param_4 * 3) as f32);
    local_b0 = (local_20 + 240.0) - param_3 / 50.0;
    local_10 = ((local_b4 + 200.0) - param_3 / 50.0) - ((param_4 * 6) as f32);
    if param_4 < 2 {
        local_1c = 0.0 / local_18;
        local_a8 = 550.0 / local_ac;
        local_14 = 159.0 / local_18;
        local_b8 = 671.0 / local_ac;
    } else if param_4 < 3 {
        local_1c = 159.0 / local_18;
        local_a8 = 550.0 / local_ac;
        local_14 = 318.0 / local_18;
        local_b8 = 671.0 / local_ac;
    } else if param_4 < 4 {
        local_1c = 318.0 / local_18;
        local_a8 = 550.0 / local_ac;
        local_14 = 477.0 / local_18;
        local_b8 = 671.0 / local_ac;
    } else if param_4 < 5 {
        local_1c = 477.0 / local_18;
        local_a8 = 550.0 / local_ac;
        local_14 = 636.0 / local_18;
        local_b8 = 671.0 / local_ac;
    } else if param_4 < 6 {
        local_1c = 636.0 / local_18;
        local_a8 = 550.0 / local_ac;
        local_14 = 795.0 / local_18;
        local_b8 = 671.0 / local_ac;
    } else if param_4 < 7 {
        local_1c = 795.0 / local_18;
        local_a8 = 550.0 / local_ac;
        local_14 = 954.0 / local_18;
        local_b8 = 671.0 / local_ac;
    } else if 6 < param_4 {
        local_1c = 590.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 749.0 / local_18;
        local_b8 = 531.0 / local_ac;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.5 * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [0.6, 0.6 - local_8, 0.4 - local_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0047e560` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047e560(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 4.0 + -60.0;
    local_b4 = param_3 / 6.0 + -11.5;
    local_b0 = (local_20 + 120.0) - param_3 / 2.0;
    local_10 = (local_b4 + 23.0) - param_3 / 3.0;
    local_1c = 900.0 / local_18;
    local_a8 = 10.0 / local_ac;
    local_14 = 1021.0 / local_18;
    local_b8 = 34.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0047eab0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047eab0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 4.0 + -60.0;
    local_b4 = param_3 / 6.0 + -11.5;
    local_b0 = (local_20 + 120.0) - param_3 / 2.0;
    local_10 = (local_b4 + 23.0) - param_3 / 3.0;
    local_1c = 900.0 / local_18;
    local_a8 = 10.0 / local_ac;
    local_14 = 1021.0 / local_18;
    local_b8 = 34.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.05;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0047f000` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047f000(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -63.0;
    local_b4 = -137.0;
    local_b0 = 126.0 + -63.0;
    local_10 = 274.0 + -137.0;
    if param_4 < 5 {
        local_1c = 750.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 794.0 / local_18;
        local_b8 = 528.0 / local_ac;
    } else if param_4 < 7 {
        local_1c = 794.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 838.0 / local_18;
        local_b8 = 528.0 / local_ac;
    } else if param_4 < 9 {
        local_1c = 838.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 882.0 / local_18;
        local_b8 = 528.0 / local_ac;
    } else if param_4 < 0xb {
        local_1c = 882.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 926.0 / local_18;
        local_b8 = 528.0 / local_ac;
    } else if 10 < param_4 {
        local_1c = 926.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 970.0 / local_18;
        local_b8 = 528.0 / local_ac;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.5 * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0047f650` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047f650(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 2.0 + -65.0;
    local_b4 = param_3 / 2.0 + -106.0;
    local_b0 = (local_20 + 130.0) - param_3;
    local_10 = (local_b4 + 212.0) - param_3;
    if param_4 < 2 {
        local_1c = 0.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 66.0 / local_18;
        local_b8 = 787.0 / local_ac;
    } else if param_4 < 3 {
        local_1c = 66.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 132.0 / local_18;
        local_b8 = 787.0 / local_ac;
    } else if param_4 < 4 {
        local_1c = 132.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 198.0 / local_18;
        local_b8 = 787.0 / local_ac;
    } else if param_4 < 6 {
        local_1c = 198.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 264.0 / local_18;
        local_b8 = 787.0 / local_ac;
    } else if 5 < param_4 {
        local_1c = 264.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 330.0 / local_18;
        local_b8 = 787.0 / local_ac;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0047fcb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047fcb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 4.0 + -122.0;
    local_b4 = param_3 / 6.0 + -121.5;
    local_b0 = (local_20 + 244.0) - param_3 / 2.0;
    local_10 = (local_b4 + 242.0) - param_3 / 3.0;
    if param_4 < 4 {
        local_1c = 330.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 453.0 / local_18;
        local_b8 = 802.0 / local_ac;
    } else if param_4 < 7 {
        local_1c = 453.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 576.0 / local_18;
        local_b8 = 802.0 / local_ac;
    } else if param_4 < 10 {
        local_1c = 576.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 699.0 / local_18;
        local_b8 = 802.0 / local_ac;
    } else if param_4 < 0xd {
        local_1c = 699.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 822.0 / local_18;
        local_b8 = 802.0 / local_ac;
    } else if 0xc < param_4 {
        local_1c = 822.0 / local_18;
        local_a8 = 680.0 / local_ac;
        local_14 = 945.0 / local_18;
        local_b8 = 802.0 / local_ac;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.05;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00480320` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00480320(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = param_3 / 4.0 + -239.0;
    local_ac = param_3 / 6.0 + -25.0;
    local_a8 = (local_1c + 478.0) - param_3 / 2.0;
    local_c = (local_ac + 50.0) - param_3 / 3.0;
    if param_4 < 3 {
        local_18 = 600.0 / local_14;
        local_a0 = 190.0 / local_a4;
        local_10 = 840.0 / local_14;
        local_b0 = 208.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 600.0 / local_14;
        local_a0 = 208.0 / local_a4;
        local_10 = 840.0 / local_14;
        local_b0 = 226.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 600.0 / local_14;
        local_a0 = 226.0 / local_a4;
        local_10 = 840.0 / local_14;
        local_b0 = 244.0 / local_a4;
    } else if param_4 < 8 {
        local_18 = 600.0 / local_14;
        local_a0 = 244.0 / local_a4;
        local_10 = 840.0 / local_14;
        local_b0 = 262.0 / local_a4;
    } else if 7 < param_4 {
        local_18 = 600.0 / local_14;
        local_a0 = 262.0 / local_a4;
        local_10 = 840.0 / local_14;
        local_b0 = 280.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00480980` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00480980(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (param_3 / 2.0 + -165.0) - ((param_4 * 0x1e) as f32);
    local_ac = param_3 / 30.0 + -15.0 + (param_4 as f32);
    local_a8 = ((local_1c + 330.0) - param_3) + ((param_4 * 0x3c) as f32);
    local_c = ((local_ac + 30.0) - param_3 / 15.0) - ((param_4 << 1) as f32);
    local_18 = 0.0 / local_14;
    local_a0 = 790.0 / local_a4;
    local_10 = 331.0 / local_14;
    local_b0 = 799.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00480ef0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00480ef0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (param_3 / 4.0 + -40.0) - param_5;
    local_ac = (param_3 / 4.0 + -40.0) - param_5;
    local_a8 = param_5 + param_5 + ((local_1c + 80.0) - param_3 / 2.0);
    local_c = param_5 + param_5 + ((local_ac + 80.0) - param_3 / 2.0);
    if param_4 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 81.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 81.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 162.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 81.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 162.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 162.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 243.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 243.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 324.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 324.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 405.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 405.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 486.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 486.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 567.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0x13 {
        local_18 = 567.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 648.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0x15 {
        local_18 = 648.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 729.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0x17 {
        local_18 = 729.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 810.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if param_4 < 0x19 {
        local_18 = 810.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 891.0 / local_14;
        local_b0 = 881.0 / local_a4;
    } else if 0x18 < param_4 {
        local_18 = 891.0 / local_14;
        local_a0 = 800.0 / local_a4;
        local_10 = 972.0 / local_14;
        local_b0 = 881.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_004817a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004817a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = param_3 / 4.0 + -14.0;
    local_ac = param_3 / 4.0 + -12.5;
    local_a8 = (local_1c + 28.0) - param_3 / 2.0;
    local_c = (local_ac + 25.0) - param_3 / 2.0;
    if param_4 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 29.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 29.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 58.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 58.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 87.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 87.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 116.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 116.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 145.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 145.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 174.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 174.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 203.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 203.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 232.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 0x13 {
        local_18 = 232.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 261.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if param_4 < 0x15 {
        local_18 = 261.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 290.0 / local_14;
        local_b0 = 907.0 / local_a4;
    } else if 0x14 < param_4 {
        local_18 = 290.0 / local_14;
        local_a0 = 881.0 / local_a4;
        local_10 = 319.0 / local_14;
        local_b0 = 907.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00481fb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00481fb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 4.0 + -170.0;
    local_b4 = param_3 / 6.0 + -1.5;
    local_b0 = (local_20 + 200.0) - param_3 / 2.0;
    local_10 = (local_b4 + 3.0) - param_3 / 3.0;
    local_1c = 900.0 / local_18;
    local_a8 = 35.0 / local_ac;
    local_14 = 1020.0 / local_18;
    local_b8 = 41.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00482500` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00482500(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = param_3 / 4.0 + -130.0;
    local_ac = param_3 / 6.0 + -68.0;
    local_a8 = (local_1c + 213.0) - param_3 / 2.0;
    local_c = (local_ac + 136.0) - param_3 / 3.0;
    if param_4 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 178.0 / local_14;
        local_b0 = 114.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 178.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 356.0 / local_14;
        local_b0 = 114.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 356.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 534.0 / local_14;
        local_b0 = 114.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 534.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 712.0 / local_14;
        local_b0 = 114.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 712.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 890.0 / local_14;
        local_b0 = 114.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 0.0 / local_14;
        local_a0 = 114.0 / local_a4;
        local_10 = 178.0 / local_14;
        local_b0 = 228.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 178.0 / local_14;
        local_a0 = 114.0 / local_a4;
        local_10 = 356.0 / local_14;
        local_b0 = 228.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 356.0 / local_14;
        local_a0 = 114.0 / local_a4;
        local_10 = 534.0 / local_14;
        local_b0 = 228.0 / local_a4;
    } else if param_4 < 0x13 {
        local_18 = 534.0 / local_14;
        local_a0 = 114.0 / local_a4;
        local_10 = 712.0 / local_14;
        local_b0 = 228.0 / local_a4;
    } else if 0x12 < param_4 {
        local_18 = 712.0 / local_14;
        local_a0 = 114.0 / local_a4;
        local_10 = 890.0 / local_14;
        local_b0 = 228.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00482cc0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00482cc0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = param_3 / 4.0 + -60.0;
    local_ac = param_3 / 4.0 + -120.0;
    local_a8 = (local_1c + 120.0) - param_3 / 2.0;
    local_c = (local_ac + 240.0) - param_3 / 2.0;
    if param_4 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 49.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 4 {
        local_18 = 49.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 98.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 98.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 147.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 6 {
        local_18 = 147.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 196.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 196.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 245.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 8 {
        local_18 = 245.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 294.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 294.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 343.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 10 {
        local_18 = 343.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 392.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 392.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 441.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if 10 < param_4 {
        local_18 = 441.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 490.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00483480` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00483480(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    let mut blend_src = 0;
    let mut blend_dst = 0;
    let mut color = [0.0_f32; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = (param_3 / 4.0 + -(param_5 / 2.0)) - param_5 * 0.5 * (param_4 as f32);
    local_b4 = (param_3 / 4.0 + -(param_5 / 2.0)) - param_5 * 0.5 * (param_4 as f32);
    local_b0 = (param_4 as f32) * param_5 + ((local_20 + param_5) - param_3 / 2.0);
    local_10 = (param_4 as f32) * param_5 + ((local_b4 + param_5) - param_3 / 2.0);
    local_1c = 0.0 / local_18;
    local_a8 = 230.0 / local_ac;
    local_14 = 194.0 / local_18;
    local_b8 = 424.0 / local_ac;
    uvar2 = param_5 as i32;
    uvar2 = uvar2 % 2;
    if uvar2 == 0 {
        blend_src = 5;
        blend_dst = 2;
    } else {
        blend_dst = 4;
        blend_src = 1;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_4 as f32) * 0.055;
    uvar2 = param_5 as i32;
    uvar2 = uvar2 % 2;
    if uvar2 == 0 {
        color = [param_6, param_7, param_8, 1.0 - local_8];
    } else {
        color = [
            param_6 - local_8,
            param_7 - local_8,
            param_8 - local_8,
            1.0 - local_8,
        ];
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color,
        blend: blend_of(blend_src, blend_dst)?,
    })
}

/// Transcrit de `FUN_00483ae0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00483ae0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -param_5 * (param_4 as f32);
    local_ac = -param_5 * (param_4 as f32);
    local_a8 = ((param_4 as f32) + (param_4 as f32)) * param_5 + local_1c;
    local_c = ((param_4 as f32) + (param_4 as f32)) * param_5 + local_ac;
    local_18 = 0.0 / local_14;
    local_a0 = 230.0 / local_a4;
    local_10 = 194.0 / local_14;
    local_b0 = 424.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00484de0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00484de0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -116.0;
    local_ac = (1.0 - param_3 * 0.005) * -2.0;
    local_a8 = (1.0 - param_3 * 0.005) * 122.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 74.0 + local_ac;
    if param_4 < 3 {
        local_18 = 200.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 323.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 323.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 446.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 446.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 569.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 569.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 692.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 692.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 815.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 815.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 938.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 200.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 323.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 323.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 446.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x13 {
        local_18 = 446.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 569.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x15 {
        local_18 = 569.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 692.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x17 {
        local_18 = 692.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 815.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if 0x16 < param_4 {
        local_18 = 815.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 938.0 / local_14;
        local_b0 = 378.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00478c20` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00478c20(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_3 / 100.0 + (param_1 - 111.5);
    local_2c = param_3 / 100.0 + (param_2 - 41.5) + param_3;
    local_28 = (local_1c + 223.0) - param_3 / 50.0;
    local_c = (local_2c + 83.0) - param_3 / 50.0;
    if param_4 < 2 {
        local_18 = 0.0 / local_14;
        local_20 = 0.0 / local_24;
        local_10 = 224.0 / local_14;
        local_30 = 84.0 / local_24;
    } else if param_4 < 4 {
        local_18 = 224.0 / local_14;
        local_20 = 0.0 / local_24;
        local_10 = 448.0 / local_14;
        local_30 = 84.0 / local_24;
    } else if param_4 < 6 {
        local_18 = 448.0 / local_14;
        local_20 = 0.0 / local_24;
        local_10 = 672.0 / local_14;
        local_30 = 84.0 / local_24;
    } else if param_4 < 8 {
        local_18 = 672.0 / local_14;
        local_20 = 0.0 / local_24;
        local_10 = 896.0 / local_14;
        local_30 = 84.0 / local_24;
    } else if 7 < param_4 {
        local_18 = 0.0 / local_14;
        local_20 = 84.0 / local_24;
        local_10 = 224.0 / local_14;
        local_30 = 168.0 / local_24;
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    if param_5 == 0 {
        uv = [
            [local_10, local_20],
            [local_18, local_20],
            [local_10, local_30],
            [local_18, local_30],
        ];
    } else {
        uv = [
            [local_18, local_20],
            [local_10, local_20],
            [local_18, local_30],
            [local_10, local_30],
        ];
    }
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [0.8, 0.4, 0.2, 0.7],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_004791a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004791a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = param_3 / 100.0 + -85.0;
    local_ac = param_3 / 100.0 + -85.0;
    local_a8 = (local_1c + 170.0) - param_3 / 50.0;
    local_c = (local_ac + 170.0) - param_3 / 50.0;
    if param_4 < 3 {
        local_18 = 230.0 / local_14;
        local_a0 = 90.0 / local_a4;
        local_10 = 330.0 / local_14;
        local_b0 = 190.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 330.0 / local_14;
        local_a0 = 90.0 / local_a4;
        local_10 = 430.0 / local_14;
        local_b0 = 190.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 430.0 / local_14;
        local_a0 = 90.0 / local_a4;
        local_10 = 530.0 / local_14;
        local_b0 = 190.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 530.0 / local_14;
        local_a0 = 90.0 / local_a4;
        local_10 = 630.0 / local_14;
        local_b0 = 190.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 630.0 / local_14;
        local_a0 = 90.0 / local_a4;
        local_10 = 730.0 / local_14;
        local_b0 = 190.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 730.0 / local_14;
        local_a0 = 90.0 / local_a4;
        local_10 = 830.0 / local_14;
        local_b0 = 190.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 830.0 / local_14;
        local_a0 = 90.0 / local_a4;
        local_10 = 930.0 / local_14;
        local_b0 = 190.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 0.0 / local_14;
        local_a0 = 190.0 / local_a4;
        local_10 = 100.0 / local_14;
        local_b0 = 290.0 / local_a4;
    } else if param_4 < 0x13 {
        local_18 = 100.0 / local_14;
        local_a0 = 190.0 / local_a4;
        local_10 = 200.0 / local_14;
        local_b0 = 290.0 / local_a4;
    } else if param_4 < 0x15 {
        local_18 = 200.0 / local_14;
        local_a0 = 190.0 / local_a4;
        local_10 = 300.0 / local_14;
        local_b0 = 290.0 / local_a4;
    } else if 0x14 < param_4 {
        local_18 = 300.0 / local_14;
        local_a0 = 190.0 / local_a4;
        local_10 = 400.0 / local_14;
        local_b0 = 290.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [0.0, 0.6, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_004799b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004799b0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = (1.0 - param_3 * 0.005) * -220.0;
    local_b4 = (1.0 - param_3 * 0.005) * -16.0;
    local_b0 = (1.0 - param_3 * 0.005) * 238.0 + local_20;
    local_10 = (1.0 - param_3 * 0.005) * 32.0 + local_b4;
    local_1c = 400.0 / local_18;
    local_a8 = 190.0 / local_ac;
    local_14 = 510.0 / local_18;
    local_b8 = 210.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    if uvar4 == 0 {
        uv = [
            [local_1c, local_a8],
            [local_14, local_a8],
            [local_1c, local_b8],
            [local_14, local_b8],
        ];
    } else {
        uv = [
            [local_1c, local_b8],
            [local_14, local_b8],
            [local_1c, local_a8],
            [local_14, local_a8],
        ];
    }
    uvar2 = i32::from(rng.next_u15());
    local_8 = ((uvar2 % 5) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [1.0, 0.8, 0.3, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00485d90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00485d90(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = param_3 / 4.0 + -48.0;
    local_ac = param_3 / 4.0 + -48.0;
    local_a8 = (local_1c + 96.0) - param_3 / 2.0;
    local_c = (local_ac + 96.0) - param_3 / 2.0;
    if param_4 < 3 {
        local_18 = 200.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 297.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 297.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 394.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 394.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 491.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 491.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 588.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 588.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 685.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 685.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 782.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 782.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 879.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 879.0 / local_14;
        local_a0 = 380.0 / local_a4;
        local_10 = 976.0 / local_14;
        local_b0 = 477.0 / local_a4;
    } else if param_4 < 0x13 {
        local_18 = 0.0 / local_14;
        local_a0 = 430.0 / local_a4;
        local_10 = 97.0 / local_14;
        local_b0 = 527.0 / local_a4;
    } else if 0x12 < param_4 {
        local_18 = 97.0 / local_14;
        local_a0 = 430.0 / local_a4;
        local_10 = 194.0 / local_14;
        local_b0 = 527.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00486550` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00486550(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -41.0;
    local_ac = -42.5;
    local_a8 = 82.0 + -41.0;
    local_c = 85.0 + -42.5;
    local_18 = 941.0 / local_14;
    local_a0 = 695.0 / local_a4;
    local_10 = 1024.0 / local_14;
    local_b0 = 781.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00487b70` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00487b70(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut dat_008fe9e4: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    uvar2 = i32::from(rng.next_u15());
    local_1c = (1.0 - param_3 * 0.005) * ((((uvar2 % 6) as f32) + -165.0) - 3.0);
    uvar2 = i32::from(rng.next_u15());
    local_ac = (1.0 - param_3 * 0.005) * ((((uvar2 % 6) as f32) + -32.0) - 3.0);
    uvar2 = i32::from(rng.next_u15());
    local_a8 = (1.0 - param_3 * 0.005) * ((((uvar2 % 6) as f32) + 200.0) - 3.0) + local_1c;
    uvar2 = i32::from(rng.next_u15());
    local_c = (1.0 - param_3 * 0.005) * ((((uvar2 % 6) as f32) + 64.0) - 3.0) + local_ac;
    local_18 = 770.0 / local_14;
    local_a0 = 300.0 / local_a4;
    local_10 = 859.0 / local_14;
    local_b0 = 336.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    uvar2 = i32::from(rng.next_u15());
    dat_008fe9e4 = ((uvar2 % 5) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00489510` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00489510(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -86.0;
    local_ac = (1.0 - param_3 * 0.005) * -28.0;
    local_a8 = (1.0 - param_3 * 0.005) * 113.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 55.0 + local_ac;
    local_18 = 900.0 / local_14;
    local_a0 = 250.0 / local_a4;
    local_10 = 1014.0 / local_14;
    local_b0 = 306.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    if uvar4 == 0 {
        uv = [
            [local_18, local_a0],
            [local_10, local_a0],
            [local_18, local_b0],
            [local_10, local_b0],
        ];
    } else {
        uv = [
            [local_18, local_b0],
            [local_10, local_b0],
            [local_18, local_a0],
            [local_10, local_a0],
        ];
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Inverse,
    })
}

/// Transcrit de `FUN_0048aca0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048aca0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -36.5;
    local_ac = (1.0 - param_3 * 0.005) * -36.5;
    local_a8 = (1.0 - param_3 * 0.005) * 73.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 73.0 + local_ac;
    local_18 = 0.0 / local_14;
    local_a0 = 320.0 / local_a4;
    local_10 = 74.0 / local_14;
    local_b0 = 394.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_004927c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004927c0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -86.0;
    local_ac = (1.0 - param_3 * 0.005) * -28.0;
    local_a8 = (1.0 - param_3 * 0.005) * 113.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 55.0 + local_ac;
    local_18 = 900.0 / local_14;
    local_a0 = 250.0 / local_a4;
    local_10 = 1014.0 / local_14;
    local_b0 = 306.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    if uvar4 == 0 {
        uv = [
            [local_18, local_a0],
            [local_10, local_a0],
            [local_18, local_b0],
            [local_10, local_b0],
        ];
    } else {
        uv = [
            [local_18, local_b0],
            [local_10, local_b0],
            [local_18, local_a0],
            [local_10, local_a0],
        ];
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_00874c50` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00874c50(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -1000.0;
    local_ac = -26.0;
    local_a8 = 1000.0 + -1000.0;
    local_c = 52.0 + -26.0;
    local_18 = 766.0 / local_14;
    local_a0 = 465.0 / local_a4;
    local_10 = 954.0 / local_14;
    local_b0 = 492.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00875160` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00875160(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -320.0;
    local_ac = -240.0;
    local_a8 = 640.0 + -320.0;
    local_c = 480.0 + -240.0;
    local_18 = 1023.0;
    local_10 = 702.0;
    if param_3 == 0.0 {
        local_18 = 703.0;
        local_10 = 1024.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_a0 = 783.0 / local_a4;
    local_b0 = 1024.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_008746e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008746e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -94.5;
    local_ac = -35.0;
    local_a8 = 189.0 + -94.5;
    local_c = 70.0 + -35.0;
    if (param_3 == 0.0) || {
        local_18 = 519.0;
        local_10 = 709.0;
        param_3 == 2.0
    } {
        local_18 = 329.0;
        local_10 = 519.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_a0 = 477.0 / local_a4;
    local_b0 = 548.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008737b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008737b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -33.0;
    local_ac = -19.5;
    local_a8 = 66.0 + -33.0;
    local_c = 39.0 + -19.5;
    local_18 = 412.0 / local_14;
    local_a0 = 173.0 / local_a4;
    local_10 = 479.0 / local_14;
    local_b0 = 213.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008741d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008741d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -117.5;
    local_ac = -40.0;
    local_a8 = 235.0 + -117.5;
    local_c = 80.0 + -40.0;
    local_18 = 766.0 / local_14;
    local_a0 = 384.0 / local_a4;
    local_10 = 1002.0 / local_14;
    local_b0 = 465.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008732a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008732a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -67.0;
    local_ac = -23.5;
    local_a8 = 132.0 + -67.0;
    local_c = 47.0 + -23.5;
    local_18 = 412.0 / local_14;
    local_a0 = 213.0 / local_a4;
    local_10 = 547.0 / local_14;
    local_b0 = 261.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00873cc0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00873cc0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -164.0;
    local_ac = -45.5;
    local_a8 = 328.0 + -164.0;
    local_c = 91.0 + -45.5;
    local_18 = 0.0 / local_14;
    local_a0 = 444.0 / local_a4;
    local_10 = 329.0 / local_14;
    local_b0 = 536.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008722b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008722b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    if param_4 < 10 {
        local_1c = ((10 - param_4) as f32) * -184.5;
        local_ac = (param_4 as f32) * 0.1 * -55.0;
        local_a8 = ((10 - param_4) as f32) * 369.0 + local_1c;
        local_c = (param_4 as f32) * 0.1 * 110.0 + local_ac;
    } else {
        local_1c = -184.5;
        local_ac = -55.0;
        local_a8 = 369.0 + -184.5;
        local_c = 110.0 + -55.0;
    }
    local_18 = 0.0 / local_14;
    local_a0 = 333.0 / local_a4;
    local_10 = 370.0 / local_14;
    local_b0 = 444.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0086fd70` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0086fd70(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -63.5 - param_5 * 0.5;
    local_ac = -38.0 - param_5 * 0.5;
    local_a8 = local_1c + 127.0 + param_5;
    local_c = local_ac + 76.0 + param_5;
    if param_3 == 0.0 {
        local_18 = 0.0 / local_14;
        local_10 = 128.0 / local_14;
    } else if param_3 == 1.0 {
        local_18 = 128.0 / local_14;
        local_10 = 256.0 / local_14;
    } else {
        local_18 = 256.0 / local_14;
        local_10 = 384.0 / local_14;
    }
    local_a0 = 0.0 / local_a4;
    local_b0 = 77.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00870340` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00870340(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -184.5;
    local_ac = -39.0;
    local_a8 = 369.0 + -184.5;
    local_c = 78.0 + -39.0;
    local_18 = 384.0 / local_14;
    local_a0 = 0.0 / local_a4;
    local_10 = 754.0 / local_14;
    local_b0 = 79.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00870850` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00870850(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -38.0;
    local_ac = -46.0;
    local_a8 = 76.0 + -38.0;
    local_c = 92.0 + -46.0;
    local_18 = 831.0;
    local_10 = 908.0;
    if param_3 == 0.0 {
        local_18 = 754.0;
        local_10 = 831.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_a0 = 0.0 / local_a4;
    local_b0 = 93.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00870db0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00870db0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -105.5;
    local_ac = -40.0;
    local_a8 = 211.0 + -105.5;
    local_c = 80.0 + -40.0;
    local_18 = 0.0 / local_14;
    local_a0 = 77.0 / local_a4;
    local_10 = 212.0 / local_14;
    local_b0 = 158.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008712c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008712c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -159.5;
    local_ac = -46.5;
    local_a8 = 319.0 + -159.5;
    local_c = 93.0 + -46.5;
    local_18 = 212.0 / local_14;
    local_a0 = 79.0 / local_a4;
    local_10 = 532.0 / local_14;
    local_b0 = 173.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008717d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008717d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    if param_4 < 0x37 {
        local_1c = -205.5;
        local_ac = -79.5;
        local_a8 = 411.0 + -205.5;
        local_c = 159.0 + -79.5;
    } else {
        local_1c = -205.5 - (((param_4 + -0x37) * 0x50) as f32);
        local_ac = (((param_4 + -0x37) * 0x10) as f32) + -79.5;
        local_a8 = local_1c + 411.0 + (((param_4 + -0x37) * 0xa0) as f32);
        local_c = (local_ac + 159.0) - (((param_4 + -0x37) * 0x20) as f32);
    }
    local_18 = 0.0 / local_14;
    local_a0 = 173.0 / local_a4;
    local_10 = 412.0 / local_14;
    local_b0 = 333.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00871d80` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00871d80(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -216.5 - param_5 * 0.5;
    local_ac = -56.0 - param_5 * 0.5;
    local_a8 = local_1c + 433.0 + param_5;
    local_c = local_ac + 112.0 + param_5;
    local_18 = 532.0 / local_14;
    local_a0 = 93.0 / local_a4;
    local_10 = 966.0 / local_14;
    local_b0 = 206.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00872840` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00872840(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -270.5 - param_5;
    local_ac = -54.5 - param_5;
    local_a8 = param_5 + param_5 + local_1c + 541.0;
    local_c = param_5 + param_5 + local_ac + 109.0;
    local_18 = 412.0 / local_14;
    local_a0 = 274.0 / local_a4;
    local_10 = 954.0 / local_14;
    local_b0 = 384.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00872d70` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00872d70(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -197.5 - param_5 * 0.5;
    local_ac = -46.0 - param_5 * 0.5;
    local_a8 = local_1c + 395.0 + param_5;
    local_c = local_ac + 92.0 + param_5;
    local_18 = 370.0 / local_14;
    local_a0 = 384.0 / local_a4;
    local_10 = 766.0 / local_14;
    local_b0 = 477.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00875a90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00875a90(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    if param_4 < 10 {
        local_1c = (param_4 as f32) * 0.1 * -211.5;
        local_ac = ((10 - param_4) as f32) * -65.0;
        local_a8 = (param_4 as f32) * 0.1 * 423.0 + local_1c;
        local_c = ((10 - param_4) as f32) * 130.0 + local_ac;
    } else {
        local_1c = -211.5;
        local_ac = -65.0;
        local_a8 = 423.0 + -211.5;
        local_c = 130.0 + -65.0;
    }
    local_18 = 0.0 / local_14;
    local_a0 = 548.0 / local_a4;
    local_10 = 424.0 / local_14;
    local_b0 = 679.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008765b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008765b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    if param_4 < 6 {
        local_1c = ((6 - param_4) as f32) * -89.0;
        local_ac = ((6 - param_4) as f32) * -44.0;
        local_a8 = ((6 - param_4) as f32) * 178.0 + local_1c;
        local_c = ((6 - param_4) as f32) * 88.0 + local_ac;
    } else {
        local_1c = -89.0;
        local_ac = -44.0;
        local_a8 = 178.0 + -89.0;
        local_c = 88.0 + -44.0;
    }
    local_18 = 424.0 / local_14;
    local_a0 = 548.0 / local_a4;
    local_10 = 603.0 / local_14;
    local_b0 = 637.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00876020` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00876020(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    if param_4 < 10 {
        local_1c = ((10 - param_4) as f32) * -74.0;
        local_ac = (param_4 as f32) * 0.1 * -48.5;
        local_a8 = ((10 - param_4) as f32) * 148.0 + local_1c;
        local_c = (param_4 as f32) * 0.1 * 97.0 + local_ac;
    } else {
        local_1c = -74.0;
        local_ac = -48.5;
        local_a8 = 148.0 + -74.0;
        local_c = 97.0 + -48.5;
    }
    local_18 = 603.0 / local_14;
    local_a0 = 548.0 / local_a4;
    local_10 = 752.0 / local_14;
    local_b0 = 646.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00876b50` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00876b50(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    if param_4 < 0xb {
        local_1c = -103.8;
        local_ac = -74.4;
        local_a8 = 208.20001 + -103.8;
        local_c = 149.40001 + -74.4;
    } else {
        local_1c = -121.1 - (((param_4 + -10) * 100) as f32);
        local_ac = (((param_4 + -10) * 0xc) as f32) + -86.799995;
        local_a8 = local_1c + 242.9 + (((param_4 + -10) * 200) as f32);
        local_c = (local_ac + 174.3) - (((param_4 + -10) * 0x18) as f32);
    }
    local_18 = 1665.0 / local_14;
    local_a0 = 220.0 / local_a4;
    local_10 = 2013.0 / local_14;
    local_b0 = 470.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_004956b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004956b0(
    size: impl Fn(u8) -> [f32; 2],
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_20 = 0.0;
    local_30 = 0.0;
    local_2c = 640.0;
    local_10 = 480.0;
    local_1c = 0.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 1.0 / local_18;
    local_34 = 1.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    local_8 = (param_4 as f32) * param_5;
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00484000` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00484000(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -120.0;
    local_ac = -478.0;
    local_a8 = 240.0 + -120.0;
    local_c = 478.0 + -478.0;
    local_b4 = param_4 % 9;
    if local_b4 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 540.0 / local_a4;
        local_10 = 241.0 / local_14;
        local_b0 = 1019.0 / local_a4;
    } else if local_b4 < 6 {
        local_18 = 241.0 / local_14;
        local_a0 = 540.0 / local_a4;
        local_10 = 482.0 / local_14;
        local_b0 = 1019.0 / local_a4;
    } else if 5 < local_b4 {
        local_18 = 482.0 / local_14;
        local_a0 = 540.0 / local_a4;
        local_10 = 723.0 / local_14;
        local_b0 = 1019.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_004845c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004845c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -350.0;
    local_ac = -6.0;
    local_a8 = 366.0 + -350.0;
    local_c = 222.0 + -6.0;
    if param_4 < 3 {
        local_18 = 200.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 323.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 323.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 446.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 446.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 569.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 569.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 692.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 692.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 815.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 815.0 / local_14;
        local_a0 = 230.0 / local_a4;
        local_10 = 938.0 / local_14;
        local_b0 = 304.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 200.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 323.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 323.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 446.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x13 {
        local_18 = 446.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 569.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x15 {
        local_18 = 569.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 692.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if param_4 < 0x17 {
        local_18 = 692.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 815.0 / local_14;
        local_b0 = 378.0 / local_a4;
    } else if 0x16 < param_4 {
        local_18 = 815.0 / local_14;
        local_a0 = 304.0 / local_a4;
        local_10 = 938.0 / local_14;
        local_b0 = 378.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00485640` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00485640(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -232.5;
    local_ac = -235.5;
    local_a8 = 465.0 + -232.5;
    local_c = 471.0 + -235.5;
    if param_4 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 156.0 / local_14;
        local_b0 = 158.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 156.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 312.0 / local_14;
        local_b0 = 158.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 312.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 468.0 / local_14;
        local_b0 = 158.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 468.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 624.0 / local_14;
        local_b0 = 158.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 624.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 780.0 / local_14;
        local_b0 = 158.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 780.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 936.0 / local_14;
        local_b0 = 158.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 0.0 / local_14;
        local_a0 = 158.0 / local_a4;
        local_10 = 156.0 / local_14;
        local_b0 = 316.0 / local_a4;
    } else if param_4 < 0x11 {
        local_18 = 156.0 / local_14;
        local_a0 = 158.0 / local_a4;
        local_10 = 312.0 / local_14;
        local_b0 = 316.0 / local_a4;
    } else if 0x10 < param_4 {
        local_18 = 312.0 / local_14;
        local_a0 = 158.0 / local_a4;
        local_10 = 468.0 / local_14;
        local_b0 = 316.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0047e010` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0047e010(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: f32,
    param_5: i32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = param_3 / 4.0 + -40.0;
    local_b4 = -3.0;
    local_b0 = (local_20 + 280.0) - param_3 / 2.0;
    local_10 = 6.0 + -3.0;
    local_1c = 900.0 / local_18;
    local_a8 = 35.0 / local_ac;
    local_14 = 1020.0 / local_18;
    local_b8 = 41.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = (param_5 as f32) * 0.05;
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [
            param_6 - local_8,
            param_7 - local_8,
            param_8 - local_8,
            1.0 - local_8,
        ],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00524560` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00524560(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -184.5;
    local_b4 = -290.5;
    local_b0 = 369.0 + -184.5;
    local_10 = 581.0 + -290.5;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 370.0 / local_18;
    local_b8 = 582.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0052efe0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0052efe0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -184.5;
    local_b4 = -290.5;
    local_b0 = 369.0 + -184.5;
    local_10 = 581.0 + -290.5;
    local_1c = -1.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 369.0 / local_18;
    local_b8 = 582.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_004682e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004682e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: i32 = 0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_ac = sheet_h;
    local_bc = param_4 % 0x24;
    local_1c = local_bc / 3;
    local_20 = param_3 / 4.0 + -31.5;
    local_b4 = param_3 / 4.0 + -26.0;
    local_b0 = (local_20 + 63.0) - param_3 / 2.0;
    local_c = (local_b4 + 52.0) - param_3 / 2.0;
    local_18 = ((local_1c as f32) * 64.0 + 0.0) / local_14;
    local_a8 = 0.0 / local_ac;
    local_10 = ((local_1c as f32) * 64.0 + 64.0) / local_14;
    local_b8 = 53.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_18, local_a8],
        [local_10, local_a8],
        [local_18, local_b8],
        [local_10, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00468850` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00468850(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: i32 = 0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_ac = sheet_h;
    local_bc = param_4 % 0x24;
    local_1c = local_bc / 3;
    local_20 = param_3 / 4.0 + -20.5;
    local_b4 = param_3 / 4.0 + -26.0;
    local_b0 = (local_20 + 41.0) - param_3 / 2.0;
    local_c = (local_b4 + 52.0) - param_3 / 2.0;
    local_18 = ((local_1c as f32) * 42.0 + 0.0) / local_14;
    local_a8 = 53.0 / local_ac;
    local_10 = ((local_1c as f32) * 42.0 + 42.0) / local_14;
    local_b8 = 106.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_18, local_a8],
        [local_10, local_a8],
        [local_18, local_b8],
        [local_10, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00468dc0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00468dc0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: i32 = 0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_ac = sheet_h;
    local_bc = param_4 % 0x24;
    local_1c = local_bc / 3;
    local_20 = param_3 / 4.0 + -21.5;
    local_b4 = param_3 / 4.0 + -23.0;
    local_b0 = (local_20 + 43.0) - param_3 / 2.0;
    local_c = (local_b4 + 46.0) - param_3 / 2.0;
    local_18 = ((local_1c as f32) * 44.0 + 0.0) / local_14;
    local_a8 = 106.0 / local_ac;
    local_10 = ((local_1c as f32) * 44.0 + 44.0) / local_14;
    local_b8 = 153.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_18, local_a8],
        [local_10, local_a8],
        [local_18, local_b8],
        [local_10, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00469330` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00469330(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: i32 = 0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_ac = sheet_h;
    local_bc = param_4 % 0x24;
    local_1c = local_bc / 3;
    local_20 = param_3 / 4.0 + -17.0;
    local_b4 = param_3 / 4.0 + -11.5;
    local_b0 = (local_20 + 34.0) - param_3 / 2.0;
    local_c = (local_b4 + 23.0) - param_3 / 2.0;
    local_18 = ((local_1c as f32) * 35.0 + 0.0) / local_14;
    local_a8 = 153.0 / local_ac;
    local_10 = ((local_1c as f32) * 35.0 + 35.0) / local_14;
    local_b8 = 177.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_18, local_a8],
        [local_10, local_a8],
        [local_18, local_b8],
        [local_10, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_004698a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004698a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: i32 = 0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_ac = sheet_h;
    local_bc = param_4 % 0x18;
    local_1c = local_bc / 3;
    local_20 = param_3 / 4.0 + -18.5;
    local_b4 = param_3 / 4.0 + -17.5;
    local_b0 = (local_20 + 37.0) - param_3 / 2.0;
    local_c = (local_b4 + 35.0) - param_3 / 2.0;
    local_18 = ((local_1c as f32) * 38.0 + 0.0) / local_14;
    local_a8 = 177.0 / local_ac;
    local_10 = ((local_1c as f32) * 38.0 + 38.0) / local_14;
    local_b8 = 213.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_18, local_a8],
        [local_10, local_a8],
        [local_18, local_b8],
        [local_10, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00469e10` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00469e10(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: i32 = 0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_ac = sheet_h;
    local_bc = param_4 % 0x24;
    local_1c = local_bc / 3;
    local_20 = param_3 / 4.0 + -11.5;
    local_b4 = param_3 / 4.0 + -12.0;
    local_b0 = (local_20 + 23.0) - param_3 / 2.0;
    local_c = (local_b4 + 24.0) - param_3 / 2.0;
    local_18 = ((local_1c as f32) * 24.0 + 0.0) / local_14;
    local_a8 = 213.0 / local_ac;
    local_10 = ((local_1c as f32) * 24.0 + 24.0) / local_14;
    local_b8 = 238.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_18, local_a8],
        [local_10, local_a8],
        [local_18, local_b8],
        [local_10, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00879300` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00879300(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0;
    local_2c = 0.0;
    local_28 = 640.0 + 0.0;
    local_c = 480.0 + 0.0;
    local_18 = 641.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1282.0 / local_14;
    local_30 = 481.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087a960` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087a960(size: impl Fn(u8) -> [f32; 2], param_1: i32) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008fec98: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 121.0;
    local_2c = 116.0;
    local_28 = 398.0 + 121.0;
    local_c = 226.0 + 116.0;
    dat_008fec98 = param_1 % 0x30;
    if dat_008fec98 < 4 {
        local_18 = 641.0 / local_14;
        local_20 = 592.0 / local_24;
        local_10 = 841.0 / local_14;
        local_30 = 706.0 / local_24;
    } else if dat_008fec98 < 8 {
        local_18 = 841.0 / local_14;
        local_20 = 592.0 / local_24;
        local_10 = 1041.0 / local_14;
        local_30 = 706.0 / local_24;
    } else if dat_008fec98 < 0xc {
        local_18 = 1041.0 / local_14;
        local_20 = 592.0 / local_24;
        local_10 = 1241.0 / local_14;
        local_30 = 706.0 / local_24;
    } else if dat_008fec98 < 0x10 {
        local_18 = 1241.0 / local_14;
        local_20 = 592.0 / local_24;
        local_10 = 1441.0 / local_14;
        local_30 = 706.0 / local_24;
    } else if dat_008fec98 < 0x14 {
        local_18 = 641.0 / local_14;
        local_20 = 706.0 / local_24;
        local_10 = 841.0 / local_14;
        local_30 = 820.0 / local_24;
    } else if dat_008fec98 < 0x18 {
        local_18 = 841.0 / local_14;
        local_20 = 706.0 / local_24;
        local_10 = 1041.0 / local_14;
        local_30 = 820.0 / local_24;
    } else if dat_008fec98 < 0x1c {
        local_18 = 1041.0 / local_14;
        local_20 = 706.0 / local_24;
        local_10 = 1241.0 / local_14;
        local_30 = 820.0 / local_24;
    } else if dat_008fec98 < 0x20 {
        local_18 = 1241.0 / local_14;
        local_20 = 706.0 / local_24;
        local_10 = 1441.0 / local_14;
        local_30 = 820.0 / local_24;
    } else if dat_008fec98 < 0x24 {
        local_18 = 641.0 / local_14;
        local_20 = 820.0 / local_24;
        local_10 = 841.0 / local_14;
        local_30 = 934.0 / local_24;
    } else if dat_008fec98 < 0x28 {
        local_18 = 841.0 / local_14;
        local_20 = 820.0 / local_24;
        local_10 = 1041.0 / local_14;
        local_30 = 934.0 / local_24;
    } else if dat_008fec98 < 0x2c {
        local_18 = 1041.0 / local_14;
        local_20 = 820.0 / local_24;
        local_10 = 1241.0 / local_14;
        local_30 = 934.0 / local_24;
    } else if 0x2b < dat_008fec98 {
        local_18 = 1241.0 / local_14;
        local_20 = 820.0 / local_24;
        local_10 = 1441.0 / local_14;
        local_30 = 934.0 / local_24;
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 0.8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_008809b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008809b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -165.0 + param_1;
    local_2c = -5.0 + param_2;
    local_28 = local_1c + 329.0;
    local_c = local_2c + 10.0;
    local_30 = 966.0;
    local_20 = 977.0;
    if param_3 == 0 {
        local_30 = 978.0;
        local_20 = 967.0;
    }
    local_10 = 330.0 / local_14;
    local_18 = 0.0 / local_14;
    local_20 = local_20 / local_24;
    local_30 = local_30 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [0.25, 0.25, 0.2, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0087a100` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087a100(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -3.0 + param_1;
    local_2c = 0.0;
    local_28 = local_1c + 6.0;
    local_c = 1024.0 + 0.0;
    local_18 = 2041.0;
    local_10 = 2048.0;
    if param_3 == 1 {
        local_18 = 2047.0;
        local_10 = 2040.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_20 = 0.0 - (param_2 as f32) / local_24;
    local_30 = 1025.0 - (param_2 as f32) / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087a510` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087a510(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -4.0 + param_1;
    local_2c = 0.0;
    local_28 = local_1c + 8.0;
    local_c = 1023.0 + 0.0;
    local_18 = 2032.0;
    local_10 = 2041.0;
    if param_3 == 1 {
        local_18 = 2040.0;
        local_10 = 2031.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_20 = ((param_2 * 3) as f32) / local_24 + 0.0;
    local_30 = ((param_2 * 3) as f32) / local_24 + 1024.0;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0087aff0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087aff0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = (-183.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -183.0 + param_1;
    }
    local_10 = 460.0 + 20.0;
    local_2c = local_20 + 366.0;
    local_30 = 20.0;
    local_1c = 0.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 367.0 / local_18;
    local_34 = 461.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087b870` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087b870(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = (-155.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -155.0 + param_1;
    }
    local_10 = 396.0 + 90.0;
    local_2c = local_20 + 310.0;
    local_30 = 90.0;
    local_1c = 734.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 1045.0 / local_18;
    local_34 = 397.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087c0f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087c0f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = (-241.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -241.0 + param_1;
    }
    local_10 = 527.0 + -30.0;
    local_2c = local_20 + 483.0;
    local_30 = -30.0;
    local_1c = 0.0 / local_18;
    local_24 = 461.0 / local_28;
    local_14 = 484.0 / local_18;
    local_34 = 989.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087c970` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087c970(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = (-190.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -190.0 + param_1;
    }
    local_10 = 523.0 + -30.0;
    local_2c = local_20 + 381.0;
    local_30 = -30.0;
    local_1c = 968.0 / local_18;
    local_24 = 461.0 / local_28;
    local_14 = 1350.0 / local_18;
    local_34 = 985.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087d1f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087d1f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = (-128.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -128.0 + param_1;
    }
    local_10 = 385.0 + 98.0;
    local_2c = local_20 + 257.0;
    local_30 = 98.0;
    local_1c = 1356.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 1614.0 / local_18;
    local_34 = 386.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087da70` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087da70(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = (-440.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -440.0 + param_1;
    }
    local_10 = 521.0 + -10.0;
    local_2c = local_20 + 677.0;
    local_30 = -10.0;
    local_1c = 0.0 / local_18;
    local_24 = 989.0 / local_28;
    local_14 = 678.0 / local_18;
    local_34 = 1511.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087e2f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087e2f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x40);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_30 = 70.0;
    local_10 = 418.0 + 70.0;
    if param_2 < 0xf {
        local_20 = (-100.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -100.0 + param_1;
    }
    local_2c = local_20 + 211.0;
    local_1c = 0.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 212.0 / local_18;
    local_34 = 419.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x40,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087eb30` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087eb30(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x40);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_30 = 70.0;
    local_10 = 424.0 + 70.0;
    if param_2 < 0xf {
        local_20 = (-100.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -100.0 + param_1;
    }
    local_2c = local_20 + 219.0;
    local_1c = 424.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 644.0 / local_18;
    local_34 = 425.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x40,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087f370` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087f370(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x40);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_30 = -90.0;
    local_10 = 598.0 + -90.0;
    if param_2 < 0xf {
        local_20 = (-240.0 + param_1) - ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -240.0 + param_1;
    }
    local_2c = local_20 + 462.0;
    local_1c = 0.0 / local_18;
    local_24 = 425.0 / local_28;
    local_14 = 463.0 / local_18;
    local_34 = 1024.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x40,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00879cf0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00879cf0(size: impl Fn(u8) -> [f32; 2], param_1: i32) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    if param_1 < 0x14 {
        local_2c =
            (145.0 - ((param_1 as f32) * 0.2 + (param_1 as f32) * 0.2) * (param_1 as f32)) + 370.0;
        local_c = local_2c + 110.0;
    } else {
        local_2c = 370.0;
        local_c = 110.0 + 370.0;
    }
    local_28 = 640.0 + 0.0;
    local_1c = 0.0;
    local_18 = 641.0 / local_14;
    local_20 = 481.0 / local_24;
    local_10 = 1282.0 / local_14;
    local_30 = 592.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00882060` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00882060(size: impl Fn(u8) -> [f32; 2], param_1: i32) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    if param_1 < 0x14 {
        local_2c =
            (145.0 - ((param_1 as f32) * 0.2 + (param_1 as f32) * 0.2) * (param_1 as f32)) + 383.0;
        local_c = local_2c + 64.0;
    } else {
        local_2c = 383.0;
        local_c = 64.0 + 383.0;
    }
    local_28 = 64.0 + 288.0;
    local_1c = 288.0;
    local_18 = 1441.0 / local_14;
    local_20 = 679.0 / local_24;
    local_10 = 1506.0 / local_14;
    local_30 = 744.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008796d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008796d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: i32,
    param_5: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_ac = sheet_h;
    if param_5 == 0 {
        local_20 = -51.0;
        local_b8 = -46.5;
        local_b0 = 103.0 + -51.0;
        local_c = 94.0 + -46.5;
    } else {
        local_1c = ((param_3 % 0x14) as f32) * 0.01 + 1.0;
        local_20 = -51.0 * local_1c;
        local_b8 = -46.5 * local_1c;
        local_b0 = 103.0 * local_1c + local_20;
        local_c = 94.0 * local_1c + local_b8;
    }
    local_18 = 1441.0 / local_14;
    local_10 = 1545.0 / local_14;
    if param_4 == 0 {
        local_a8 = 744.0 / local_ac;
        local_bc = 839.0 / local_ac;
        if param_5 == 0 {
            local_b4 = (param_3 as f32) * 4.0;
        } else {
            local_b4 = (param_3 as f32) * 8.0;
        }
    } else {
        local_a8 = 839.0 / local_ac;
        local_bc = 934.0 / local_ac;
        if param_5 == 0 {
            local_b4 = (-(param_3 as f32)) * 4.0;
        } else {
            local_b4 = (-(param_3 as f32)) * 8.0;
        }
    }
    let corners = [
        [local_20, local_b8],
        [local_b0, local_b8],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_18, local_a8],
        [local_10, local_a8],
        [local_18, local_bc],
        [local_10, local_bc],
    ];
    let corners = rotate(corners, local_b4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0087fbb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087fbb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_3 < 10 {
        local_30 = -28.0 - ((param_3 << 1) as f32);
        local_10 = local_30 + 48.0;
    } else {
        local_30 = -48.0;
        local_10 = 48.0 + -48.0;
    }
    local_2c = 151.0 + -75.5;
    local_1c = 1573.0 / local_18;
    local_24 = (((param_4 + -1) as f32) * 49.0 + 0.0) / local_28;
    local_14 = 1725.0 / local_18;
    local_34 = (((param_4 + -1) as f32) * 49.0 + 49.0) / local_28;
    local_20 = param_1 + -75.5;
    local_30 = local_30 + param_2;
    local_2c = local_2c + param_1;
    local_10 = local_10 + param_2;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_3 < 10 {
        local_8 = (param_3 as f32) * 0.1;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00880030` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00880030(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    match param_4 {
        1 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -113.0;
                local_10 = local_30 + 93.0;
            } else {
                local_30 = -93.0;
                local_10 = 93.0 + -93.0;
            }
            local_2c = 204.0 + -102.0;
            local_20 = -102.0;
            local_1c = 1827.0 / local_18;
            local_24 = 0.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 94.0 / local_28;
        }
        2 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -106.0;
                local_10 = local_30 + 86.0;
            } else {
                local_30 = -86.0;
                local_10 = 86.0 + -86.0;
            }
            local_2c = 214.0 + -107.0;
            local_20 = -107.0;
            local_1c = 1817.0 / local_18;
            local_24 = 94.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 181.0 / local_28;
        }
        3 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -132.0;
                local_10 = local_30 + 112.0;
            } else {
                local_30 = -112.0;
                local_10 = 112.0 + -112.0;
            }
            local_2c = 182.0 + -91.0;
            local_20 = -91.0;
            local_1c = 1849.0 / local_18;
            local_24 = 181.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 294.0 / local_28;
        }
        4 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -123.0;
                local_10 = local_30 + 103.0;
            } else {
                local_30 = -103.0;
                local_10 = 103.0 + -103.0;
            }
            local_2c = 212.0 + -106.0;
            local_20 = -106.0;
            local_1c = 1819.0 / local_18;
            local_24 = 294.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 398.0 / local_28;
        }
        5 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -72.0;
                local_10 = local_30 + 52.0;
            } else {
                local_30 = -52.0;
                local_10 = 52.0 + -52.0;
            }
            local_2c = 231.0 + -115.5;
            local_20 = -115.5;
            local_1c = 1800.0 / local_18;
            local_24 = 398.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 451.0 / local_28;
        }
        6 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -238.0;
                local_10 = local_30 + 218.0;
            } else {
                local_30 = -218.0;
                local_10 = 218.0 + -218.0;
            }
            local_2c = 176.0 + -88.0;
            local_20 = -88.0;
            local_1c = 1855.0 / local_18;
            local_24 = 451.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 670.0 / local_28;
        }
        7 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -117.0;
                local_10 = local_30 + 97.0;
            } else {
                local_30 = -97.0;
                local_10 = 97.0 + -97.0;
            }
            local_2c = 205.0 + -102.5;
            local_20 = -102.5;
            local_1c = 1826.0 / local_18;
            local_24 = 670.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 768.0 / local_28;
        }
        8 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -105.0;
                local_10 = local_30 + 85.0;
            } else {
                local_30 = -85.0;
                local_10 = 85.0 + -85.0;
            }
            local_2c = 182.0 + -91.0;
            local_20 = -91.0;
            local_1c = 1849.0 / local_18;
            local_24 = 768.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 854.0 / local_28;
        }
        9 => {
            if param_3 < 10 {
                local_30 = ((param_3 << 1) as f32) + -138.0;
                local_10 = local_30 + 118.0;
            } else {
                local_30 = -118.0;
                local_10 = 118.0 + -118.0;
            }
            local_2c = 263.0 + -131.5;
            local_20 = -131.5;
            local_1c = 1768.0 / local_18;
            local_24 = 854.0 / local_28;
            local_14 = 2032.0 / local_18;
            local_34 = 973.0 / local_28;
        }
        _ => return None,
    }
    local_20 = local_20 + param_1;
    local_30 = local_30 + param_2;
    local_2c = local_2c + param_1;
    local_10 = local_10 + param_2;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_3 < 10 {
        local_8 = (param_3 as f32) * 0.1;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00884640` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00884640(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0;
    local_2c = 0.0;
    local_28 = 640.0 + 0.0;
    local_c = 480.0 + 0.0;
    local_18 = 0.0 / local_14;
    local_20 = 543.0 / local_24;
    local_10 = 641.0 / local_14;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3f,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00880dc0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00880dc0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: i32,
    param_5: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    let mut blend_src = 0;
    let mut blend_dst = 0;
    let mut color = [0.0_f32; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    if param_5 == 0 {
        local_1c = -91.0 + param_1;
        local_2c = -57.199997 + param_2;
        local_28 = local_1c + 182.0;
        local_c = local_2c + 113.1;
    } else {
        local_1c = -70.0 + param_1;
        local_2c = -44.0 + param_2;
        local_28 = local_1c + 140.0;
        local_c = local_2c + 87.0;
    }
    local_20 = 934.0 / local_24;
    local_30 = 1022.0 / local_24;
    match param_4 {
        0 | 7 => {
            local_18 = 641.0 / local_14;
            local_10 = 782.0 / local_14;
        }
        1 => {
            local_18 = 782.0 / local_14;
            local_10 = 923.0 / local_14;
        }
        2 => {
            local_18 = 923.0 / local_14;
            local_10 = 1064.0 / local_14;
        }
        3 => {
            local_18 = 1064.0 / local_14;
            local_10 = 1205.0 / local_14;
        }
        4 => {
            local_18 = 1205.0 / local_14;
            local_10 = 1346.0 / local_14;
        }
        5 => {
            local_18 = 1346.0 / local_14;
            local_10 = 1487.0 / local_14;
        }
        _ => {
            local_18 = 1487.0 / local_14;
            local_10 = 1628.0 / local_14;
        }
    }
    blend_src = 5;
    blend_dst = 6;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    if param_5 == 0 {
        color = [1.0, 1.0, 1.0, 1.0];
    } else {
        color = [1.0, 1.0, 1.0, 0.6];
        blend_src = 5;
        blend_dst = 1;
    }
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color,
        blend: blend_of(blend_src, blend_dst)?,
    })
}

/// Transcrit de `FUN_00881bb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00881bb0(size: impl Fn(u8) -> [f32; 2], param_1: i32) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 176.0;
    local_2c = 273.0;
    local_28 = 288.0 + 176.0;
    local_c = 24.0 + 273.0;
    local_18 = 1282.0 / local_14;
    local_10 = 1571.0 / local_14;
    match param_1 {
        0 => {
            local_20 = 0.0 / local_24;
            local_30 = 25.0 / local_24;
        }
        1 => {
            local_20 = 25.0 / local_24;
            local_30 = 50.0 / local_24;
        }
        2 => {
            local_20 = 50.0 / local_24;
            local_30 = 75.0 / local_24;
        }
        3 => {
            local_20 = 75.0 / local_24;
            local_30 = 100.0 / local_24;
        }
        4 => {
            local_20 = 100.0 / local_24;
            local_30 = 125.0 / local_24;
        }
        5 => {
            local_20 = 125.0 / local_24;
            local_30 = 150.0 / local_24;
        }
        _ => {
            local_20 = 150.0 / local_24;
            local_30 = 175.0 / local_24;
        }
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00884a10` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00884a10(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    mut param_1: f32,
    mut param_2: f32,
    param_3: i32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_ac = 0.0;
    if param_4 < 0x15 {
        local_ac = 720.0 - ((param_4 * 0x24) as f32);
    }
    if (0x13 < param_4) && (param_4 < 0x1c) {
        uvar2 = i32::from(rng.next_u15());
        param_1 = (((uvar2 % 0x14) as f32) + param_1) - 10.0;
        uvar2 = i32::from(rng.next_u15());
        param_2 = (((uvar2 % 0x14) as f32) + param_2) - 10.0;
    }
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -280.0 - local_ac;
    local_b0 = -38.0 - local_ac;
    local_a8 = local_1c + 561.0 + local_ac;
    local_c = local_b0 + 38.0 + local_ac;
    match param_3 {
        0 => {
            local_18 = 0.0 / local_14;
            local_a0 = 309.0 / local_a4;
            local_10 = 562.0 / local_14;
            local_b4 = 348.0 / local_a4;
        }
        1 => {
            local_18 = 0.0 / local_14;
            local_a0 = 348.0 / local_a4;
            local_10 = 562.0 / local_14;
            local_b4 = 387.0 / local_a4;
        }
        2 => {
            local_18 = 0.0 / local_14;
            local_a0 = 387.0 / local_a4;
            local_10 = 562.0 / local_14;
            local_b4 = 426.0 / local_a4;
        }
        3 => {
            local_18 = 0.0 / local_14;
            local_a0 = 426.0 / local_a4;
            local_10 = 562.0 / local_14;
            local_b4 = 465.0 / local_a4;
        }
        4 => {
            local_18 = 0.0 / local_14;
            local_a0 = 465.0 / local_a4;
            local_10 = 562.0 / local_14;
            local_b4 = 504.0 / local_a4;
        }
        5 => {
            local_18 = 0.0 / local_14;
            local_a0 = 504.0 / local_a4;
            local_10 = 562.0 / local_14;
            local_b4 = 543.0 / local_a4;
        }
        _ => return None,
    }
    let corners = [
        [local_1c, local_b0],
        [local_a8, local_b0],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b4],
        [local_10, local_b4],
    ];
    let corners = rotate(corners, local_ac * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x3f,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00885140` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00885140(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_ac = 0.0;
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -176.0;
    local_b0 = -29.0;
    local_a8 = 353.0 + -176.0;
    local_c = 29.0 + -29.0;
    local_18 = 641.0 / local_14;
    local_a0 = 0.0 / local_a4;
    local_10 = 995.0 / local_14;
    local_b4 = 30.0 / local_a4;
    let corners = [
        [local_1c, local_b0],
        [local_a8, local_b0],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b4],
        [local_10, local_b4],
    ];
    let corners = rotate(
        corners,
        local_ac * 0.017453292,
        [param_1, (param_2) - (param_3 as f32) * 0.2],
    );
    Some(GameSprite {
        slot: 0x3f,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00882470` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00882470(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0;
    local_2c = 0.0;
    local_28 = 640.0 + 0.0;
    local_c = 480.0 + 0.0;
    local_18 = 1024.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1665.0 / local_14;
    local_30 = 481.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008835d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008835d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -3.0 + param_1;
    local_2c = 0.0;
    local_28 = local_1c + 6.0;
    local_c = 1024.0 + 0.0;
    local_18 = 2041.0;
    local_10 = 2048.0;
    if param_3 == 1 {
        local_18 = 2047.0;
        local_10 = 2040.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_20 = 0.0 - (param_2 as f32) / local_24;
    local_30 = 1025.0 - (param_2 as f32) / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00883060` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00883060(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -600.0 + param_1;
    local_ac = -300.0;
    local_a8 = local_1c + 1200.0;
    local_c = 600.0 + -300.0;
    uvar2 = i32::from(rng.next_u15());
    uvar3 = uvar2 % 2;
    local_18 = 1024.0;
    local_10 = 1267.0;
    if uvar3 == 0 {
        local_18 = 781.0;
        local_10 = 1024.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_a0 = 604.0 / local_a4;
    local_b0 = 707.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_2 * 0.017453292, [320.0, 300.0]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0087b430` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087b430(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = -183.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -183.0 + param_1;
    }
    local_10 = 460.0 + 20.0;
    local_2c = local_20 + 366.0;
    local_30 = 20.0;
    local_1c = 367.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 734.0 / local_18;
    local_34 = 461.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087bcb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087bcb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = -155.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -155.0 + param_1;
    }
    local_10 = 396.0 + 90.0;
    local_2c = local_20 + 310.0;
    local_30 = 90.0;
    local_1c = 1045.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 1356.0 / local_18;
    local_34 = 397.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087c530` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087c530(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = -242.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -242.0 + param_1;
    }
    local_10 = 527.0 + -30.0;
    local_2c = local_20 + 483.0;
    local_30 = -30.0;
    local_1c = 484.0 / local_18;
    local_24 = 461.0 / local_28;
    local_14 = 968.0 / local_18;
    local_34 = 989.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087cdb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087cdb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = -191.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -191.0 + param_1;
    }
    local_10 = 523.0 + -30.0;
    local_2c = local_20 + 381.0;
    local_30 = -30.0;
    local_1c = 1350.0 / local_18;
    local_24 = 461.0 / local_28;
    local_14 = 1732.0 / local_18;
    local_34 = 985.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087d630` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087d630(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = -129.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -129.0 + param_1;
    }
    local_10 = 385.0 + 98.0;
    local_2c = local_20 + 257.0;
    local_30 = 98.0;
    local_1c = 1614.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 1872.0 / local_18;
    local_34 = 386.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087deb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087deb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3e);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_2 < 0xf {
        local_20 = -237.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -237.0 + param_1;
    }
    local_10 = 521.0 + -10.0;
    local_2c = local_20 + 677.0;
    local_30 = -10.0;
    local_1c = 678.0 / local_18;
    local_24 = 989.0 / local_28;
    local_14 = 1356.0 / local_18;
    local_34 = 1511.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x3e,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087e710` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087e710(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x40);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_30 = 70.0;
    local_10 = 418.0 + 70.0;
    if param_2 < 0xf {
        local_20 = -111.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -111.0 + param_1;
    }
    local_2c = local_20 + 211.0;
    local_1c = 212.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 424.0 / local_18;
    local_34 = 419.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x40,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087ef50` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087ef50(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x40);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_30 = 70.0;
    local_10 = 425.0 + 70.0;
    if param_2 < 0xf {
        local_20 = -119.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -119.0 + param_1;
    }
    local_2c = local_20 + 219.0;
    local_1c = 644.0 / local_18;
    local_24 = 0.0 / local_28;
    local_14 = 864.0 / local_18;
    local_34 = 425.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x40,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0087f790` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0087f790(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x40);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_30 = -90.0;
    local_10 = 598.0 + -90.0;
    if param_2 < 0xf {
        local_20 = -222.0 + param_1 + ((param_2 * -0x14 + 0x118) as f32);
    } else {
        local_20 = -222.0 + param_1;
    }
    local_2c = local_20 + 462.0;
    local_1c = 463.0 / local_18;
    local_24 = 425.0 / local_28;
    local_14 = 926.0 / local_18;
    local_34 = 1024.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    if param_2 < 0xf {
        local_8 = (param_2 as f32) * 0.07;
    } else {
        local_8 = 1.0;
    }
    Some(GameSprite {
        slot: 0x40,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00882840` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00882840(size: impl Fn(u8) -> [f32; 2], rng: &Rng) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut fvar2: f32 = 0.0;
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    uvar3 = i32::from(rng.next_u15());
    local_1c = 186.0 - ((uvar3 % 0x1e) as f32);
    uvar3 = i32::from(rng.next_u15());
    local_2c = 230.0 - ((uvar3 % 0x1e) as f32);
    fvar2 = local_1c + 267.0;
    uvar3 = i32::from(rng.next_u15());
    local_28 = ((uvar3 % 0x1e) as f32) + fvar2;
    fvar2 = local_2c + 106.0;
    uvar3 = i32::from(rng.next_u15());
    local_c = ((uvar3 % 0x1e) as f32) + fvar2;
    local_18 = 1024.0 / local_14;
    local_20 = 481.0 / local_24;
    local_10 = 1248.0 / local_14;
    local_30 = 571.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00882c90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00882c90(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 28.0;
    local_2c = 420.0;
    local_28 = 584.0 + 28.0;
    local_c = 32.0 + 420.0;
    local_18 = 781.0 / local_14;
    local_20 = 571.0 / local_24;
    local_10 = 1366.0 / local_14;
    local_30 = 604.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_008839e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008839e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: i32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_2c = 0.0;
    local_c = 480.0 + 0.0;
    local_20 = 962.0 / local_24;
    local_30 = 966.0 / local_24;
    if param_2 == 0 {
        local_1c = ((param_1 * 0x14) as f32) + -640.0;
        local_18 = 320.0;
        local_10 = -1.0;
    } else {
        local_1c = 640.0 - ((param_1 * 0x14) as f32);
        local_18 = 0.0;
        local_10 = 321.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_28 = local_1c + 640.0;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00878240` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00878240(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0;
    local_2c = 0.0;
    local_28 = 640.0 + 0.0;
    local_c = 480.0 + 0.0;
    local_18 = 1400.0 / local_14;
    local_20 = 543.0 / local_24;
    local_10 = 2041.0 / local_14;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 0.8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00878610` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00878610(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 235.0;
    local_ac = 50.0;
    local_a8 = 170.0 + 235.0;
    local_c = 39.0 + 50.0;
    local_18 = 382.0 / local_14;
    local_a0 = 930.0 / local_a4;
    local_10 = 553.0 / local_14;
    local_b0 = 970.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, 0.0, [0.0, 0.0]);
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_008841d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008841d0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_20 = 73.0;
    local_2c = 486.0 + 73.0;
    local_24 = 754.0 / local_28;
    local_34 = 782.0 / local_28;
    if param_1 == 0 {
        local_30 = 143.0;
        local_10 = 54.0 + 143.0;
        local_1c = 668.0 / local_18;
        local_14 = 912.0 / local_18;
    } else if param_1 == 1 {
        local_30 = 206.0;
        local_10 = 54.0 + 206.0;
        local_1c = 912.0 / local_18;
        local_14 = 1156.0 / local_18;
    } else {
        local_30 = 271.0;
        local_10 = 54.0 + 271.0;
        local_1c = 1156.0 / local_18;
        local_14 = 1400.0 / local_18;
    }
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    if uvar4 == 0 {
        local_8 = 1.0;
    } else {
        local_8 = 0.8;
    }
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00883e00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00883e00(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0;
    local_2c = 0.0;
    local_28 = 640.0 + 0.0;
    local_c = 480.0 + 0.0;
    local_18 = 1400.0 / local_14;
    local_20 = 543.0 / local_24;
    local_10 = 2041.0 / local_14;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00885a90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00885a90(size: impl Fn(u8) -> [f32; 2], param_1: i32) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0;
    local_2c = 0.0;
    local_28 = 641.0 + 0.0;
    local_c = 480.0 + 0.0;
    local_20 = 543.0;
    local_18 = 641.0;
    local_10 = 651.0;
    if param_1 == 0 {
        local_20 = 783.0;
        local_18 = 652.0;
        local_10 = 973.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_20 = local_20 / local_24;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3f,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00885670` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00885670(
    size: impl Fn(u8) -> [f32; 2],
    param_1: i32,
    param_2: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_2c = 0.0;
    local_c = 480.0 + 0.0;
    local_20 = 962.0 / local_24;
    local_30 = 966.0 / local_24;
    if param_2 == 0 {
        local_1c = -1.0 - ((param_1 * 0x14) as f32);
        local_28 = local_1c + 640.0;
        local_18 = 320.0;
        local_10 = -1.0;
    } else {
        local_1c = ((param_1 * 0x14) as f32) + 0.0;
        local_28 = local_1c + 641.0;
        local_18 = 0.0;
        local_10 = 321.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00885e90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00885e90(
    size: impl Fn(u8) -> [f32; 2],
    param_1: i32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_38: i32 = 0;
    let mut local_3c: i32 = 0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    let mut blend_src = 0;
    let mut blend_dst = 0;
    let mut color = [0.0_f32; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    if param_1 < 0x37 {
        local_38 = param_1 / 0x1d;
        local_3c = param_1 % 0x1d;
        local_20 = -237.0;
        local_30 = -16.0;
        local_2c = 473.0 + -237.0;
        local_10 = 33.0 + -16.0;
        local_1c = (((local_38 * 0x1da) as f32) + 1100.0) / local_18;
        local_24 = (((local_3c * 0x22) as f32) + 0.0) / local_28;
        local_14 = (((local_38 * 0x1da) as f32) + 1574.0) / local_18;
        local_34 = (((local_3c * 0x22) as f32) + 34.0) / local_28;
    } else if param_1 == 0x37 {
        local_20 = -251.0;
        local_30 = -34.0;
        local_2c = 502.0 + -251.0;
        local_10 = 68.0 + -34.0;
        local_1c = 321.0 / local_18;
        local_24 = 99.0 / local_28;
        local_14 = 824.0 / local_18;
        local_34 = 168.0 / local_28;
    } else if param_1 == 0x38 {
        local_20 = -118.0;
        local_30 = -54.0;
        local_2c = 236.0 + -118.0;
        local_10 = 107.0 + -54.0;
        local_1c = 321.0 / local_18;
        local_24 = 168.0 / local_28;
        local_14 = 557.0 / local_18;
        local_34 = 276.0 / local_28;
    }
    blend_src = 5;
    blend_dst = 6;
    let corners = [
        [local_20 + param_2, local_30 + param_3],
        [local_2c + param_2, local_30 + param_3],
        [local_20 + param_2, local_10 + param_3],
        [local_2c + param_2, local_10 + param_3],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    local_8 = 0.0;
    if param_3 <= 360.0 {
        if 120.0 <= param_3 {
            color = [1.0 - 0.0, 1.0 - 0.0, 1.0 - 0.0, 1.0 - 0.0];
        } else {
            local_8 = param_3 / 120.0;
            color = [local_8, local_8, local_8, local_8];
        }
    } else {
        local_8 = (param_3 - 360.0) / 120.0;
        color = [1.0 - local_8, 1.0 - local_8, 1.0 - local_8, 1.0 - local_8];
    }
    Some(GameSprite {
        slot: 0x3f,
        corners,
        uv,
        color,
        blend: blend_of(blend_src, blend_dst)?,
    })
}

/// Transcrit de `FUN_008817e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008817e0(size: impl Fn(u8) -> [f32; 2]) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 223.0;
    local_2c = 115.0;
    local_28 = 193.0 + 223.0;
    local_c = 31.0 + 115.0;
    local_18 = 0.0 / local_14;
    local_20 = 978.0 / local_24;
    local_10 = 194.0 / local_14;
    local_30 = 1010.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00881350` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00881350(size: impl Fn(u8) -> [f32; 2], param_1: i32) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x3d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_20 = (((param_1 % 0x15) as f32) * 0.02 + 1.0) * -24.0 + 320.0;
    local_30 = (((param_1 % 0x15) as f32) * 0.02 + 1.0) * -88.0 + 250.0;
    local_2c = (((param_1 % 0x15) as f32) * 0.02 + 1.0) * 48.0 + local_20;
    local_10 = (((param_1 % 0x15) as f32) * 0.02 + 1.0) * 176.0 + local_30;
    local_1c = 1545.0 / local_18;
    local_24 = 757.0 / local_28;
    local_14 = 1594.0 / local_18;
    local_34 = 934.0 / local_28;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    local_8 = ((param_1 % 0x15) as f32) * 0.05;
    Some(GameSprite {
        slot: 0x3d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00843480` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00843480(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -141.0 + param_1;
    local_2c = -497.0 + param_3;
    local_28 = local_1c + 922.0;
    local_c = local_2c + 1023.0;
    local_18 = 0.0;
    local_20 = 0.0;
    local_10 = 923.0 / local_14;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00843850` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00843850(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 73.0 + param_1;
    local_2c = -47.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 494.0;
    local_c = local_2c + 61.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1418.0 / local_14;
    local_30 = 62.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00843c30` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00843c30(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
    param_9: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 73.0 + param_1;
    local_2c = -44.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 494.0;
    local_c = local_2c + 61.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1418.0 / local_14;
    local_30 = 62.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, param_9],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00844010` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00844010(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 13.0) + param_1 + param_4;
    local_2c = ((param_7 as f32) + param_3) - 14.0;
    local_28 = local_1c + 26.0;
    local_c = local_2c + 244.0;
    local_18 = 1259.0 / local_14;
    local_20 = 62.0 / local_24;
    local_10 = 1286.0 / local_14;
    local_30 = 307.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008443f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008443f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 40.0 + param_1;
    local_2c = -20.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 526.0;
    local_c = local_2c + 79.0;
    local_18 = 1418.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1945.0 / local_14;
    local_30 = 80.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_008447d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008447d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 40.0 + param_1;
    local_2c = -18.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 526.0;
    local_c = local_2c + 79.0;
    local_18 = 1418.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1945.0 / local_14;
    local_30 = 80.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00844bb0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00844bb0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 43.0) + param_1 + param_4;
    local_2c = (param_7 as f32) + param_3;
    local_28 = local_1c + 43.0;
    local_c = local_2c + 277.0;
    local_18 = 1286.0 / local_14;
    local_20 = 62.0 / local_24;
    local_10 = 1330.0 / local_14;
    local_30 = 340.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00844f90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00844f90(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 571.0 + param_1 + param_4;
    local_2c = 96.0 + param_3;
    local_28 = local_1c + 335.0;
    local_c = local_2c + 321.0;
    local_10 = 922.0 / local_14;
    local_20 = 62.0 / local_24;
    local_18 = 1258.0 / local_14;
    local_30 = 384.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00845370` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00845370(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -267.0 + param_1 + param_4;
    local_2c = 96.0 + param_3;
    local_28 = local_1c + 335.0;
    local_c = local_2c + 321.0;
    local_18 = 923.0 / local_14;
    local_20 = 62.0 / local_24;
    local_10 = 1259.0 / local_14;
    local_30 = 384.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00845750` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00845750(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 571.0 + param_1 + param_4;
    local_2c = 96.0 + param_3;
    local_28 = local_1c + 270.0;
    local_c = local_2c + 126.0;
    local_10 = 1606.0 / local_14;
    local_20 = 80.0 / local_24;
    local_18 = 1877.0 / local_14;
    local_30 = 207.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00845b30` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00845b30(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -202.0 + param_1 + param_4;
    local_2c = 96.0 + param_3;
    local_28 = local_1c + 270.0;
    local_c = local_2c + 126.0;
    local_18 = 1607.0 / local_14;
    local_20 = 80.0 / local_24;
    local_10 = 1878.0 / local_14;
    local_30 = 207.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00845f10` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00845f10(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 360.0 + param_1 + param_4;
    local_2c = 160.0 + param_3;
    local_28 = local_1c + 276.0;
    local_c = local_2c + 277.0;
    local_18 = 1330.0 / local_14;
    local_20 = 80.0 / local_24;
    local_10 = 1607.0 / local_14;
    local_30 = 358.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_008462f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008462f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 127.0 + param_1;
    local_2c = -195.0 + param_3 + (param_6 as f32);
    local_28 = local_1c + 386.0;
    local_c = local_2c + 174.0;
    local_18 = 923.0 / local_14;
    local_20 = 384.0 / local_24;
    local_10 = 1310.0 / local_14;
    local_30 = 559.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008466d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008466d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -11.0 + param_1;
    local_2c = param_2;
    local_28 = local_1c + 22.0;
    local_c = param_2 + 28.0;
    match param_3 {
        0 => {
            local_18 = 923.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 946.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        1 => {
            local_18 = 946.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 969.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        2 => {
            local_18 = 969.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 992.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        3 => {
            local_18 = 992.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 1015.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        4 => {
            local_18 = 1015.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 1038.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        5 => {
            local_18 = 1038.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 1061.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        6 => {
            local_18 = 1061.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 1084.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        7 => {
            local_18 = 1084.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 1107.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        8 => {
            local_18 = 1107.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 1130.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        9 => {
            local_18 = 1130.0 / local_14;
            local_20 = 559.0 / local_24;
            local_10 = 1153.0 / local_14;
            local_30 = 588.0 / local_24;
        }
        _ => return None,
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00846cc0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00846cc0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -7.0 + param_1;
    local_2c = param_2;
    local_28 = local_1c + 14.0;
    local_c = param_2 + 17.0;
    match param_3 {
        0 => {
            local_18 = 923.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 938.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        1 => {
            local_18 = 938.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 953.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        2 => {
            local_18 = 953.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 968.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        3 => {
            local_18 = 968.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 983.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        4 => {
            local_18 = 983.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 998.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        5 => {
            local_18 = 998.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 1013.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        6 => {
            local_18 = 1013.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 1028.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        7 => {
            local_18 = 1028.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 1043.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        8 => {
            local_18 = 1043.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 1058.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        9 => {
            local_18 = 1058.0 / local_14;
            local_20 = 588.0 / local_24;
            local_10 = 1073.0 / local_14;
            local_30 = 606.0 / local_24;
        }
        _ => return None,
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008472b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008472b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_c: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_c = param_3 % 0x14;
    local_20 = -15.0;
    local_b4 = 0.0;
    local_b0 = 30.0 + -15.0;
    local_10 = 29.0 + 0.0;
    local_a8 = 606.0 / local_ac;
    local_b8 = 636.0 / local_ac;
    if param_4 == 0.0 {
        if local_c < 4 {
            local_1c = 923.0 / local_18;
            local_14 = 954.0 / local_18;
        } else if local_c < 8 {
            local_1c = 954.0 / local_18;
            local_14 = 985.0 / local_18;
        } else if local_c < 0xc {
            local_1c = 985.0 / local_18;
            local_14 = 1016.0 / local_18;
        } else if local_c < 0x10 {
            local_1c = 1016.0 / local_18;
            local_14 = 1047.0 / local_18;
        } else if 0xf < local_c {
            local_1c = 1047.0 / local_18;
            local_14 = 1078.0 / local_18;
        }
    } else if local_c < 4 {
        local_14 = 922.0 / local_18;
        local_1c = 953.0 / local_18;
    } else if local_c < 8 {
        local_14 = 953.0 / local_18;
        local_1c = 984.0 / local_18;
    } else if local_c < 0xc {
        local_14 = 984.0 / local_18;
        local_1c = 1015.0 / local_18;
    } else if local_c < 0x10 {
        local_14 = 1015.0 / local_18;
        local_1c = 1046.0 / local_18;
    } else if 0xf < local_c {
        local_14 = 1046.0 / local_18;
        local_1c = 1077.0 / local_18;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00847910` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00847910(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -90.0;
    local_ac = 0.0;
    local_a8 = 181.0 + -90.0;
    local_c = 264.0 + 0.0;
    local_18 = 1310.0;
    local_10 = 1492.0;
    if 360.0 <= param_3 {
        local_18 = 1491.0;
        local_10 = 1309.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_a0 = 358.0 / local_a4;
    local_b0 = 623.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_3 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008496c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008496c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -141.0 + param_1;
    local_2c = -497.0 + param_3;
    local_28 = local_1c + 922.0;
    local_c = local_2c + 1023.0;
    local_18 = 1402.0 / local_14;
    local_20 = 268.0 / local_24;
    local_10 = 1412.0 / local_14;
    local_30 = 278.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00849e80` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00849e80(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -70.0 + param_1;
    local_2c = 0.0 + param_2;
    local_28 = local_1c + 140.0;
    local_c = local_2c + 480.0;
    local_18 = 1062.0;
    local_10 = 922.0;
    if param_3 == 0 {
        local_18 = 923.0;
        local_10 = 1063.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_20 = 877.0 / local_24;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 0.1, 0.1, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00849aa0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00849aa0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -141.0 + param_1;
    local_2c = 45.0 + param_3;
    local_28 = local_1c + 922.0;
    local_c = local_2c + 400.0;
    local_18 = 923.0 / local_14;
    local_20 = 476.0 / local_24;
    local_10 = 1846.0 / local_14;
    local_30 = 877.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084b360` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084b360(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -10.0 + param_1;
    local_2c = -38.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 588.0;
    local_c = local_2c + 98.0;
    local_18 = 1745.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 2040.0 / local_14;
    local_30 = 50.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0084ce80` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084ce80(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 390.0 + param_1 + param_4;
    local_2c = 36.0 + param_3;
    local_28 = local_1c + 390.0;
    local_c = local_2c + 606.0;
    local_18 = 1676.0 / local_14;
    local_20 = 73.0 / local_24;
    local_10 = 1872.0 / local_14;
    local_30 = 377.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0084bb20` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084bb20(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 62.0) + param_1 + param_4;
    local_2c = (param_7 as f32) + param_3;
    local_28 = local_1c + 62.0;
    local_c = local_2c + 370.0;
    local_18 = 1872.0 / local_14;
    local_20 = 73.0 / local_24;
    local_10 = 1904.0 / local_14;
    local_30 = 259.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0084a290` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084a290(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar1: i32 = 0;
    let mut uvar6: f32 = 0.0;
    let mut uvar7: f32 = 0.0;
    let mut uvar8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -890.0;
    local_ac = -14.0;
    local_a8 = 890.0 + -890.0;
    local_c = 28.0 + -14.0;
    local_18 = 1063.0 / local_14;
    local_a0 = 877.0 / local_a4;
    local_10 = 1954.0 / local_14;
    local_b0 = 906.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    uvar8 = 1.0;
    uvar7 = 0.0;
    uvar6 = 0.0;
    uvar1 = i32::from(rng.next_u15());
    let corners = rotate(corners, (param_3 as f32) * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0 - ((uvar1 % 3) as f32) * 0.1, uvar6, uvar7, uvar8],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_008492f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008492f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -141.0 + param_1;
    local_2c = -497.0 + param_3;
    local_28 = local_1c + 922.0;
    local_c = local_2c + 1023.0;
    local_18 = 0.0;
    local_20 = 0.0;
    local_10 = 923.0 / local_14;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084b740` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084b740(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -10.0 + param_1;
    local_2c = -26.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 588.0;
    local_c = local_2c + 98.0;
    local_18 = 1745.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 2040.0 / local_14;
    local_30 = 50.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0084c6c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084c6c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 546.0 + param_1 + param_4;
    local_2c = 1.0 + param_3;
    local_28 = local_1c + 204.0;
    local_c = local_2c + 100.0;
    local_10 = 1221.0 / local_14;
    local_20 = 285.0 / local_24;
    local_18 = 1426.0 / local_14;
    local_30 = 386.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084caa0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084caa0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -110.0 + param_1 + param_4;
    local_2c = 1.0 + param_3;
    local_28 = local_1c + 204.0;
    local_c = local_2c + 100.0;
    local_18 = 1222.0 / local_14;
    local_20 = 285.0 / local_24;
    local_10 = 1427.0 / local_14;
    local_30 = 386.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084a7c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084a7c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 59.0 + param_1;
    local_2c = -59.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 522.0;
    local_c = local_2c + 72.0;
    local_18 = 1222.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1745.0 / local_14;
    local_30 = 73.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084af80` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084af80(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 5.0) + param_1 + param_4;
    local_2c = ((param_7 as f32) + param_3) - 14.0;
    local_28 = local_1c + 10.0;
    local_c = local_2c + 320.0;
    local_18 = 1665.0 / local_14;
    local_20 = 73.0 / local_24;
    local_10 = 1676.0 / local_14;
    local_30 = 394.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084d260` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084d260(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 99.0 + param_1;
    local_2c = -186.0 + param_3 + (param_6 as f32);
    local_28 = local_1c + 442.0;
    local_c = local_2c + 167.0;
    local_18 = 1222.0 / local_14;
    local_20 = 73.0 / local_24;
    local_10 = 1665.0 / local_14;
    local_30 = 241.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084d640` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084d640(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -13.0 + param_1;
    local_2c = param_2;
    local_28 = local_1c + 26.0;
    local_c = param_2 + 26.0;
    match param_3 {
        0 => {
            local_18 = 1222.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1249.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        1 => {
            local_18 = 1249.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1276.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        2 => {
            local_18 = 1276.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1303.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        3 => {
            local_18 = 1303.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1330.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        4 => {
            local_18 = 1330.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1357.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        5 => {
            local_18 = 1357.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1384.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        6 => {
            local_18 = 1384.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1411.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        7 => {
            local_18 = 1411.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1438.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        8 => {
            local_18 = 1438.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1465.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        9 => {
            local_18 = 1465.0 / local_14;
            local_20 = 241.0 / local_24;
            local_10 = 1492.0 / local_14;
            local_30 = 268.0 / local_24;
        }
        _ => return None,
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084dc30` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084dc30(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -8.0 + param_1;
    local_2c = param_2;
    local_28 = local_1c + 17.0;
    local_c = param_2 + 16.0;
    match param_3 {
        0 => {
            local_18 = 1222.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1240.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        1 => {
            local_18 = 1240.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1258.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        2 => {
            local_18 = 1258.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1276.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        3 => {
            local_18 = 1276.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1294.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        4 => {
            local_18 = 1294.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1312.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        5 => {
            local_18 = 1312.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1330.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        6 => {
            local_18 = 1330.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1348.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        7 => {
            local_18 = 1348.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1366.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        8 => {
            local_18 = 1366.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1384.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        9 => {
            local_18 = 1384.0 / local_14;
            local_20 = 268.0 / local_24;
            local_10 = 1402.0 / local_14;
            local_30 = 285.0 / local_24;
        }
        _ => return None,
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084aba0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084aba0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
    param_9: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 59.0 + param_1;
    local_2c = -45.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 522.0;
    local_c = local_2c + 72.0;
    local_18 = 1222.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1745.0 / local_14;
    local_30 = 73.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, param_9],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084bf00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084bf00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 546.0 + param_1 + param_4;
    local_2c = 1.0 + param_3;
    local_28 = local_1c + 298.0;
    local_c = local_2c + 475.0;
    local_10 = 922.0 / local_14;
    local_20 = 0.0 / local_24;
    local_18 = 1221.0 / local_14;
    local_30 = 476.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084c2e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084c2e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -204.0 + param_1 + param_4;
    local_2c = 1.0 + param_3;
    local_28 = local_1c + 298.0;
    local_c = local_2c + 475.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1222.0 / local_14;
    local_30 = 476.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0084e220` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0084e220(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -65.0;
    local_b4 = 0.0;
    local_b0 = 130.0 + -65.0;
    local_10 = 263.0 + 0.0;
    local_1c = 1846.0 / local_18;
    local_a8 = 539.0 / local_ac;
    local_14 = 1977.0 / local_18;
    local_b8 = 803.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    local_8 = (uvar4 as f32) * 0.1;
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0 - local_8, 1.0 - local_8, 1.0 - local_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00850300` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00850300(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -141.0 + param_1;
    local_2c = -497.0 + param_3;
    local_28 = local_1c + 922.0;
    local_c = local_2c + 1023.0;
    local_18 = 0.0;
    local_20 = 0.0;
    local_10 = 923.0 / local_14;
    local_30 = 1024.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008546d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008546d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1;
    local_2c = param_2 - 260.0;
    local_28 = param_1 + 260.0;
    local_c = local_2c + 260.0;
    local_20 = 104.0 / local_24;
    local_30 = 170.0 / local_24;
    local_18 = 1645.0 / local_14;
    local_10 = 1711.0 / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_008542e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008542e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: i32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_2;
    local_2c = param_3 - 230.0;
    local_28 = param_2 + 198.0;
    local_c = local_2c + 230.0;
    local_20 = 37.0 / local_24;
    local_30 = 268.0 / local_24;
    local_18 = 1835.0;
    local_10 = 2034.0;
    if param_1 != 0 {
        local_18 = 2033.0;
        local_10 = 1834.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00851270` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00851270(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -10.0 + param_1;
    local_2c = -30.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 592.0;
    local_c = local_2c + 124.0;
    local_18 = 1413.0 / local_14;
    local_20 = 83.0 / local_24;
    local_10 = 1562.0 / local_14;
    local_30 = 115.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00851650` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00851650(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -10.0 + param_1;
    local_2c = -30.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 592.0;
    local_c = local_2c + 124.0;
    local_18 = 1413.0 / local_14;
    local_20 = 83.0 / local_24;
    local_10 = 1562.0 / local_14;
    local_30 = 115.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_008525e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008525e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 400.0 + param_1 + param_4;
    local_2c = 80.0 + param_3;
    local_28 = local_1c + 344.0;
    local_c = local_2c + 388.0;
    local_18 = 1413.0 / local_14;
    local_20 = 115.0 / local_24;
    local_10 = 1500.0 / local_14;
    local_30 = 213.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00851a30` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00851a30(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 30.0) + param_1 + param_4;
    local_2c = ((param_7 + -0x14) as f32) + param_3;
    local_28 = local_1c + 34.0;
    local_c = local_2c + 336.0;
    local_18 = 1562.0 / local_14;
    local_20 = 83.0 / local_24;
    local_10 = 1580.0 / local_14;
    local_30 = 252.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_008529c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008529c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 564.0 + param_1 + param_4;
    local_2c = 36.0 + param_3;
    local_28 = local_1c + 56.0;
    local_c = local_2c + 80.0;
    local_10 = 975.0 / local_14;
    local_20 = 481.0 / local_24;
    local_18 = 1032.0 / local_14;
    local_30 = 562.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00852da0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00852da0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 20.0 + param_1 + param_4;
    local_2c = 36.0 + param_3;
    local_28 = local_1c + 56.0;
    local_c = local_2c + 80.0;
    local_18 = 976.0 / local_14;
    local_20 = 481.0 / local_24;
    local_10 = 1033.0 / local_14;
    local_30 = 562.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008506d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008506d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 56.0 + param_1;
    local_2c = -60.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 528.0;
    local_c = local_2c + 82.0;
    local_18 = 1130.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1659.0 / local_14;
    local_30 = 83.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00853180` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00853180(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 149.0 + param_1;
    local_2c = -150.0 + param_3 + (param_6 as f32);
    local_28 = local_1c + 342.0;
    local_c = local_2c + 178.0;
    local_18 = 923.0 / local_14;
    local_20 = 822.0 / local_24;
    local_10 = 1266.0 / local_14;
    local_30 = 1001.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00853560` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00853560(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1;
    local_2c = param_2;
    local_28 = param_1 + 25.0;
    local_c = param_2 + 26.0;
    local_20 = 0.0 / local_24;
    local_30 = 27.0 / local_24;
    local_18 = (((param_3 * 0x1a) as f32) + 1659.0) / local_14;
    local_10 = (((param_3 * 0x1a) as f32) + 1685.0) / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00853d40` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00853d40(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -22.0;
    local_ac = 0.0;
    local_a8 = 43.0 + -22.0;
    local_c = 66.0 + 0.0;
    local_a0 = 37.0 / local_a4;
    local_b0 = 104.0 / local_a4;
    if 320.0 <= param_1 {
        uvar2 = i32::from(rng.next_u15());
        uvar3 = uvar2 % 2;
        if uvar3 == 0 {
            local_18 = 1747.0 / local_14;
            local_10 = 1791.0 / local_14;
        } else {
            local_18 = 1791.0 / local_14;
            local_10 = 1835.0 / local_14;
        }
    } else {
        uvar2 = i32::from(rng.next_u15());
        uvar3 = uvar2 % 2;
        local_18 = 1703.0;
        local_10 = 1747.0;
        if uvar3 == 0 {
            local_18 = 1659.0;
            local_10 = 1703.0;
        }
        local_10 = local_10 / local_14;
        local_18 = local_18 / local_14;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00853950` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00853950(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1;
    local_2c = param_2;
    local_28 = param_1 + 29.0;
    local_c = param_2 + 9.0;
    local_20 = 27.0 / local_24;
    local_30 = 37.0 / local_24;
    local_18 = (((param_3 * 0x1e) as f32) + 1659.0) / local_14;
    local_10 = (((param_3 * 0x1e) as f32) + 1689.0) / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00850e90` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00850e90(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 26.0) + param_1 + param_4;
    local_2c = (param_7 as f32) + param_3;
    local_28 = local_1c + 52.0;
    local_c = local_2c + 340.0;
    local_18 = 923.0 / local_14;
    local_20 = 481.0 / local_24;
    local_10 = 976.0 / local_14;
    local_30 = 822.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00857000` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00857000(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 10.0 + param_1;
    local_2c = 0.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 546.0;
    local_c = local_2c + 74.0;
    local_18 = 1160.0 / local_14;
    local_20 = 351.0 / local_24;
    local_10 = 1434.0 / local_14;
    local_30 = 389.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_008573e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008573e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 10.0 + param_1;
    local_2c = 0.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 546.0;
    local_c = local_2c + 74.0;
    local_18 = 1160.0 / local_14;
    local_20 = 351.0 / local_24;
    local_10 = 1434.0 / local_14;
    local_30 = 389.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00858360` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00858360(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 450.0 + param_1 + param_4;
    local_2c = 118.0 + param_3;
    local_28 = local_1c + 232.0;
    local_c = local_2c + 444.0;
    local_18 = 1179.0 / local_14;
    local_20 = 389.0 / local_24;
    local_10 = 1296.0 / local_14;
    local_30 = 612.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_008577c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008577c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 34.0) + param_1 + param_4;
    local_2c = (param_7 as f32) + param_3;
    local_28 = local_1c + 36.0;
    local_c = local_2c + 318.0;
    local_18 = 1160.0 / local_14;
    local_20 = 389.0 / local_24;
    local_10 = 1179.0 / local_14;
    local_30 = 549.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.5, 0.5, 0.5, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00858740` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00858740(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 569.0 + param_1 + param_4;
    local_2c = 28.0 + param_3;
    local_28 = local_1c + 48.0;
    local_c = local_2c + 98.0;
    local_10 = 942.0 / local_14;
    local_20 = 741.0 / local_24;
    local_18 = 991.0 / local_14;
    local_30 = 840.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00858b20` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00858b20(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 23.0 + param_1 + param_4;
    local_2c = 28.0 + param_3;
    local_28 = local_1c + 48.0;
    local_c = local_2c + 98.0;
    local_18 = 942.0 / local_14;
    local_20 = 741.0 / local_24;
    local_10 = 991.0 / local_14;
    local_30 = 840.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00856460` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00856460(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 66.0 + param_1;
    local_2c = -94.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 508.0;
    local_c = local_2c + 114.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1432.0 / local_14;
    local_30 = 115.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00858f00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00858f00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 117.0 + param_1;
    local_2c = -215.0 + param_3 + (param_6 as f32);
    local_28 = local_1c + 406.0;
    local_c = local_2c + 235.0;
    local_18 = 1160.0 / local_14;
    local_20 = 115.0 / local_24;
    local_10 = 1567.0 / local_14;
    local_30 = 351.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_008592e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008592e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1 - 10.0;
    local_2c = param_2;
    local_28 = local_1c + 20.0;
    local_c = param_2 + 30.0;
    local_20 = 0.0 / local_24;
    local_30 = 31.0 / local_24;
    local_18 = (((param_3 * 0x15) as f32) + 1432.0) / local_14;
    local_10 = (((param_3 * 0x15) as f32) + 1453.0) / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.0, 0.7, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00859ac0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00859ac0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 0.0;
    local_b4 = 0.0;
    local_b0 = 46.0 + 0.0;
    local_10 = 35.0 + 0.0;
    local_a8 = 389.0 / local_ac;
    local_b8 = 425.0 / local_ac;
    local_1c = 1342.0;
    local_14 = 1295.0;
    if param_1 < 320.0 {
        local_1c = 1296.0;
        local_14 = 1343.0;
    }
    local_14 = local_14 / local_18;
    local_1c = local_1c / local_18;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    local_8 = (uvar4 as f32) * 0.3;
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0 - local_8, 1.0 - local_8, 1.0 - local_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_008596d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008596d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1 - 10.0;
    local_2c = param_2;
    local_28 = local_1c + 16.0;
    local_c = param_2 + 26.0;
    local_20 = 0.0 / local_24;
    local_30 = 31.0 / local_24;
    local_18 = (((param_3 * 0x15) as f32) + 1432.0) / local_14;
    local_10 = (((param_3 * 0x15) as f32) + 1453.0) / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.0, 1.0, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00856c20` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00856c20(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 9.0) + param_1 + param_4;
    local_2c = ((param_7 as f32) + param_3) - 5.0;
    local_28 = local_1c + 18.0;
    local_c = local_2c + 286.0;
    local_18 = 923.0 / local_14;
    local_20 = 655.0 / local_24;
    local_10 = 942.0 / local_14;
    local_30 = 942.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00851e20` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00851e20(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 564.0 + param_1 + param_4;
    local_2c = -30.0 + param_3;
    local_28 = local_1c + 206.0;
    local_c = local_2c + 480.0;
    local_10 = 922.0 / local_14;
    local_20 = 0.0 / local_24;
    local_18 = 1129.0 / local_14;
    local_30 = 481.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00852200` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00852200(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -130.0 + param_1 + param_4;
    local_2c = -30.0 + param_3;
    local_28 = local_1c + 206.0;
    local_c = local_2c + 480.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1130.0 / local_14;
    local_30 = 481.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00850ab0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00850ab0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
    param_9: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 56.0 + param_1;
    local_2c = -60.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 528.0;
    local_c = local_2c + 82.0;
    local_18 = 1130.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1659.0 / local_14;
    local_30 = 83.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, param_9],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00857ba0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00857ba0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 569.0 + param_1 + param_4;
    local_2c = -89.0 + param_3;
    local_28 = local_1c + 236.0;
    local_c = local_2c + 539.0;
    local_10 = 923.0 / local_14;
    local_20 = 115.0 / local_24;
    local_18 = 1160.0 / local_14;
    local_30 = 655.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00857f80` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00857f80(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -165.0 + param_1 + param_4;
    local_2c = -89.0 + param_3;
    local_28 = local_1c + 236.0;
    local_c = local_2c + 539.0;
    local_18 = 923.0 / local_14;
    local_20 = 115.0 / local_24;
    local_10 = 1160.0 / local_14;
    local_30 = 655.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00856840` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00856840(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
    param_9: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 66.0 + param_1;
    local_2c = -84.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 508.0;
    local_c = local_2c + 114.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1432.0 / local_14;
    local_30 = 115.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, param_9],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085c5a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085c5a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0 + param_1;
    local_2c = -8.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 640.0;
    local_c = local_2c + 70.0;
    local_18 = 1317.0 / local_14;
    local_20 = 200.0 / local_24;
    local_10 = 1406.0 / local_14;
    local_30 = 236.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.6, 0.6, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0085c980` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085c980(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 0.0 + param_1;
    local_2c = 0.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 640.0;
    local_c = local_2c + 70.0;
    local_18 = 1317.0 / local_14;
    local_20 = 200.0 / local_24;
    local_10 = 1406.0 / local_14;
    local_30 = 236.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.6, 0.6, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0085d900` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085d900(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 450.0 + param_1 + param_4;
    local_2c = 132.0 + param_3;
    local_28 = local_1c + 184.0;
    local_c = local_2c + 295.0;
    local_18 = 1424.0 / local_14;
    local_20 = 200.0 / local_24;
    local_10 = 1517.0 / local_14;
    local_30 = 236.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.6, 0.6, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0085cd60` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085cd60(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 36.0) + param_1 + param_4;
    local_2c = (param_7 as f32) + param_3;
    local_28 = local_1c + 34.0;
    local_c = local_2c + 295.0;
    local_18 = 1406.0 / local_14;
    local_20 = 200.0 / local_24;
    local_10 = 1424.0 / local_14;
    local_30 = 236.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [0.6, 0.6, 0.6, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0085dce0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085dce0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 573.0 + param_1 + param_4;
    local_2c = 58.0 + param_3;
    local_28 = local_1c + 55.0;
    local_c = local_2c + 117.0;
    local_10 = 1260.0 / local_14;
    local_20 = 207.0 / local_24;
    local_18 = 1316.0 / local_14;
    local_30 = 325.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085e0c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085e0c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 12.0 + param_1 + param_4;
    local_2c = 58.0 + param_3;
    local_28 = local_1c + 55.0;
    local_c = local_2c + 117.0;
    local_18 = 1261.0 / local_14;
    local_20 = 207.0 / local_24;
    local_10 = 1317.0 / local_14;
    local_30 = 325.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085ba00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085ba00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 46.0 + param_1;
    local_2c = -70.0 + param_4 + param_3 + (param_6 as f32);
    local_28 = local_1c + 548.0;
    local_c = local_2c + 99.0;
    local_18 = 1226.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1775.0 / local_14;
    local_30 = 100.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085e4a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085e4a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_6: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 169.0 + param_1;
    local_2c = -200.0 + param_3 + (param_6 as f32);
    local_28 = local_1c + 302.0;
    local_c = local_2c + 206.0;
    local_18 = 923.0 / local_14;
    local_20 = 0.0 / local_24;
    local_10 = 1226.0 / local_14;
    local_30 = 207.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085f9a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085f9a0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: i32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_2 - 25.0;
    local_2c = param_3 - 65.0;
    local_28 = local_1c + 51.0;
    local_c = local_2c + 71.0;
    local_30 = 567.0;
    local_20 = 495.0;
    if param_1 == 0 {
        local_30 = 495.0;
        local_20 = 423.0;
    }
    local_20 = local_20 / local_24;
    local_30 = local_30 / local_24;
    uvar2 = i32::from(rng.next_u15());
    uvar3 = uvar2 % 2;
    local_18 = 1369.0;
    local_10 = 1421.0;
    if uvar3 == 0 {
        local_18 = 1317.0;
        local_10 = 1369.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0085fdc0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085fdc0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: i32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_2 - 26.0;
    local_2c = param_3 - 65.0;
    local_28 = local_1c + 52.0;
    local_c = local_2c + 71.0;
    local_30 = 567.0;
    local_20 = 495.0;
    if param_1 == 0 {
        local_30 = 495.0;
        local_20 = 423.0;
    }
    local_20 = local_20 / local_24;
    local_30 = local_30 / local_24;
    uvar2 = i32::from(rng.next_u15());
    uvar3 = uvar2 % 2;
    local_18 = 1474.0;
    local_10 = 1527.0;
    if uvar3 == 0 {
        local_18 = 1421.0;
        local_10 = 1474.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0085c1c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085c1c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_5: f32,
    param_7: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = (param_5 - 7.0) + param_1 + param_4;
    local_2c = ((param_7 as f32) + param_3) - 10.0;
    local_28 = local_1c + 14.0;
    local_c = local_2c + 275.0;
    local_18 = 1261.0 / local_14;
    local_20 = 325.0 / local_24;
    local_10 = 1276.0 / local_14;
    local_30 = 601.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085e880` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085e880(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1 - 13.0;
    local_2c = param_2;
    local_28 = local_1c + 25.0;
    local_c = param_2 + 34.0;
    local_20 = 257.0 / local_24;
    local_30 = 292.0 / local_24;
    local_18 = (((param_3 * 0x1a) as f32) + 1317.0) / local_14;
    local_10 = (((param_3 * 0x1a) as f32) + 1344.0) / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0085f060` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085f060(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: i32 = 0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -20.0;
    local_b4 = -125.0;
    local_b0 = 41.0 + -20.0;
    local_c = 130.0 + -125.0;
    local_a8 = 292.0 / local_ac;
    local_b8 = 423.0 / local_ac;
    uvar2 = i32::from(rng.next_u15());
    local_14 = (uvar2 % 7);
    local_1c = (((local_14 * 0x2a) as f32) + 1317.0) / local_18;
    local_10 = (((local_14 * 0x2a) as f32) + 1359.0) / local_18;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_1c, local_a8],
        [local_10, local_a8],
        [local_1c, local_b8],
        [local_10, local_b8],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0085ec70` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085ec70(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1 - 13.0;
    local_2c = param_2;
    local_28 = local_1c + 25.0;
    local_c = param_2 + 20.0;
    local_20 = 236.0 / local_24;
    local_30 = 257.0 / local_24;
    local_18 = (((param_3 * 0x1a) as f32) + 1317.0) / local_14;
    local_10 = (((param_3 * 0x1a) as f32) + 1344.0) / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0085d140` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085d140(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 573.0 + param_1 + param_4;
    local_2c = -5.0 + param_3;
    local_28 = local_1c + 337.0;
    local_c = local_2c + 444.0;
    local_10 = 922.0 / local_14;
    local_20 = 207.0 / local_24;
    local_18 = 1260.0 / local_14;
    local_30 = 652.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085d520` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085d520(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = -270.0 + param_1 + param_4;
    local_2c = -5.0 + param_3;
    local_28 = local_1c + 337.0;
    local_c = local_2c + 444.0;
    local_18 = 923.0 / local_14;
    local_20 = 207.0 / local_24;
    local_10 = 1261.0 / local_14;
    local_30 = 652.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085bde0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085bde0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_3: f32,
    param_4: f32,
    param_8: i32,
    param_9: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = 46.0 + param_1;
    local_2c = -60.0 + param_4 + param_3 + (param_8 as f32);
    local_28 = local_1c + 548.0;
    local_c = local_2c + 99.0;
    local_18 = 1226.0 / local_14;
    local_20 = 100.0 / local_24;
    local_10 = 1775.0 / local_14;
    local_30 = 200.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, param_9],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0085f5b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0085f5b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: i32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_2 - 68.0;
    local_2c = param_3;
    local_28 = local_1c + 137.0;
    local_c = param_3 + 272.0;
    local_20 = 652.0 / local_24;
    local_30 = 925.0 / local_24;
    local_18 = 923.0;
    local_10 = 1061.0;
    if param_1 != 0 {
        local_18 = 1060.0;
        local_10 = 922.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0088c9d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088c9d0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut fvar2: f32 = 0.0;
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    fvar2 = param_1 - 31.5;
    uvar3 = i32::from(rng.next_u15());
    local_1c = (((uvar3 % 3) as f32) + fvar2) - 1.0;
    local_2c = param_2 - 83.0;
    local_28 = local_1c + 63.0;
    local_c = local_2c + 120.0;
    local_20 = 83.0 / local_24;
    local_30 = 204.0 / local_24;
    local_18 = 1643.0;
    local_10 = 1579.0;
    if param_1 < 320.0 {
        local_18 = 1580.0;
        local_10 = 1644.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0088d6f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088d6f0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x46);
    let mut fvar2: f32 = 0.0;
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    if param_4 < 1 {
        fvar2 = param_1 - 22.0;
        uvar3 = i32::from(rng.next_u15());
        local_1c = (((uvar3 % 10) as f32) + fvar2) - 5.0;
    } else {
        local_1c = param_1 - 22.0;
    }
    local_2c = param_2 - 55.0;
    local_28 = local_1c + 44.0;
    local_c = local_2c + 67.0;
    local_18 = 997.0 / local_14;
    local_20 = 655.0 / local_24;
    local_10 = 1042.0 / local_14;
    local_30 = 723.0 / local_24;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x46,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00486a60` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00486a60(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -100.0 + ((param_4 << 2) as f32);
    local_ac = (1.0 - param_3 * 0.005) * -100.0 + ((param_4 << 2) as f32);
    local_a8 = ((1.0 - param_3 * 0.005) * 200.0 + local_1c) - ((param_4 << 3) as f32);
    local_c = ((1.0 - param_3 * 0.005) * 200.0 + local_ac) - ((param_4 << 3) as f32);
    local_18 = 781.0 / local_14;
    local_a0 = 781.0 / local_a4;
    local_10 = 1024.0 / local_14;
    local_b0 = 1024.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00487000` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00487000(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008fe9e4: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = -82.0;
    local_a8 = 81.0 + 0.0;
    local_c = 164.0 + -82.0;
    local_18 = 943.0 / local_14;
    local_a0 = 531.0 / local_a4;
    local_10 = 1024.0 / local_14;
    local_b0 = 696.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    dat_008fe9e4 = (param_4 as f32) * 0.04;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [
            param_6 - dat_008fe9e4,
            param_7 - dat_008fe9e4,
            param_8 - dat_008fe9e4,
            1.0 - dat_008fe9e4,
        ],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00487550` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00487550(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x29);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008fe9e0: i32 = 0;
    let mut dat_008fe9e4: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (param_4 as f32) + -18.5;
    local_ac = -18.5 - ((param_4 * 0x1e) as f32);
    local_a8 = (local_1c + 37.0) - ((param_4 << 1) as f32);
    local_c = local_ac + 37.0 + ((param_4 * 0x3c) as f32);
    dat_008fe9e0 = param_4 % 0xb;
    if dat_008fe9e0 < 4 {
        local_18 = 0.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 38.0 / local_14;
        local_b0 = 38.0 / local_a4;
    } else if dat_008fe9e0 < 8 {
        local_18 = 38.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 76.0 / local_14;
        local_b0 = 38.0 / local_a4;
    } else if 7 < dat_008fe9e0 {
        local_18 = 76.0 / local_14;
        local_a0 = 0.0 / local_a4;
        local_10 = 114.0 / local_14;
        local_b0 = 38.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    dat_008fe9e4 = (param_4 as f32) * 0.14;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x29,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - dat_008fe9e4],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00488170` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00488170(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008fe9e4: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -125.0;
    local_ac = -125.0;
    local_a8 = 250.0 + -125.0;
    local_c = 250.0 + -125.0;
    local_18 = 780.0 / local_14;
    local_a0 = 531.0 / local_a4;
    local_10 = 943.0 / local_14;
    local_b0 = 694.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    if param_5 < 0.0 {
        uv = [
            [local_10, local_a0],
            [local_18, local_a0],
            [local_10, local_b0],
            [local_18, local_b0],
        ];
    } else {
        uv = [
            [local_18, local_a0],
            [local_10, local_a0],
            [local_18, local_b0],
            [local_10, local_b0],
        ];
    }
    dat_008fe9e4 = (param_4 as f32) * 0.05;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [
            param_6 - dat_008fe9e4,
            param_7 - dat_008fe9e4,
            param_8 - dat_008fe9e4,
            1.0,
        ],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00488760` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00488760(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -59.0;
    local_ac = (1.0 - param_3 * 0.005) * -39.5;
    local_a8 = (1.0 - param_3 * 0.005) * 118.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 79.0 + local_ac;
    local_18 = 944.0 / local_14;
    local_a0 = 35.0 / local_a4;
    local_10 = 1024.0 / local_14;
    local_b0 = 89.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    if param_5 < 0.0 {
        uv = [
            [local_10, local_a0],
            [local_18, local_a0],
            [local_10, local_b0],
            [local_18, local_b0],
        ];
    } else {
        uv = [
            [local_18, local_a0],
            [local_10, local_a0],
            [local_18, local_b0],
            [local_10, local_b0],
        ];
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00494c30` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00494c30(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -16.5;
    local_ac = (1.0 - param_3 * 0.005) * -16.0;
    local_a8 = (1.0 - param_3 * 0.005) * 33.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 32.0 + local_ac;
    local_18 = 990.0 / local_14;
    local_a0 = 0.0 / local_a4;
    local_10 = 1024.0 / local_14;
    local_b0 = 33.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00488d60` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00488d60(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -170.0;
    local_ac = (1.0 - param_3 * 0.005) * -44.0;
    local_a8 = (1.0 - param_3 * 0.005) * 150.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 88.0 + local_ac;
    if param_4 < 3 {
        local_18 = 470.0 / local_14;
        local_a0 = 158.0 / local_a4;
        local_10 = 584.0 / local_14;
        local_b0 = 247.0 / local_a4;
    } else if param_4 < 6 {
        local_18 = 584.0 / local_14;
        local_a0 = 158.0 / local_a4;
        local_10 = 698.0 / local_14;
        local_b0 = 247.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 698.0 / local_14;
        local_a0 = 158.0 / local_a4;
        local_10 = 812.0 / local_14;
        local_b0 = 247.0 / local_a4;
    } else if param_4 < 0xc {
        local_18 = 812.0 / local_14;
        local_a0 = 158.0 / local_a4;
        local_10 = 926.0 / local_14;
        local_b0 = 247.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 470.0 / local_14;
        local_a0 = 247.0 / local_a4;
        local_10 = 584.0 / local_14;
        local_b0 = 336.0 / local_a4;
    } else if param_4 < 0x12 {
        local_18 = 584.0 / local_14;
        local_a0 = 247.0 / local_a4;
        local_10 = 698.0 / local_14;
        local_b0 = 336.0 / local_a4;
    } else if 0x11 < param_4 {
        local_18 = 698.0 / local_14;
        local_a0 = 247.0 / local_a4;
        local_10 = 812.0 / local_14;
        local_b0 = 336.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    if uvar4 == 0 {
        uv = [
            [local_18, local_a0],
            [local_10, local_a0],
            [local_18, local_b0],
            [local_10, local_b0],
        ];
    } else {
        uv = [
            [local_18, local_b0],
            [local_10, local_b0],
            [local_18, local_a0],
            [local_10, local_a0],
        ];
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_004a76c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004a76c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -209.0;
    local_b4 = -300.0;
    local_b0 = 418.0 + -209.0;
    local_10 = 578.0 + -300.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 419.0 / local_18;
    local_b8 = 579.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_004b28b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004b28b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -209.0;
    local_b4 = -300.0;
    local_b0 = 418.0 + -209.0;
    local_10 = 578.0 + -300.0;
    local_1c = -1.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 418.0 / local_18;
    local_b8 = 579.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00489b10` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00489b10(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -400.0;
    local_ac = -200.0;
    local_a8 = 480.0 + -400.0;
    local_c = 400.0 + -200.0;
    if param_4 < 2 {
        local_18 = 0.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 159.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 3 {
        local_18 = 159.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 318.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 318.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 477.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 477.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 636.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 636.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 795.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 795.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 954.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if 10 < param_4 {
        local_18 = 590.0 / local_14;
        local_a0 = 410.0 / local_a4;
        local_10 = 749.0 / local_14;
        local_b0 = 531.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0048a1d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048a1d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5e);
    let mut local_10: i32 = 0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -80.0 - param_5;
    local_b4 = -80.0 - param_5;
    local_b0 = param_5 + param_5 + local_20 + 160.0;
    local_c = param_5 + param_5 + local_b4 + 160.0;
    local_10 = (param_4 as f64 * 0.5) as i32;
    local_10 = local_10 % 6;
    local_bc = (param_4 as f64 * 0.5) as i32;
    local_bc = local_bc / 6;
    local_1c = (((local_10 * 0xa0) as f32) + 0.0) / local_18;
    local_a8 = (((local_bc * 0xa0) as f32) + 0.0) / local_ac;
    local_14 = (((local_10 * 0xa0) as f32) + 160.0) / local_18;
    local_b8 = (((local_bc * 0xa0) as f32) + 160.0) / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5e,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_0048a790` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048a790(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -18.0;
    local_ac = -190.0;
    local_a8 = 36.0 + -18.0;
    local_c = 208.0 + -190.0;
    local_18 = 500.0 / local_14;
    local_a0 = 900.0 / local_a4;
    local_10 = 519.0 / local_14;
    local_b0 = 1005.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_00585fa0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00585fa0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -440.0;
    local_b4 = -290.0;
    local_b0 = 685.0 + -440.0;
    local_10 = 595.0 + -290.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 686.0 / local_18;
    local_b8 = 596.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0058f8b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0058f8b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -245.0;
    local_b4 = -290.0;
    local_b0 = 685.0 + -245.0;
    local_10 = 595.0 + -290.0;
    local_1c = -1.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 685.0 / local_18;
    local_b8 = 596.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0048b1f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048b1f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = param_3 / 100.0 + -340.0;
    local_ac = param_3 / 100.0 + -150.0 + ((param_4 * 3) as f32);
    local_a8 = (local_1c + 360.0) - param_3 / 50.0;
    local_c = ((local_ac + 300.0) - param_3 / 50.0) - ((param_4 * 6) as f32);
    if param_4 < 2 {
        local_18 = 0.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 159.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 3 {
        local_18 = 159.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 318.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 4 {
        local_18 = 318.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 477.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 477.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 636.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 636.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 795.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 795.0 / local_14;
        local_a0 = 550.0 / local_a4;
        local_10 = 954.0 / local_14;
        local_b0 = 671.0 / local_a4;
    } else if 8 < param_4 {
        local_18 = 590.0 / local_14;
        local_a0 = 410.0 / local_a4;
        local_10 = 749.0 / local_14;
        local_b0 = 531.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0048c100` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048c100(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -150.0;
    local_b4 = -549.0;
    local_b0 = 300.0 + -150.0;
    local_10 = 1098.0 + -549.0;
    local_1c = 924.0 / local_18;
    local_a8 = 474.0 / local_ac;
    local_14 = 1024.0 / local_18;
    local_b8 = 1024.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    if param_3 == 0.0 {
        uv = [
            [local_1c, local_a8],
            [local_14, local_a8],
            [local_1c, local_b8],
            [local_14, local_b8],
        ];
    } else if param_3 == 1.0 {
        uv = [
            [local_1c, local_b8],
            [local_14, local_b8],
            [local_1c, local_a8],
            [local_14, local_a8],
        ];
    } else if param_3 == 2.0 {
        uv = [
            [local_14, local_a8],
            [local_1c, local_a8],
            [local_14, local_b8],
            [local_1c, local_b8],
        ];
    } else if param_3 == 3.0 {
        uv = [
            [local_14, local_b8],
            [local_1c, local_b8],
            [local_14, local_a8],
            [local_1c, local_a8],
        ];
    }
    local_8 = (param_4 as f32) * 0.025;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6 - local_8, param_7 - local_8, param_8 - local_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0048c830` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048c830(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = ((param_4 as f32) / param_3) * -84.5;
    local_ac = ((param_4 as f32) / param_3) * -84.5;
    local_a8 = ((param_4 as f32) / param_3) * 169.0 + local_1c;
    local_c = ((param_4 as f32) / param_3) * 169.0 + local_ac;
    local_18 = 0.0 / local_14;
    local_a0 = 470.0 / local_a4;
    local_10 = 170.0 / local_14;
    local_b0 = 640.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0048d470` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048d470(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_68: f32 = 0.0;
    let mut local_6c: f32 = 0.0;
    let mut local_70: f32 = 0.0;
    let mut local_74: f32 = 0.0;
    let mut local_78: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_6c = sheet_h;
    local_20 = -430.0;
    local_74 = -60.0;
    local_70 = 860.0 + -430.0;
    local_10 = 120.0 + -60.0;
    uvar2 = param_5 as i32;
    uvar2 = uvar2 % 2;
    local_78 = 550.0;
    local_68 = 510.0;
    local_14 = 559.0;
    if uvar2 == 0 {
        local_78 = 510.0;
        local_68 = 470.0;
        local_14 = 560.0;
    }
    local_14 = local_14 / local_18;
    local_1c = 350.0 / local_18;
    local_68 = local_68 / local_6c;
    local_78 = local_78 / local_6c;
    let corners = [
        [local_20, local_74],
        [local_70, local_74],
        [local_20, local_10],
        [local_70, local_10],
    ];
    if 10.0 < param_5 {
        if 20.0 < param_5 {
            if 30.0 < param_5 {
                uv = [
                    [local_14, local_78],
                    [local_1c, local_78],
                    [local_14, local_68],
                    [local_1c, local_68],
                ];
            } else {
                uv = [
                    [local_14, local_68],
                    [local_1c, local_68],
                    [local_14, local_78],
                    [local_1c, local_78],
                ];
            }
        } else {
            uv = [
                [local_1c, local_78],
                [local_14, local_78],
                [local_1c, local_68],
                [local_14, local_68],
            ];
        }
    } else {
        uv = [
            [local_1c, local_68],
            [local_14, local_68],
            [local_1c, local_78],
            [local_14, local_78],
        ];
    }
    local_8 = 0.0;
    let corners = rotate(corners, 0.0, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6 - 0.0, param_7 - 0.0, param_8 - 0.0, 1.0],
        blend: Blend::Inverse,
    })
}

/// Transcrit de `FUN_0048b900` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048b900(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    let mut blend_src = 0;
    let mut blend_dst = 0;
    let mut color = [0.0_f32; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -150.0;
    local_ac = (1.0 - param_3 * 0.005) * -27.0;
    local_a8 = (1.0 - param_3 * 0.005) * 176.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 50.0 + local_ac;
    if param_4 < 2 {
        local_18 = 80.0 / local_14;
        local_a0 = 340.0 / local_a4;
        local_10 = 257.0 / local_14;
        local_b0 = 404.0 / local_a4;
    } else if param_4 < 4 {
        local_18 = 257.0 / local_14;
        local_a0 = 340.0 / local_a4;
        local_10 = 434.0 / local_14;
        local_b0 = 404.0 / local_a4;
    } else if param_4 < 6 {
        local_18 = 434.0 / local_14;
        local_a0 = 340.0 / local_a4;
        local_10 = 611.0 / local_14;
        local_b0 = 404.0 / local_a4;
    } else if param_4 < 8 {
        local_18 = 611.0 / local_14;
        local_a0 = 340.0 / local_a4;
        local_10 = 788.0 / local_14;
        local_b0 = 404.0 / local_a4;
    } else if param_4 < 10 {
        local_18 = 788.0 / local_14;
        local_a0 = 340.0 / local_a4;
        local_10 = 965.0 / local_14;
        local_b0 = 404.0 / local_a4;
    } else if param_4 < 0xc {
        local_18 = 0.0 / local_14;
        local_a0 = 404.0 / local_a4;
        local_10 = 177.0 / local_14;
        local_b0 = 468.0 / local_a4;
    } else if 0xb < param_4 {
        local_18 = 177.0 / local_14;
        local_a0 = 404.0 / local_a4;
        local_10 = 354.0 / local_14;
        local_b0 = 468.0 / local_a4;
    }
    if param_5 < 0.0 {
        blend_dst = 4;
        blend_src = 1;
    } else {
        blend_src = 3;
        blend_dst = 2;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    if uvar4 == 0 {
        uv = [
            [local_18, local_a0],
            [local_10, local_a0],
            [local_18, local_b0],
            [local_10, local_b0],
        ];
    } else {
        uv = [
            [local_18, local_b0],
            [local_10, local_b0],
            [local_18, local_a0],
            [local_10, local_a0],
        ];
    }
    color = [param_6, param_7, param_8, 1.0];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color,
        blend: blend_of(blend_src, blend_dst)?,
    })
}

/// Transcrit de `FUN_0048cd60` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048cd60(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -800.5;
    local_ac = -204.0;
    local_a8 = 1600.0 + -800.5;
    local_c = 408.0 + -204.0;
    if param_4 < 3 {
        local_18 = 170.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 192.0 / local_14;
        local_b0 = 674.0 / local_a4;
    } else if param_4 < 5 {
        local_18 = 192.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 214.0 / local_14;
        local_b0 = 674.0 / local_a4;
    } else if param_4 < 7 {
        local_18 = 214.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 236.0 / local_14;
        local_b0 = 674.0 / local_a4;
    } else if param_4 < 9 {
        local_18 = 236.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 258.0 / local_14;
        local_b0 = 674.0 / local_a4;
    } else if param_4 < 0xb {
        local_18 = 258.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 280.0 / local_14;
        local_b0 = 674.0 / local_a4;
    } else if param_4 < 0xd {
        local_18 = 280.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 302.0 / local_14;
        local_b0 = 674.0 / local_a4;
    } else if param_4 < 0xf {
        local_18 = 302.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 324.0 / local_14;
        local_b0 = 674.0 / local_a4;
    } else if 0xe < param_4 {
        local_18 = 324.0 / local_14;
        local_a0 = 470.0 / local_a4;
        local_10 = 346.0 / local_14;
        local_b0 = 674.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_005e5b10` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_005e5b10(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -240.0;
    local_b4 = -440.0;
    local_b0 = 474.0 + -240.0;
    local_10 = 688.0 + -440.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 475.0 / local_18;
    local_b8 = 689.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_005ef790` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_005ef790(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -234.0;
    local_b4 = -440.0;
    local_b0 = 474.0 + -234.0;
    local_10 = 688.0 + -440.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 475.0 / local_18;
    local_b8 = 689.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0048db20` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048db20(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_68: f32 = 0.0;
    let mut local_6c: f32 = 0.0;
    let mut local_70: f32 = 0.0;
    let mut local_74: f32 = 0.0;
    let mut local_78: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_6c = sheet_h;
    local_20 = -46.0;
    local_74 = -46.0;
    local_70 = 92.0 + -46.0;
    local_10 = 92.0 + -46.0;
    if param_4 < 3 {
        local_1c = 0.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 93.0 / local_18;
        local_78 = 1023.0 / local_6c;
    } else if param_4 < 5 {
        local_1c = 93.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 186.0 / local_18;
        local_78 = 1023.0 / local_6c;
    } else if param_4 < 7 {
        local_1c = 186.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 279.0 / local_18;
        local_78 = 1023.0 / local_6c;
    } else if param_4 < 9 {
        local_1c = 279.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 372.0 / local_18;
        local_78 = 1023.0 / local_6c;
    } else if param_4 < 0xb {
        local_1c = 372.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 465.0 / local_18;
        local_78 = 1023.0 / local_6c;
    } else if param_4 < 0xd {
        local_1c = 465.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 558.0 / local_18;
        local_78 = 1023.0 / local_6c;
    } else if param_4 < 0xf {
        local_1c = 558.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 651.0 / local_18;
        local_78 = 1023.0 / local_6c;
    } else if 0xe < param_4 {
        local_1c = 651.0 / local_18;
        local_68 = 930.0 / local_6c;
        local_14 = 744.0 / local_18;
        local_78 = 1023.0 / local_6c;
    }
    let corners = [
        [local_20, local_74],
        [local_70, local_74],
        [local_20, local_10],
        [local_70, local_10],
    ];
    if param_5 < 0.0 {
        uv = [
            [local_14, local_68],
            [local_1c, local_68],
            [local_14, local_78],
            [local_1c, local_78],
        ];
    } else {
        uv = [
            [local_1c, local_68],
            [local_14, local_68],
            [local_1c, local_78],
            [local_14, local_78],
        ];
    }
    local_8 = 0.0;
    let corners = rotate(corners, 0.0, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6 - 0.0, param_7 - 0.0, param_8 - 0.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_006468f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_006468f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -189.5;
    local_b4 = 10.0;
    local_b0 = 379.0 + -189.5;
    local_10 = 479.0 + 10.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 380.0 / local_18;
    local_b8 = 480.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0064d7a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0064d7a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -189.5;
    local_b4 = 10.0;
    local_b0 = 379.0 + -189.5;
    local_10 = 479.0 + 10.0;
    local_1c = -1.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 379.0 / local_18;
    local_b8 = 480.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0048e970` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048e970(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    uvar2 = i32::from(rng.next_u15());
    local_b8 = ((uvar2 % 0x1e) as f32) - 20.0;
    local_20 = -10.0;
    local_b4 = -24.0 - local_b8;
    local_b0 = 668.0 + -10.0;
    local_10 = local_b8 + local_b8 + local_b4 + 48.0;
    local_1c = 350.0 / local_18;
    local_a8 = 560.0 / local_ac;
    local_14 = 685.0 / local_18;
    local_bc = 585.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_bc],
        [local_14, local_bc],
    ];
    local_8 = 0.0;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6 - 0.0, param_7 - 0.0, param_8 - 0.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0048eed0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048eed0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = (1.0 - param_3 * 0.005) * -100.0;
    local_b4 = (1.0 - param_3 * 0.005) * -60.0;
    local_b0 = (1.0 - param_3 * 0.005) * 226.0 + local_20;
    local_10 = (1.0 - param_3 * 0.005) * 260.0 + local_b4;
    if param_4 < 3 {
        local_1c = 0.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 114.0 / local_18;
        local_b8 = 541.0 / local_ac;
    } else if param_4 < 5 {
        local_1c = 114.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 228.0 / local_18;
        local_b8 = 541.0 / local_ac;
    } else if param_4 < 7 {
        local_1c = 228.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 342.0 / local_18;
        local_b8 = 541.0 / local_ac;
    } else if param_4 < 9 {
        local_1c = 342.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 456.0 / local_18;
        local_b8 = 541.0 / local_ac;
    } else if 8 < param_4 {
        local_1c = 456.0 / local_18;
        local_a8 = 410.0 / local_ac;
        local_14 = 570.0 / local_18;
        local_b8 = 541.0 / local_ac;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uvar3 = param_5 as i32;
    uvar3 = uvar3 % 2;
    if uvar3 == 0 {
        uv = [
            [local_1c, local_a8],
            [local_14, local_a8],
            [local_1c, local_b8],
            [local_14, local_b8],
        ];
    } else {
        uv = [
            [local_14, local_a8],
            [local_1c, local_a8],
            [local_14, local_b8],
            [local_1c, local_b8],
        ];
    }
    local_8 = 0.0;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6 - 0.0, param_7 - 0.0, param_8 - 0.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0048e1f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048e1f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut dat_008fe9e0: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = 60.0;
    local_b4 = -20.0;
    local_b0 = 679.0 + 60.0;
    local_10 = 40.0 + -20.0;
    dat_008fe9e0 = param_4 % 0xc;
    if dat_008fe9e0 < 2 {
        local_1c = 0.0 / local_18;
        local_a8 = 889.0 / local_ac;
        local_14 = 680.0 / local_18;
        local_b8 = 930.0 / local_ac;
    } else if dat_008fe9e0 < 4 {
        local_1c = 0.0 / local_18;
        local_a8 = 848.0 / local_ac;
        local_14 = 680.0 / local_18;
        local_b8 = 889.0 / local_ac;
    } else if dat_008fe9e0 < 6 {
        local_1c = 0.0 / local_18;
        local_a8 = 807.0 / local_ac;
        local_14 = 680.0 / local_18;
        local_b8 = 848.0 / local_ac;
    } else if dat_008fe9e0 < 8 {
        local_1c = 0.0 / local_18;
        local_a8 = 766.0 / local_ac;
        local_14 = 680.0 / local_18;
        local_b8 = 807.0 / local_ac;
    } else if dat_008fe9e0 < 10 {
        local_1c = 0.0 / local_18;
        local_a8 = 725.0 / local_ac;
        local_14 = 680.0 / local_18;
        local_b8 = 766.0 / local_ac;
    } else if 9 < dat_008fe9e0 {
        local_1c = 0.0 / local_18;
        local_a8 = 684.0 / local_ac;
        local_14 = 680.0 / local_18;
        local_b8 = 725.0 / local_ac;
    }
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    if param_5 < 0.0 {
        uv = [
            [local_14, local_a8],
            [local_1c, local_a8],
            [local_14, local_b8],
            [local_1c, local_b8],
        ];
    } else {
        uv = [
            [local_1c, local_a8],
            [local_14, local_a8],
            [local_1c, local_b8],
            [local_14, local_b8],
        ];
    }
    local_8 = 0.0;
    if 0x1e < param_4 {
        local_8 = ((param_4 + -0x1e) as f32) * 0.1;
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6 - local_8, param_7 - local_8, param_8 - local_8, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_00491050` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00491050(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5e);
    let mut local_10: i32 = 0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -80.0;
    local_b4 = -80.0;
    local_b0 = 160.0 + -80.0;
    local_c = 160.0 + -80.0;
    local_10 = (param_4 as f64 * 0.5) as i32;
    local_10 = local_10 % 6;
    local_bc = (param_4 as f64 * 0.5) as i32;
    local_bc = local_bc / 6;
    local_1c = (((local_10 * 0xa0) as f32) + 0.0) / local_18;
    local_a8 = (((local_bc * 0xa0) as f32) + 0.0) / local_ac;
    local_14 = (((local_10 * 0xa0) as f32) + 160.0) / local_18;
    local_b8 = (((local_bc * 0xa0) as f32) + 160.0) / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5e,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_0046a980` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0046a980(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut ivar5: i32 = 0;
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -150.0;
    local_ac = (1.0 - param_3 * 0.005) * -44.0;
    local_a8 = (1.0 - param_3 * 0.005) * 154.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 89.0 + local_ac;
    uvar2 = i32::from(rng.next_u15());
    ivar5 = (uvar2 % 3);
    if ivar5 == 0 {
        local_18 = 559.0 / local_14;
        local_a0 = 934.0 / local_a4;
        local_10 = 714.0 / local_14;
        local_b0 = 1024.0 / local_a4;
    } else if ivar5 == 1 {
        local_18 = 714.0 / local_14;
        local_a0 = 934.0 / local_a4;
        local_10 = 869.0 / local_14;
        local_b0 = 1024.0 / local_a4;
    } else if ivar5 == 2 {
        local_18 = 869.0 / local_14;
        local_a0 = 934.0 / local_a4;
        local_10 = 1024.0 / local_14;
        local_b0 = 1024.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_4 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0046a380` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0046a380(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -40.0;
    local_ac = (1.0 - param_3 * 0.005) * -18.0;
    local_a8 = (1.0 - param_3 * 0.005) * 73.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 36.0 + local_ac;
    local_b4 = param_4 % 9;
    if local_b4 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 240.0 / local_a4;
        local_10 = 74.0 / local_14;
        local_b0 = 277.0 / local_a4;
    } else if local_b4 < 6 {
        local_18 = 74.0 / local_14;
        local_a0 = 240.0 / local_a4;
        local_10 = 148.0 / local_14;
        local_b0 = 277.0 / local_a4;
    } else if local_b4 < 9 {
        local_18 = 148.0 / local_14;
        local_a0 = 240.0 / local_a4;
        local_10 = 222.0 / local_14;
        local_b0 = 277.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00490b10` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00490b10(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -111.0;
    local_b4 = -111.0;
    local_b0 = 222.0 + -111.0;
    local_10 = 222.0 + -111.0;
    local_1c = 237.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 460.0 / local_18;
    local_b8 = 223.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    uvar2 = i32::from(rng.next_u15());
    local_8 = ((uvar2 % 5) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_004905d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004905d0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -134.0;
    local_b4 = -88.0;
    local_b0 = 268.0 + -134.0;
    local_10 = 176.0 + -88.0;
    local_1c = 460.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 729.0 / local_18;
    local_b8 = 177.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    uvar2 = i32::from(rng.next_u15());
    local_8 = ((uvar2 % 5) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_0048f610` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048f610(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -118.0;
    local_b4 = -118.0;
    local_b0 = 236.0 + -118.0;
    local_10 = 236.0 + -118.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 237.0 / local_18;
    local_b8 = 237.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    uvar2 = i32::from(rng.next_u15());
    local_8 = ((uvar2 % 5) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0048fb50` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0048fb50(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -12.0;
    local_b4 = -78.0;
    local_b0 = 24.0 + -12.0;
    local_10 = 102.0 + -78.0;
    local_1c = 729.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 754.0 / local_18;
    local_b8 = 103.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    uvar2 = i32::from(rng.next_u15());
    local_8 = ((uvar2 % 5) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_00490090` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00490090(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -12.0;
    local_b4 = -68.0;
    local_b0 = 24.0 + -12.0;
    local_10 = 92.0 + -68.0;
    local_1c = 754.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 779.0 / local_18;
    local_b8 = 93.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    uvar2 = i32::from(rng.next_u15());
    local_8 = ((uvar2 % 5) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0 - local_8],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_004915f0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004915f0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = -36.5;
    local_ac = -36.5;
    local_a8 = 73.0 + -36.5;
    local_c = 73.0 + -36.5;
    local_18 = 0.0 / local_14;
    local_a0 = 277.0 / local_a4;
    local_10 = 74.0 / local_14;
    local_b0 = 351.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0069d9a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0069d9a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -305.5;
    local_b4 = 0.0;
    local_b0 = 611.0 + -305.5;
    local_10 = 544.0 + 0.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 612.0 / local_18;
    local_b8 = 545.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_006a77d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_006a77d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -305.5;
    local_b4 = 0.0;
    local_b0 = 611.0 + -305.5;
    local_10 = 544.0 + 0.0;
    local_1c = 611.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = -1.0 / local_18;
    local_b8 = 545.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00491b00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00491b00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar3: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = ((param_4 * 5) as f32) + -98.0;
    local_ac = -23.5 - ((param_4 << 1) as f32);
    local_a8 = (local_1c + 166.0) - ((param_4 * 10) as f32);
    local_c = local_ac + 47.0 + ((param_4 << 2) as f32);
    local_18 = 880.5 / local_14;
    local_10 = 1017.5 / local_14;
    uvar3 = param_4 % 2;
    local_b0 = 300.5;
    local_a0 = 348.5;
    if uvar3 == 0 {
        local_b0 = 348.5;
        local_a0 = 300.5;
    }
    local_a0 = local_a0 / local_a4;
    local_b0 = local_b0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_004939d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004939d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = (1.0 - param_3 * 0.005) * -50.0;
    local_b4 = (1.0 - param_3 * 0.005) * -25.0;
    local_b0 = (1.0 - param_3 * 0.005) * 168.0 + local_20;
    local_10 = (1.0 - param_3 * 0.005) * 50.0 + local_b4;
    local_1c = 780.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 855.0 / local_18;
    local_b8 = 19.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uvar4 = param_4 % 2;
    if uvar4 == 0 {
        uv = [
            [local_1c, local_a8],
            [local_14, local_a8],
            [local_1c, local_b8],
            [local_14, local_b8],
        ];
    } else {
        uv = [
            [local_1c, local_b8],
            [local_14, local_b8],
            [local_1c, local_a8],
            [local_14, local_a8],
        ];
    }
    local_8 = 0.0;
    if param_4 < 5 {
        local_8 = 1.0 - (param_4 as f32) * 0.2;
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color: [param_6 - local_8, param_7 - local_8, param_8 - local_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_0070bce0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0070bce0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -150.0;
    local_b4 = 0.0;
    local_b0 = 299.0 + -150.0;
    local_10 = 453.0 + 0.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 300.0 / local_18;
    local_b8 = 454.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00715d40` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00715d40(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -150.0;
    local_b4 = 0.0;
    local_b0 = 299.0 + -150.0;
    local_10 = 453.0 + 0.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 300.0 / local_18;
    local_b8 = 454.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_004920a0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004920a0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -111.5;
    local_ac = (1.0 - param_3 * 0.005) * -41.5;
    local_a8 = (1.0 - param_3 * 0.005) * 223.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 83.0 + local_ac;
    if param_4 < 2 {
        local_18 = 0.5 / local_14;
        local_a0 = 0.5 / local_a4;
        local_10 = 224.5 / local_14;
        local_b0 = 84.5 / local_a4;
    } else if param_4 < 4 {
        local_18 = 224.5 / local_14;
        local_a0 = 0.5 / local_a4;
        local_10 = 448.5 / local_14;
        local_b0 = 84.5 / local_a4;
    } else if param_4 < 6 {
        local_18 = 448.5 / local_14;
        local_a0 = 0.5 / local_a4;
        local_10 = 672.5 / local_14;
        local_b0 = 84.5 / local_a4;
    } else if param_4 < 8 {
        local_18 = 672.5 / local_14;
        local_a0 = 0.5 / local_a4;
        local_10 = 896.5 / local_14;
        local_b0 = 84.5 / local_a4;
    } else if 7 < param_4 {
        local_18 = 0.5 / local_14;
        local_a0 = 84.5 / local_a4;
        local_10 = 224.5 / local_14;
        local_b0 = 168.5 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    if param_5 <= 0.0 {
        uv = [
            [local_10, local_a0],
            [local_18, local_a0],
            [local_10, local_b0],
            [local_18, local_b0],
        ];
    } else {
        uv = [
            [local_10, local_b0],
            [local_18, local_b0],
            [local_10, local_a0],
            [local_18, local_a0],
        ];
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_004946e0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_004946e0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -150.0;
    local_ac = (1.0 - param_3 * 0.005) * -150.0;
    local_a8 = (1.0 - param_3 * 0.005) * 300.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 300.0 + local_ac;
    local_a0 = 403.5 / local_a4;
    local_b0 = 528.5 / local_a4;
    local_18 = 679.5 / local_14;
    local_10 = 804.5 / local_14;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Haze,
    })
}

/// Transcrit de `FUN_0076cae0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0076cae0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -190.0;
    local_b4 = 0.0;
    local_b0 = 379.0 + -190.0;
    local_10 = 532.0 + 0.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 380.0 / local_18;
    local_b8 = 533.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00777070` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00777070(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -190.0;
    local_b4 = 0.0;
    local_b0 = 379.0 + -190.0;
    local_10 = 532.0 + 0.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 380.0 / local_18;
    local_b8 = 533.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00492dc0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00492dc0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -42.0;
    local_ac = (1.0 - param_3 * 0.005) * -84.0;
    local_a8 = (1.0 - param_3 * 0.005) * 84.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 168.0 + local_ac;
    uvar2 = param_4 % 2;
    local_18 = 981.0;
    local_10 = 1024.0;
    if uvar2 == 0 {
        local_18 = 938.0;
        local_10 = 981.0;
    }
    local_10 = local_10 / local_14;
    local_18 = local_18 / local_14;
    local_a0 = 158.0 / local_a4;
    local_b0 = 233.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    if 0.0 <= param_5 {
        uv = [
            [local_10, local_a0],
            [local_18, local_a0],
            [local_10, local_b0],
            [local_18, local_b0],
        ];
    } else {
        uv = [
            [local_18, local_a0],
            [local_10, local_a0],
            [local_18, local_b0],
            [local_10, local_b0],
        ];
    }
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_00493410` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00493410(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5e);
    let mut local_10: i32 = 0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: i32 = 0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -1.0 - param_5;
    local_b4 = -1.0 - param_5;
    local_b0 = param_5 + param_5 + local_20 + 2.0;
    local_c = param_5 + param_5 + local_b4 + 2.0;
    local_10 = (param_4 as f64 * 0.5) as i32;
    local_10 = local_10 % 6;
    local_bc = (param_4 as f64 * 0.5) as i32;
    local_bc = local_bc / 6;
    local_1c = (((local_10 * 0xa0) as f32) + 0.0) / local_18;
    local_a8 = (((local_bc * 0xa0) as f32) + 0.0) / local_ac;
    local_14 = (((local_10 * 0xa0) as f32) + 160.0) / local_18;
    local_b8 = (((local_bc * 0xa0) as f32) + 160.0) / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_c],
        [local_b0, local_c],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5e,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Veil,
    })
}

/// Transcrit de `FUN_00494000` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00494000(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    let mut blend_src = 0;
    let mut blend_dst = 0;
    let mut color = [0.0_f32; 4];
    local_1c = sheet_w;
    local_ac = sheet_h;
    local_18 = param_3 - (param_2 - 60.0);
    local_24 = -340.0;
    local_b4 = -local_18 * 0.5;
    local_b0 = 400.0 + -340.0;
    local_10 = local_b4 + local_18;
    local_a8 = 239.0 / local_ac;
    local_b8 = 364.0 / local_ac;
    if param_5 < 0.0 {
        uvar4 = param_4 % 4;
        local_20 = 304.0;
        local_14 = 405.0;
        if uvar4 < 2 {
            local_20 = 102.0;
            local_14 = 203.0;
        }
        local_14 = local_14 / local_1c;
        local_20 = local_20 / local_1c;
        blend_dst = 4;
        blend_src = 1;
    } else {
        uvar4 = param_4 % 4;
        local_20 = 203.0;
        local_14 = 304.0;
        if uvar4 < 2 {
            local_20 = 1.0;
            local_14 = 102.0;
        }
        local_14 = local_14 / local_1c;
        local_20 = local_20 / local_1c;
        blend_src = 3;
        blend_dst = 5;
    }
    let corners = [
        [local_24, local_b4],
        [local_b0, local_b4],
        [local_24, local_10],
        [local_b0, local_10],
    ];
    uvar4 = param_4 % 8;
    if uvar4 < 4 {
        uv = [
            [local_20, local_a8],
            [local_14, local_a8],
            [local_20, local_b8],
            [local_14, local_b8],
        ];
    } else {
        uv = [
            [local_20, local_b8],
            [local_14, local_b8],
            [local_20, local_a8],
            [local_14, local_a8],
        ];
    }
    local_8 = 0.0;
    if param_4 < 5 {
        local_8 = 1.0 - (param_4 as f32) * 0.2;
    }
    color = [param_6 - local_8, param_7 - local_8, param_8 - local_8, 1.0];
    let corners = rotate(
        corners,
        param_5 * 0.017453292,
        [param_1, local_18 * 0.5 + ((param_2) - 60.0)],
    );
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color,
        blend: blend_of(blend_src, blend_dst)?,
    })
}

/// Transcrit de `FUN_0088ce00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088ce00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: i32,
    param_2: f32,
    param_3: f32,
    param_4: f32,
    param_5: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_2 - (1.0 - param_4 * 0.005) * 31.0;
    local_2c = (param_3 + param_4) - (1.0 - param_4 * 0.005) * 46.0;
    local_28 = (1.0 - param_4 * 0.005) * 62.0 + local_1c;
    local_c = (1.0 - param_4 * 0.005) * 66.0 + local_2c;
    local_20 = 53.0 / local_24;
    local_30 = 120.0 / local_24;
    dat_008feca8 = param_5 % 0xf;
    if (dat_008feca8 < 3) || (param_1 == 1) {
        local_18 = 540.0 / local_14;
        local_10 = 603.0 / local_14;
    } else if dat_008feca8 < 6 {
        local_18 = 666.0 / local_14;
        local_10 = 729.0 / local_14;
    } else if dat_008feca8 < 9 {
        local_18 = 666.0 / local_14;
        local_10 = 729.0 / local_14;
    } else if dat_008feca8 < 0xc {
        local_18 = 729.0 / local_14;
        local_10 = 792.0 / local_14;
    } else {
        local_18 = 792.0 / local_14;
        local_10 = 855.0 / local_14;
    }
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0088d2c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088d2c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_34: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_28 = sheet_h;
    local_20 = param_1 - 26.5;
    local_30 = param_2 - 54.0;
    local_2c = local_20 + 53.0;
    local_10 = local_30 + 51.0;
    local_24 = 0.0 / local_28;
    local_34 = 52.0 / local_28;
    local_1c = 900.0 / local_18;
    local_14 = 954.0 / local_18;
    let corners = [
        [local_20, local_30],
        [local_2c, local_30],
        [local_20, local_10],
        [local_2c, local_10],
    ];
    uv = [
        [local_1c, local_24],
        [local_14, local_24],
        [local_1c, local_34],
        [local_14, local_34],
    ];
    dat_008feca8 = param_4 % 0x28;
    if dat_008feca8 < 0x14 {
        local_8 = (dat_008feca8 as f32) * 0.05;
    } else {
        local_8 = 1.0 - ((dat_008feca8 + -0x14) as f32) * 0.05;
    }
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [1.0, 1.0 - local_8, 1.0 - local_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0088df50` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088df50(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5f);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -70.0;
    local_ac = 0.0;
    local_a8 = (1.0 - param_3 * 0.005) * 70.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 186.0 + 0.0;
    uvar2 = i32::from(rng.next_u15());
    dat_008feca8 = (uvar2 % 6);
    local_a0 = 19.0 / local_a4;
    local_b0 = 113.0 / local_a4;
    if dat_008feca8 < 2 {
        local_18 = 780.0 / local_14;
        local_10 = 816.0 / local_14;
    } else if dat_008feca8 < 4 {
        local_18 = 816.0 / local_14;
        local_10 = 852.0 / local_14;
    } else {
        local_18 = 852.0 / local_14;
        local_10 = 888.0 / local_14;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(
        corners,
        (param_4 as f32) * 15.0 * 0.017453292,
        [param_1, param_2 + param_3],
    );
    Some(GameSprite {
        slot: 0x5f,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0088db00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088db00(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_24: f32 = 0.0;
    let mut local_28: f32 = 0.0;
    let mut local_2c: f32 = 0.0;
    let mut local_30: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_24 = sheet_h;
    local_1c = param_1 - (1.0 - param_3 * 0.005) * 39.0;
    local_2c = (param_2 + param_3) - (1.0 - param_3 * 0.005) * 55.0;
    local_28 = (1.0 - param_3 * 0.005) * 78.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 75.0 + local_2c;
    local_20 = 277.0 / local_24;
    local_30 = 353.0 / local_24;
    dat_008feca8 = param_4 % 6;
    local_18 = (((dat_008feca8 * 0x4f) as f32) + 74.0) / local_14;
    local_10 = (((dat_008feca8 * 0x4f) as f32) + 153.0) / local_14;
    let corners = [
        [local_1c, local_2c],
        [local_28, local_2c],
        [local_1c, local_c],
        [local_28, local_c],
    ];
    uv = [
        [local_18, local_20],
        [local_10, local_20],
        [local_18, local_30],
        [local_10, local_30],
    ];
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0088eff0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088eff0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a8 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -59.0;
    local_b0 = (1.0 - param_3 * 0.005) * -45.5;
    local_ac = (1.0 - param_3 * 0.005) * 118.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 91.0 + local_b0;
    local_a0 = 353.0 / local_a8;
    local_b4 = 445.0 / local_a8;
    dat_008feca8 = (param_4 / 2) % 6;
    if dat_008feca8 < 0 {
        dat_008feca8 = -dat_008feca8;
    }
    local_18 = (((dat_008feca8 * 0x77) as f32) + 0.0) / local_14;
    local_10 = (((dat_008feca8 * 0x77) as f32) + 119.0) / local_14;
    let corners = [
        [local_1c, local_b0],
        [local_ac, local_b0],
        [local_1c, local_c],
        [local_ac, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b4],
        [local_10, local_b4],
    ];
    if 320.0 <= param_1 {
        local_a4 = 180.0;
    } else {
        local_a4 = 0.0;
    }
    let corners = rotate(
        corners,
        local_a4 * 0.017453292,
        [param_1, param_2 + param_3],
    );
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_0088f5d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088f5d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    mut param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: f32 = 0.0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_b0 = sheet_h;
    local_20 = (1.0 - param_3 * 0.005) * 50.0;
    local_b8 = (1.0 - param_3 * 0.005) * -20.0;
    local_b4 = (1.0 - param_3 * 0.005) * 679.0 + local_20;
    local_10 = (1.0 - param_3 * 0.005) * 40.0 + local_b8;
    if param_4 < 0 {
        param_4 = -param_4;
    }
    dat_008feca8 = param_4 % 0xc;
    if dat_008feca8 < 2 {
        local_1c = 0.0 / local_18;
        local_a8 = 889.0 / local_b0;
        local_14 = 680.0 / local_18;
        local_bc = 930.0 / local_b0;
    } else if dat_008feca8 < 4 {
        local_1c = 0.0 / local_18;
        local_a8 = 848.0 / local_b0;
        local_14 = 680.0 / local_18;
        local_bc = 889.0 / local_b0;
    } else if dat_008feca8 < 6 {
        local_1c = 0.0 / local_18;
        local_a8 = 807.0 / local_b0;
        local_14 = 680.0 / local_18;
        local_bc = 848.0 / local_b0;
    } else if dat_008feca8 < 8 {
        local_1c = 0.0 / local_18;
        local_a8 = 766.0 / local_b0;
        local_14 = 680.0 / local_18;
        local_bc = 807.0 / local_b0;
    } else if dat_008feca8 < 10 {
        local_1c = 0.0 / local_18;
        local_a8 = 725.0 / local_b0;
        local_14 = 680.0 / local_18;
        local_bc = 766.0 / local_b0;
    } else if 9 < dat_008feca8 {
        local_1c = 0.0 / local_18;
        local_a8 = 684.0 / local_b0;
        local_14 = 680.0 / local_18;
        local_bc = 725.0 / local_b0;
    }
    let corners = [
        [local_20, local_b8],
        [local_b4, local_b8],
        [local_20, local_10],
        [local_b4, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_bc],
        [local_14, local_bc],
    ];
    local_8 = param_3 * 0.01;
    if 320.0 <= param_1 {
        local_ac = 180.0;
    } else {
        local_ac = 0.0;
    }
    let corners = rotate(
        corners,
        local_ac * 0.017453292,
        [param_1, param_2 + param_3],
    );
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [-local_8, 1.0, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0088fd00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088fd00(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: f32 = 0.0;
    let mut local_c0: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_b0 = sheet_h;
    uvar2 = i32::from(rng.next_u15());
    local_bc = ((uvar2 % 0x1e) as f32) - 20.0;
    local_20 = (1.0 - param_3 * 0.005) * -10.0;
    local_b8 = (1.0 - param_3 * 0.005) * -24.0 - local_bc;
    local_b4 = (1.0 - param_3 * 0.005) * 668.0 + local_20;
    local_10 = local_bc + local_bc + (1.0 - param_3 * 0.005) * 48.0 + local_b8;
    local_1c = 350.0 / local_18;
    local_a8 = 560.0 / local_b0;
    local_14 = 685.0 / local_18;
    local_c0 = 585.0 / local_b0;
    let corners = [
        [local_20, local_b8],
        [local_b4, local_b8],
        [local_20, local_10],
        [local_b4, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_c0],
        [local_14, local_c0],
    ];
    local_8 = 0.0;
    if 320.0 <= param_1 {
        local_ac = 180.0;
    } else {
        local_ac = 0.0;
    }
    let corners = rotate(
        corners,
        local_ac * 0.017453292,
        [param_1, param_2 + param_3],
    );
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [1.0, 1.0 + 0.0, 1.0 + 0.0, 1.0],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_008902d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008902d0(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: f32,
    param_2: f32,
    param_3: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: f32 = 0.0;
    let mut local_c0: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_b0 = sheet_h;
    uvar2 = i32::from(rng.next_u15());
    local_bc = ((uvar2 % 10) as f32) - 5.0;
    local_20 = (1.0 - param_3 * 0.005) * 30.0;
    local_b8 = (1.0 - param_3 * 0.005) * -24.0 - local_bc;
    local_b4 = (1.0 - param_3 * 0.005) * 668.0 + local_20;
    local_10 = local_bc + local_bc + (1.0 - param_3 * 0.005) * 48.0 + local_b8;
    local_1c = 350.0 / local_18;
    local_a8 = 560.0 / local_b0;
    local_14 = 685.0 / local_18;
    local_c0 = 585.0 / local_b0;
    let corners = [
        [local_20, local_b8],
        [local_b4, local_b8],
        [local_20, local_10],
        [local_b4, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_c0],
        [local_14, local_c0],
    ];
    local_8 = param_3 * 0.005;
    if 320.0 <= param_1 {
        local_ac = 180.0;
    } else {
        local_ac = 0.0;
    }
    let corners = rotate(corners, local_ac * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [1.0 + local_8, 0.6 + local_8, 0.2 + local_8, 1.0 + local_8],
        blend: Blend::Glow,
    })
}

/// Transcrit de `FUN_008908b0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008908b0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    mut param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5a);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (1.0 - param_3 * 0.005) * -60.0;
    local_ac = (1.0 - param_3 * 0.005) * -120.0;
    local_a8 = (1.0 - param_3 * 0.005) * 120.0 + local_1c;
    local_c = (1.0 - param_3 * 0.005) * 240.0 + local_ac;
    if param_4 < 0 {
        param_4 = -param_4;
    }
    dat_008feca8 = param_4 % 0xc;
    if dat_008feca8 < 3 {
        local_18 = 0.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 49.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 4 {
        local_18 = 49.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 98.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 5 {
        local_18 = 98.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 147.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 6 {
        local_18 = 147.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 196.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 7 {
        local_18 = 196.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 245.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 8 {
        local_18 = 245.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 294.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 9 {
        local_18 = 294.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 343.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 10 {
        local_18 = 343.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 392.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if dat_008feca8 < 0xb {
        local_18 = 392.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 441.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    } else if 10 < dat_008feca8 {
        local_18 = 441.0 / local_14;
        local_a0 = 910.0 / local_a4;
        local_10 = 490.0 / local_14;
        local_b0 = 1007.0 / local_a4;
    }
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x5a,
        corners,
        uv,
        color: [1.0, 0.4, 0.1, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_008910d0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_008910d0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5d);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut local_bc: f32 = 0.0;
    let mut dat_008feca8: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_b0 = sheet_h;
    local_20 = (1.0 - param_3 * 0.005) * -59.0;
    local_b8 = (1.0 - param_3 * 0.005) * -45.5;
    local_b4 = (1.0 - param_3 * 0.005) * 118.0 + local_20;
    local_10 = (1.0 - param_3 * 0.005) * 91.0 + local_b8;
    local_a8 = 353.0 / local_b0;
    local_bc = 445.0 / local_b0;
    dat_008feca8 = (param_4 / 2) % 6;
    if dat_008feca8 < 0 {
        dat_008feca8 = -dat_008feca8;
    }
    local_1c = (((dat_008feca8 * 0x77) as f32) + 0.0) / local_18;
    local_14 = (((dat_008feca8 * 0x77) as f32) + 119.0) / local_18;
    let corners = [
        [local_20, local_b8],
        [local_b4, local_b8],
        [local_20, local_10],
        [local_b4, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_bc],
        [local_14, local_bc],
    ];
    local_8 = 1.0 - (param_4 as f32) * 0.05;
    if 320.0 <= param_1 {
        local_ac = 180.0;
    } else {
        local_ac = 0.0;
    }
    let corners = rotate(
        corners,
        local_ac * 0.017453292,
        [param_1, param_2 + param_3],
    );
    Some(GameSprite {
        slot: 0x5d,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_007cd0c0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_007cd0c0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0xf);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -305.0;
    local_b4 = 30.0;
    local_b0 = 611.0 + -305.0;
    local_10 = 544.0 + 30.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 612.0 / local_18;
    local_b8 = 545.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_1c, local_a8],
        [local_14, local_a8],
        [local_1c, local_b8],
        [local_14, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0xf,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_007d6ed0` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_007d6ed0(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_4: i32,
    param_5: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x23);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = -305.0;
    local_b4 = 30.0;
    local_b0 = 611.0 + -305.0;
    local_10 = 544.0 + 30.0;
    local_1c = 0.0 / local_18;
    local_a8 = 0.0 / local_ac;
    local_14 = 612.0 / local_18;
    local_b8 = 545.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uv = [
        [local_14, local_a8],
        [local_1c, local_a8],
        [local_14, local_b8],
        [local_1c, local_b8],
    ];
    local_8 = ((param_4 + -0x28) as f32) * 0.1;
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2 + param_3]);
    Some(GameSprite {
        slot: 0x23,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0 - local_8],
        blend: Blend::Normal,
    })
}

/// Transcrit de `FUN_00495180` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_00495180(
    size: impl Fn(u8) -> [f32; 2],
    param_1: f32,
    param_2: f32,
    param_3: f32,
    param_5: f32,
    param_6: f32,
    param_7: f32,
    param_8: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5b);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = 0.0;
    local_ac = param_3 / 4.0 + -2.5;
    local_a8 = 1200.0 + 0.0;
    local_c = (local_ac + 5.0) - param_3 / 2.0;
    local_18 = 0.0 / local_14;
    local_a0 = 530.0 / local_a4;
    local_10 = 305.0 / local_14;
    local_b0 = 536.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, param_5 * 0.017453292, [param_1, param_2]);
    Some(GameSprite {
        slot: 0x5b,
        corners,
        uv,
        color: [param_6, param_7, param_8, 1.0],
        blend: Blend::Add,
    })
}

/// Transcrit de `FUN_0088e500` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088e500(
    size: impl Fn(u8) -> [f32; 2],
    param_1: i32,
    param_2: i32,
    param_3: i32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_a0: f32 = 0.0;
    let mut local_a4: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_c: f32 = 0.0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_14 = sheet_w;
    local_a4 = sheet_h;
    local_1c = (param_1 as f32);
    local_ac = (param_2 as f32);
    local_a8 = (param_3 as f32);
    local_c = (param_4 as f32);
    local_18 = 350.0 / local_14;
    local_a0 = 585.0 / local_a4;
    local_10 = 449.0 / local_14;
    local_b0 = 684.0 / local_a4;
    let corners = [
        [local_1c, local_ac],
        [local_a8, local_ac],
        [local_1c, local_c],
        [local_a8, local_c],
    ];
    uv = [
        [local_18, local_a0],
        [local_10, local_a0],
        [local_18, local_b0],
        [local_10, local_b0],
    ];
    let corners = rotate(corners, 0.0, [param_5, param_6]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [1.0, 1.0, 1.0, 1.0],
        blend: Blend::Darken,
    })
}

/// Transcrit de `FUN_0088ea00` par `Tools/gen_game_sprites.py`.
#[allow(
    clippy::excessive_precision,
    clippy::collapsible_else_if,
    clippy::assign_op_pattern,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    clippy::blocks_in_conditions,
    unused_assignments,
    unused_mut,
    unused_parens,
    unused_variables
)]
pub fn sprite_0088ea00(
    size: impl Fn(u8) -> [f32; 2],
    rng: &Rng,
    param_1: i32,
    param_2: i32,
    param_3: i32,
    param_4: i32,
    param_5: f32,
    param_6: f32,
) -> Option<GameSprite> {
    let [sheet_w, sheet_h] = size(0x5c);
    let mut local_10: f32 = 0.0;
    let mut local_14: f32 = 0.0;
    let mut local_18: f32 = 0.0;
    let mut local_1c: f32 = 0.0;
    let mut local_20: f32 = 0.0;
    let mut local_8: f32 = 0.0;
    let mut local_a8: f32 = 0.0;
    let mut local_ac: f32 = 0.0;
    let mut local_b0: f32 = 0.0;
    let mut local_b4: f32 = 0.0;
    let mut local_b8: f32 = 0.0;
    let mut uvar2: i32 = 0;
    let mut uvar4: i32 = 0;
    let mut uv = [[0.0_f32; 2]; 4];
    local_18 = sheet_w;
    local_ac = sheet_h;
    local_20 = (param_1 as f32);
    local_b4 = (param_2 as f32) - ((param_4 - param_2) as f32) * 0.2;
    local_b0 = (param_3 as f32);
    local_10 = (param_4 as f32);
    local_1c = 680.0 / local_18;
    local_a8 = 794.0 / local_ac;
    local_14 = 791.0 / local_18;
    local_b8 = 930.0 / local_ac;
    let corners = [
        [local_20, local_b4],
        [local_b0, local_b4],
        [local_20, local_10],
        [local_b0, local_10],
    ];
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 2;
    if uvar4 == 0 {
        uv = [
            [local_1c, local_a8],
            [local_14, local_a8],
            [local_1c, local_b8],
            [local_14, local_b8],
        ];
    } else {
        uv = [
            [local_14, local_a8],
            [local_1c, local_a8],
            [local_14, local_b8],
            [local_1c, local_b8],
        ];
    }
    uvar2 = i32::from(rng.next_u15());
    uvar4 = uvar2 % 8;
    local_8 = (uvar4 as f32) * 0.1;
    let corners = rotate(corners, 0.0, [param_5, param_6]);
    Some(GameSprite {
        slot: 0x5c,
        corners,
        uv,
        color: [1.0, 0.7, 0.2, 1.0 - local_8],
        blend: Blend::Add,
    })
}
