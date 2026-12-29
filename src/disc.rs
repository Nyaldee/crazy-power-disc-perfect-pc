//! Lecture des assets depuis l'image CD du jeu (même principe que Dokuro-chan,
//! qui lit l'ISO du joueur) : le joueur fournit **un fichier**, l'image `.bin`
//! (MODE2/2352), au lieu d'un dossier extrait.
//!
//! L'image contient l'installeur `CPDP_MBB.EXE`, un **SFX ZIP**, qui contient
//! `CPDP&MBB2/game_data/cpdp_data/<...>`. On lit une entrée nommée sans tout
//! extraire : ISO9660 pour situer l'installeur, puis le ZIP pour l'entrée
//! (deflate décompressé par `miniz_oxide`). La déobfuscation `-100` est faite
//! par-dessus, dans [`crate::data`].

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Secteur physique d'un CD MODE2/2352.
const SECTOR: u64 = 2352;
/// Données utilisateur d'un secteur Mode 2 Forme 1 : 2048 octets…
const USER: usize = 2048;
/// …après 12 octets de synchro, 4 d'en-tête, 8 de sous-en-tête.
const HEADER: u64 = 24;

fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.to_string())
}

/// L'image CD ouverte, vue comme le fichier logique de l'installeur : le
/// premier secteur (LBA) de `CPDP_MBB.EXE` et sa taille.
struct Disc {
    file: File,
    base_lba: u64,
    size: u64,
}

impl Disc {
    /// `len` octets à l'offset `off` **dans l'installeur** (à travers les
    /// secteurs), en une seule lecture du fichier.
    fn read(&mut self, off: u64, len: usize) -> io::Result<Vec<u8>> {
        if len == 0 {
            return Ok(Vec::new());
        }
        if off + len as u64 > self.size {
            return Err(invalid("lecture hors de l'installeur"));
        }
        let first = off / USER as u64;
        let last = (off + len as u64 - 1) / USER as u64;
        let nsec = (last - first + 1) as usize;
        let mut raw = vec![0u8; nsec * SECTOR as usize];
        self.file
            .seek(SeekFrom::Start((self.base_lba + first) * SECTOR))?;
        self.file.read_exact(&mut raw)?;
        let mut user = Vec::with_capacity(nsec * USER);
        for s in 0..nsec {
            let b = s * SECTOR as usize + HEADER as usize;
            user.extend_from_slice(&raw[b..b + USER]);
        }
        let start = (off % USER as u64) as usize;
        Ok(user[start..start + len].to_vec())
    }
}

/// Une entrée du ZIP : méthode (0 stockée, 8 deflate), taille compressée,
/// position de son en-tête local dans l'installeur.
#[derive(Clone, Copy)]
struct Entry {
    method: u16,
    comp_size: u64,
    local: u64,
}

/// L'image CD et l'index du ZIP de l'installeur.
pub struct Archive {
    disc: Disc,
    /// Par chemin en minuscules : comme sous Windows, la casse ne compte pas
    /// (le jeu demande `W_00_2.ghp`, le disque contient `w_00_2.ghp`).
    entries: HashMap<String, Entry>,
}

impl Archive {
    /// Ouvre l'image `.bin`, trouve l'installeur, indexe son ZIP.
    pub fn open(bin: &Path) -> io::Result<Archive> {
        let mut file = File::open(bin)?;
        let (base_lba, size) = find_installer(&mut file)?;
        let mut disc = Disc {
            file,
            base_lba,
            size,
        };
        let entries = index_zip(&mut disc)?;
        Ok(Archive { disc, entries })
    }

    /// Y a-t-il cette entrée ZIP ?
    pub fn has(&self, path: &str) -> bool {
        self.entries.contains_key(&path.to_ascii_lowercase())
    }

    /// Les octets d'une entrée ZIP (décompressés), sans déobfuscation.
    pub fn read(&mut self, path: &str) -> io::Result<Vec<u8>> {
        let entry = *self
            .entries
            .get(&path.to_ascii_lowercase())
            .ok_or_else(|| invalid(&format!("entrée absente : {path}")))?;
        // En-tête local : longueurs du nom et de l'extra, puis les données.
        let lh = self.disc.read(entry.local, 30)?;
        if &lh[0..4] != b"PK\x03\x04" {
            return Err(invalid("en-tête local ZIP invalide"));
        }
        let data = entry.local + 30 + u64::from(u16le(&lh, 26)) + u64::from(u16le(&lh, 28));
        let comp = self.disc.read(data, entry.comp_size as usize)?;
        match entry.method {
            0 => Ok(comp),
            8 => miniz_oxide::inflate::decompress_to_vec(&comp)
                .map_err(|_| invalid("deflate illisible")),
            m => Err(invalid(&format!("compression ZIP {m} non gérée"))),
        }
    }
}

/// Trouve `CPDP_MBB.EXE` dans l'ISO9660 : son LBA et sa taille.
fn find_installer(file: &mut File) -> io::Result<(u64, u64)> {
    let read_sector = |file: &mut File, lba: u64| -> io::Result<[u8; USER]> {
        let mut raw = [0u8; USER];
        file.seek(SeekFrom::Start(lba * SECTOR + HEADER))?;
        file.read_exact(&mut raw)?;
        Ok(raw)
    };
    // Descripteur de volume primaire au secteur 16 ; racine à l'offset 156.
    let pvd = read_sector(file, 16)?;
    if &pvd[1..6] != b"CD001" {
        return Err(invalid("pas une image ISO9660 (CD001 absent)"));
    }
    let root_lba = u64::from(u32le(&pvd, 158));
    let root_size = u64::from(u32le(&pvd, 166));

    let sectors = root_size.div_ceil(USER as u64);
    let mut dir = Vec::new();
    for i in 0..sectors {
        dir.extend_from_slice(&read_sector(file, root_lba + i)?);
    }

    let mut p = 0usize;
    while p < root_size as usize {
        let len = dir[p] as usize;
        if len == 0 {
            // Reste du secteur : bourrage, on saute au secteur suivant.
            p = (p / USER + 1) * USER;
            continue;
        }
        let nlen = dir[p + 32] as usize;
        let name = &dir[p + 33..p + 33 + nlen];
        // Nom ISO : majuscules, suffixe « ;1 ».
        if name.split(|&c| c == b';').next() == Some(b"CPDP_MBB.EXE") {
            return Ok((
                u64::from(u32le(&dir, p + 2)),
                u64::from(u32le(&dir, p + 10)),
            ));
        }
        p += len;
    }
    Err(invalid("CPDP_MBB.EXE introuvable dans l'image"))
}

/// Indexe le ZIP de l'installeur (répertoire central en fin de fichier).
fn index_zip(disc: &mut Disc) -> io::Result<HashMap<String, Entry>> {
    // Fin de répertoire central (EOCD) dans les derniers octets.
    let scan = disc.size.min(0x1_0000 + 22);
    let tail = disc.read(disc.size - scan, scan as usize)?;
    let eocd = (0..=tail.len() - 22)
        .rev()
        .find(|&i| &tail[i..i + 4] == b"PK\x05\x06")
        .ok_or_else(|| invalid("ZIP : fin de répertoire introuvable"))?;
    let e = &tail[eocd..];
    let total = usize::from(u16le(e, 10));
    let cd_size = u64::from(u32le(e, 12));
    let cd_off = u64::from(u32le(e, 16));
    // SFX : un préfixe (le stub) précède le ZIP ; on le retrouve par l'écart.
    let eocd_abs = (disc.size - scan) + eocd as u64;
    let prefix = eocd_abs
        .checked_sub(cd_size + cd_off)
        .ok_or_else(|| invalid("ZIP : décalage incohérent"))?;

    let cd = disc.read(cd_off + prefix, cd_size as usize)?;
    let mut entries = HashMap::with_capacity(total);
    let mut p = 0usize;
    for _ in 0..total {
        if &cd[p..p + 4] != b"PK\x01\x02" {
            return Err(invalid("entrée de répertoire central invalide"));
        }
        let method = u16le(&cd, p + 10);
        let comp_size = u64::from(u32le(&cd, p + 20));
        let nlen = usize::from(u16le(&cd, p + 28));
        let elen = usize::from(u16le(&cd, p + 30));
        let clen = usize::from(u16le(&cd, p + 32));
        let local = u64::from(u32le(&cd, p + 42)) + prefix;
        let name = String::from_utf8_lossy(&cd[p + 46..p + 46 + nlen]).to_ascii_lowercase();
        entries.insert(
            name,
            Entry {
                method,
                comp_size,
                local,
            },
        );
        p += 46 + nlen + elen + clen;
    }
    Ok(entries)
}
