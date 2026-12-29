//! Ce que le portage retient d'une partie à l'autre, dans la sauvegarde du
//! Port Kit : l'affichage, le chemin de l'image CD, et le boss débloqué.
//!
//! Dans le jeu, la sorte 9 n'est offerte au choix que si le premier score de
//! `data/ranking.bin` dépasse 999999 (`App +0x124`), un score que seul l'autre
//! jeu du disque (`MBB2.exe`) peut écrire. Le portage n'a pas cet autre jeu :
//! il débloque le boss quand l'ARCADE est terminée.

use port_kit::save::{STATS, Save};

/// Le dossier et le fichier de la sauvegarde.
const FOLDER: &str = "Crazy Power Disc Perfect";
const FILE: &str = "save.json";
/// Le boss est débloqué.
const BOSS: &str = "boss";

/// La progression ; celle par défaut est vierge et ne s'écrit nulle part.
#[derive(Debug, Default)]
pub struct Progress {
    pub save: Save,
}

impl Progress {
    pub fn load() -> Progress {
        Progress { save: Save::load(FOLDER, FILE) }
    }

    /// Le boss est-il offert au choix (`App +0x124`) ?
    pub fn boss_unlocked(&self) -> bool {
        self.save.flag(STATS, BOSS) == Some(true)
    }

    /// L'ARCADE est terminée : le boss devient jouable.
    pub fn unlock_boss(&mut self) {
        self.save.set(STATS, BOSS, true);
        self.save.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_boss_se_debloque() {
        let mut progress = Progress::default();
        assert!(!progress.boss_unlocked());
        progress.unlock_boss();
        assert!(progress.boss_unlocked());
    }
}
