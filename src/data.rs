//! Accès aux données du jeu, lues depuis l'image CD fournie par le joueur
//! (`.bin`), comme Dokuro lit l'ISO : [`crate::disc`] en sort les entrées,
//! ici on les déobfusque et on les décode.
//!
//! Tous les fichiers de `cpdp_data` sont brouillés par un ajout de 100 à chaque
//! octet (vérifié ; `FUN_0040ae40` côté jeu) : on décode en retranchant 100.
//! Une fois décodé, un `.ghp` est un BMP ([`crate::bmp`]) et un `.suk` un flux
//! Ogg Vorbis.

use std::io;
use std::path::{Path, PathBuf};

use crate::bmp;
pub use crate::bmp::Image;
use crate::disc::Archive;

/// Le chemin des assets dans le ZIP de l'installeur.
const PREFIX: &str = "CPDP&MBB2/game_data/cpdp_data/";

/// L'image CD du jeu et la lecture déobfusquée de ses fichiers.
pub struct Assets {
    archive: Archive,
}

impl Assets {
    /// Ouvre l'image CD `.bin` (et vérifie qu'elle contient bien le jeu).
    pub fn open(bin: &Path) -> io::Result<Assets> {
        let archive = Archive::open(bin)?;
        if !archive.has(&format!("{PREFIX}key.bin")) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "ce n'est pas l'image de Crazy Power Disc Perfect",
            ));
        }
        Ok(Assets { archive })
    }

    /// Lit un fichier de `cpdp_data` et le déobfusque (chaque octet − 100).
    pub fn read(&mut self, name: &str) -> io::Result<Vec<u8>> {
        let mut bytes = self.archive.read(&format!("{PREFIX}{name}"))?;
        deobfuscate(&mut bytes);
        Ok(bytes)
    }

    /// Lit et décode une image `.ghp` (BMP, vert = transparent).
    pub fn image(&mut self, name: &str) -> io::Result<Image> {
        let bytes = self.read(name)?;
        bmp::decode(&bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{name}: {e}")))
    }

    /// Lit un son `.suk` déobfusqué : un flux Ogg Vorbis, tel quel (le décodage
    /// en PCM appartient au module audio).
    pub fn ogg(&mut self, name: &str) -> io::Result<Vec<u8>> {
        self.read(name)
    }
}

/// Retranche 100 (modulo 256) à chaque octet : l'inverse du brouillage du jeu.
fn deobfuscate(bytes: &mut [u8]) {
    for b in bytes {
        *b = b.wrapping_sub(100);
    }
}

/// L'image CD `.bin` d'un dossier (la première par ordre de nom), s'il y en a :
/// celle des tests, à la racine du dépôt.
pub fn find_disc(dir: &Path) -> Option<PathBuf> {
    port_kit::original::in_dir(dir, "bin").into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'image CD de dev, à la racine du dépôt (ignorée par git). Les tests qui
    /// la lisent ne tournent que si elle est présente.
    fn dev_assets() -> Option<Assets> {
        let bin = find_disc(Path::new(env!("CARGO_MANIFEST_DIR")))?;
        Assets::open(&bin).ok()
    }

    #[test]
    fn les_feuilles_des_combattants_sont_sur_le_disque() {
        let Some(a) = dev_assets() else { return };
        for kind in 1..=9 {
            let sheet = crate::body::of(kind).unwrap().sheet;
            for name in (0..0x28).filter_map(sheet) {
                assert!(a.archive.has(&format!("{PREFIX}{name}")), "{name}");
            }
        }
    }

    #[test]
    fn suk_est_un_ogg() {
        let Some(mut a) = dev_assets() else { return };
        let ogg = a.ogg("goal.suk").expect("lecture goal.suk");
        assert_eq!(&ogg[0..4], b"OggS", "un .suk déobfusqué commence par OggS");
    }

    #[test]
    fn ghp_est_un_bmp_decodable() {
        let Some(mut a) = dev_assets() else { return };
        for name in ["SYSTEM_00.ghp", "A_00.ghp", "kyaraselect.ghp"] {
            let img = a.image(name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(img.width > 0 && img.height > 0, "{name}: dimensions nulles");
            assert_eq!(
                img.rgba.len(),
                img.width as usize * img.height as usize * 4,
                "{name}: taille RGBA"
            );
        }
    }

    #[test]
    fn deobfuscation_reversible() {
        let mut v = vec![0u8, 100, 200, 255];
        deobfuscate(&mut v);
        assert_eq!(v, vec![156, 0, 100, 155]);
    }
}
