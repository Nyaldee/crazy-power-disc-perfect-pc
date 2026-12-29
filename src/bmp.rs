//! Décodeur BMP : les images du jeu (`cpdp_data/*.ghp`, une fois
//! déobfusquées par [`crate::data`]) sont des bitmaps Windows. Le jeu les
//! charge en texture Direct3D avec le vert `0x00FF00` comme couleur
//! transparente (color-key `0xFF00FF00` passé à D3DX, `FUN_0040ae80`) : on
//! reproduit ça en changeant les pixels verts purs en noir transparent.
//!
//! Formats rencontrés dans le jeu (recensés sur les 123 `.ghp`) : 8 bits
//! palettisés (la majorité), 24 bits, et 4 bits. Sans compression (BI_RGB).

/// Le vert pur rendu transparent, comme le color-key du jeu.
const COLOR_KEY: [u8; 3] = [0, 255, 0];

/// Une image décodée, en RGBA (une ligne du haut vers le bas).
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Décode un BMP (déjà déobfusqué) en RGBA. Le vert pur devient transparent.
pub fn decode(b: &[u8]) -> Result<Image, String> {
    if b.len() < 54 || &b[0..2] != b"BM" {
        return Err("en-tête BMP absent".into());
    }
    let pixels_off = u32(b, 0x0A) as usize; // bfOffBits
    let header = u32(b, 0x0E); // taille de BITMAPINFOHEADER
    let width = i32(b, 0x12);
    let height_signed = i32(b, 0x16);
    let bits = u16(b, 0x1C);
    let compression = u32(b, 0x1E);
    if compression != 0 {
        return Err(format!("compression BMP {compression} non gérée"));
    }
    if width <= 0 || height_signed == 0 {
        return Err("dimensions BMP invalides".into());
    }
    let width = width as u32;
    // Hauteur négative = lignes stockées du haut vers le bas.
    let top_down = height_signed < 0;
    let height = height_signed.unsigned_abs();

    // Palette (BGRA) pour les formats indexés, juste après l'en-tête.
    let palette_off = 14 + header as usize;
    let mut clr_used = u32(b, 0x2E) as usize;
    if clr_used == 0 && bits <= 8 {
        clr_used = 1 << bits;
    }
    let palette: Vec<[u8; 3]> = (0..clr_used)
        .map(|i| {
            let o = palette_off + i * 4;
            // Stockés en B, G, R, (réservé) → on garde R, G, B.
            if o + 2 < b.len() {
                [b[o + 2], b[o + 1], b[o]]
            } else {
                [0, 0, 0]
            }
        })
        .collect();

    // Lignes alignées sur 4 octets.
    let row_bytes = (width as usize * bits as usize).div_ceil(32) * 4;
    let mut rgba = vec![0u8; width as usize * height as usize * 4];

    for y in 0..height as usize {
        // Ligne source : du bas vers le haut sauf si top_down.
        let src_row = if top_down { y } else { height as usize - 1 - y };
        let row = pixels_off + src_row * row_bytes;
        if row + row_bytes > b.len() {
            return Err("données de pixels BMP tronquées".into());
        }
        for x in 0..width as usize {
            let rgb = match bits {
                24 => {
                    let o = row + x * 3;
                    [b[o + 2], b[o + 1], b[o]]
                }
                8 => palette
                    .get(b[row + x] as usize)
                    .copied()
                    .unwrap_or([0, 0, 0]),
                4 => {
                    let byte = b[row + x / 2];
                    let idx = if x & 1 == 0 { byte >> 4 } else { byte & 0x0F };
                    palette.get(idx as usize).copied().unwrap_or([0, 0, 0])
                }
                other => return Err(format!("{other} bits par pixel non gérés")),
            };
            // D3DX remplace le color-key par du noir transparent : les
            // mélanges qui ne pèsent pas la source par son alpha (la lueur du
            // disque, `src·src + dst`) n'y ajoutent ainsi rien.
            let o = (y * width as usize + x) * 4;
            let pixel = if rgb == COLOR_KEY {
                [0; 4]
            } else {
                [rgb[0], rgb[1], rgb[2], 255]
            };
            rgba[o..o + 4].copy_from_slice(&pixel);
        }
    }

    Ok(Image {
        width,
        height,
        rgba,
    })
}
