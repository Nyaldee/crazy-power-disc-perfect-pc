//! La file de sons du combat et la table id→fichier `.suk`.
//!
//! File de 32 places à `match + 0x5e70` : le code de jeu demande des sons par
//! leur **id** pendant la frame, et `FUN_00420a90` les joue toutes à la fin, de
//! la place 0 à la place 31, via [`file()`]. Les 31 premières reçoivent les
//! bruitages et les voix (`FUN_00413470`) ; la dernière est réservée à la
//! musique (`FUN_004134d0`). La table id→fichier est le grand `switch` de
//! `FUN_00830960`, **transcrite automatiquement** du décompilé (268 entrées :
//! bruitages, voix, BGM) — donc fidèle, sans erreur de recopie.

/// Places réservées aux bruitages et aux voix.
const EFFECT_SLOTS: usize = 31;

/// La musique de l'écran-titre.
pub const BGM_TITLE: u32 = 400;
/// La musique de la sélection des combattants.
pub const BGM_CHARASEL: u32 = 0x191;
/// La musique de fin, la seule jouée sans boucle.
pub const BGM_ED: u32 = 0x195;
/// La dernière musique (`bgm_boss2`).
const BGM_LAST: u32 = 0x19a;

/// Vrai pour les ids de musique : `FUN_00830960` les joue par `FUN_008348b0`
/// (le lecteur de musique), les autres par `FUN_008347c0` (un bruitage).
pub fn is_music(id: u32) -> bool {
    (BGM_TITLE..=BGM_LAST).contains(&id)
}

/// Vrai si la musique `id` boucle (`FUN_008348b0` avec 1 : `SetRepeats(-1)`).
pub fn music_loops(id: u32) -> bool {
    id != BGM_ED
}

/// La musique du combat selon son index (`App +0x120`), `FUN_00420b00` :
/// un index par stage, 3 contre la sorte 6, 7 contre la sorte 9.
pub fn match_music(index: u32) -> u32 {
    match index {
        1 => 0x193, // bgm_s_narrow
        2 => 0x194, // bgm_s_wide
        3 => 0x196, // bgm_boss
        4 => 0x197, // bgm_s_china
        5 => 0x198, // bgm_s_india
        6 => 0x199, // bgm_s_ejpt
        7 => 0x19a, // bgm_boss2
        _ => 0x192, // bgm_s_normal
    }
}

/// L'index de musique d'un stage (0..5), tel que la sélection le range dans
/// `App +0x120` : `0→0, 1→1, 2→2, 3→4, 4→5, 5→6`.
pub fn stage_music_index(stage: usize) -> u32 {
    [0, 1, 2, 4, 5, 6].get(stage).copied().unwrap_or(0)
}

/// L'index de musique d'un match d'ARCADE (la fin de `FUN_0041ee00`) : la
/// sorte 6 et le boss ont la leur, quel que soit le stage.
pub fn arcade_music_index(opponent: i32, stage: usize) -> u32 {
    match opponent {
        6 => 3,
        9 => 7,
        _ => stage_music_index(stage),
    }
}

/// La file des sons demandés cette image.
#[derive(Clone, Debug, Default)]
pub struct SoundQueue {
    effects: Vec<u32>,
    music: Option<u32>,
}

impl SoundQueue {
    pub fn new() -> SoundQueue {
        SoundQueue::default()
    }

    /// Demande un bruitage ou une voix (`FUN_00413470`), ignoré si les 31
    /// places sont prises.
    pub fn push(&mut self, id: u32) {
        if self.effects.len() < EFFECT_SLOTS {
            self.effects.push(id);
        }
    }

    /// Demande une musique (`FUN_004134d0`), ignorée si une autre est déjà
    /// demandée cette image : la première l'emporte.
    pub fn push_music(&mut self, id: u32) {
        self.music.get_or_insert(id);
    }

    /// Vide la file et rend les ids dans l'ordre où l'original les joue :
    /// les bruitages, puis la musique.
    pub fn flush(&mut self) -> Vec<u32> {
        let mut ids = std::mem::take(&mut self.effects);
        ids.extend(self.music.take());
        ids
    }
}

/// Le fichier `.suk` d'un id de son du jeu (`FUN_00830960`). `None` si inconnu.
pub fn file(id: u32) -> Option<&'static str> {
    Some(match id {
        0 => "throw_0.suk",
        1 => "throw_1.suk",
        2 => "throw_2.suk",
        3 => "tyakuti.suk",
        4 => "dush.suk",
        5 => "kyatti.suk",
        6 => "hit.suk",
        7 => "down.suk",
        8 => "hajiki.suk",
        9 => "tyouhissatu.suk",
        10 => "cursor.suk",
        11 => "kettei.suk",
        12 => "vs.suk",
        13 => "shoot_on.suk",
        14 => "k_hit.suk",
        15 => "m_baku.suk",
        16 => "game_point_on.suk",
        17 => "game_set_on.suk",
        18 => "reverse.suk",
        19 => "rob2.suk",
        28 => "w.suk",
        29 => "a.suk",
        30 => "b2.suk",
        31 => "time_up.suk",
        32 => "draw.suk",
        33 => "sudden_death.suk",
        34 => "next_fight.suk",
        35 => "continue.suk",
        36 => "game_point.suk",
        37 => "game_set.suk",
        38 => "set_ready.suk",
        39 => "shoot.suk",
        40 => "jet.suk",
        41 => "ravi.suk",
        42 => "d.suk",
        43 => "tajio.suk",
        44 => "achi.suk",
        45 => "maguna.suk",
        46 => "select_fighter.suk",
        47 => "3_point.suk",
        48 => "4_point.suk",
        49 => "5_point.suk",
        50 => "j_hissatu_1.suk",
        51 => "j_hissatu_2.suk",
        52 => "j_hissatu_3.suk",
        53 => "thw_j_0.suk",
        54 => "thw_j_1.suk",
        55 => "j_thw_d_0.suk",
        56 => "j_thw_d_1.suk",
        57 => "j_00.suk",
        58 => "j_01.suk",
        59 => "j_02.suk",
        60 => "j_03.suk",
        61 => "j_04.suk",
        62 => "j_05.suk",
        63 => "j_06.suk",
        64 => "j_07.suk",
        65 => "j_08.suk",
        66 => "j_09.suk",
        67 => "j_10.suk",
        68 => "j_11.suk",
        69 => "j_12.suk",
        70 => "j_13.suk",
        71 => "j_14.suk",
        72 => "j_15.suk",
        80 => "c_hissatu_0.suk",
        81 => "c_hissatu_1.suk",
        82 => "c_hissatu_2.suk",
        83 => "c_hissatu_3.suk",
        84 => "thw_c_0.suk",
        85 => "c_hissatu_d_0.suk",
        86 => "c_thw_d_0.suk",
        87 => "c_thw_d_1.suk",
        88 => "c_thw_d_2.suk",
        90 => "c_00.suk",
        91 => "c_01.suk",
        92 => "c_02.suk",
        93 => "c_03.suk",
        94 => "c_04.suk",
        95 => "c_05.suk",
        96 => "c_06.suk",
        97 => "c_07.suk",
        98 => "c_08.suk",
        99 => "c_09.suk",
        100 => "c_11.suk",
        101 => "c_13.suk",
        102 => "c_14.suk",
        103 => "c_15.suk",
        110 => "d_hissatu_0.suk",
        111 => "d_hissatu_1.suk",
        112 => "d_hissatu_2.suk",
        113 => "d_hissatu_d_0.suk",
        114 => "d_thw_d_0.suk",
        115 => "d_thw_d_1.suk",
        116 => "d_thw_d_2.suk",
        117 => "d_00.suk",
        118 => "d_01.suk",
        119 => "d_02.suk",
        120 => "d_03.suk",
        121 => "d_04.suk",
        122 => "d_05.suk",
        123 => "d_06.suk",
        124 => "d_07.suk",
        125 => "d_08.suk",
        126 => "d_09.suk",
        127 => "d_10.suk",
        128 => "d_11.suk",
        129 => "d_13.suk",
        130 => "d_14.suk",
        131 => "d_15.suk",
        140 => "t_hissatu_0.suk",
        141 => "t_hissatu_1.suk",
        142 => "t_hissatu_2.suk",
        143 => "thw_t_0.suk",
        144 => "t_hissatu_d_0.suk",
        145 => "t_thw_d_0.suk",
        146 => "t_00.suk",
        147 => "t_01.suk",
        148 => "t_02.suk",
        149 => "t_03.suk",
        150 => "t_04.suk",
        151 => "t_05.suk",
        152 => "t_06.suk",
        153 => "t_07.suk",
        154 => "t_08.suk",
        155 => "t_09.suk",
        156 => "t_11.suk",
        157 => "t_13.suk",
        158 => "t_14.suk",
        159 => "t_15.suk",
        170 => "h_hissatu_0.suk",
        171 => "h_dush.suk",
        172 => "h_hissatu_d_0.suk",
        173 => "h_hissatu_d_1.suk",
        174 => "h_hissatu_d_2.suk",
        175 => "h_thw_d_0.suk",
        176 => "h_thw_d_1.suk",
        177 => "h_00.suk",
        178 => "h_01.suk",
        179 => "h_02.suk",
        180 => "h_03.suk",
        181 => "h_04.suk",
        182 => "h_05.suk",
        183 => "h_06.suk",
        184 => "h_07.suk",
        185 => "h_08.suk",
        186 => "h_09.suk",
        187 => "h_11.suk",
        188 => "h_13.suk",
        189 => "h_14.suk",
        190 => "h_15.suk",
        200 => "b_tyakuti.suk",
        201 => "b_dush.suk",
        202 => "b_shot_0.suk",
        203 => "b_shot_1.suk",
        204 => "b_shot_2.suk",
        205 => "b_kyatti.suk",
        206 => "b_hissatu_0.suk",
        207 => "b_hissatu_1.suk",
        208 => "b_thw_0.suk",
        209 => "b_thw_d_0.suk",
        210 => "b_thw_1.suk",
        211 => "b_00.suk",
        212 => "b_01.suk",
        213 => "b_02.suk",
        214 => "b_03.suk",
        215 => "b_04.suk",
        216 => "b_05.suk",
        217 => "b_06.suk",
        218 => "b_07.suk",
        219 => "b_08.suk",
        220 => "b_09.suk",
        221 => "b_11.suk",
        222 => "b_12.suk",
        223 => "b_13.suk",
        224 => "b_14.suk",
        225 => "b_15.suk",
        230 => "d_k_hit.suk",
        231 => "d_srip.suk",
        300 => "goal.suk",
        301 => "s_line_hit.suk",
        400 => "bgm_title.suk",
        401 => "bgm_charasel.suk",
        402 => "bgm_s_normal.suk",
        403 => "bgm_s_narrow.suk",
        404 => "bgm_s_wide.suk",
        405 => "bgm_ed.suk",
        406 => "bgm_boss.suk",
        407 => "bgm_s_china.suk",
        408 => "bgm_s_india.suk",
        409 => "bgm_s_ejpt.suk",
        410 => "bgm_boss2.suk",
        500 => "w_hissatu_0.suk",
        501 => "w_hissatu_1.suk",
        502 => "w_hissatu_d_2.suk",
        503 => "w_thw_d_0.suk",
        504 => "w_thw_d_1.suk",
        505 => "w_00.suk",
        506 => "w_01.suk",
        507 => "w_02.suk",
        508 => "w_03.suk",
        509 => "w_04.suk",
        510 => "w_05.suk",
        511 => "w_06.suk",
        512 => "w_07.suk",
        513 => "w_08.suk",
        514 => "w_09.suk",
        515 => "w_11.suk",
        516 => "w_13.suk",
        517 => "w_14.suk",
        518 => "w_15.suk",
        530 => "a_hissatu_0.suk",
        531 => "a_hissatu_d_0.suk",
        532 => "a_hissatu_1.suk",
        533 => "a_hissatu_1_1.suk",
        534 => "a_hissatu_2.suk",
        535 => "a_thw_0.suk",
        536 => "a_thw_1.suk",
        537 => "a_00.suk",
        538 => "a_01.suk",
        539 => "a_02.suk",
        540 => "a_03.suk",
        541 => "a_04.suk",
        542 => "a_05.suk",
        543 => "a_06.suk",
        544 => "a_07.suk",
        545 => "a_08.suk",
        546 => "a_09.suk",
        547 => "a_11.suk",
        548 => "a_13.suk",
        549 => "a_14.suk",
        550 => "a_15.suk",
        560 => "b2_hissatu_0.suk",
        561 => "b2_hissatu_1.suk",
        562 => "b2_hissatu_g_1.suk",
        563 => "b2_hissatu_2.suk",
        564 => "b2_hissatu_3.suk",
        565 => "b2_hissatu_4.suk",
        566 => "b2_hissatu_d_4.suk",
        567 => "b2_hissatu_d_3.suk",
        568 => "b2_hissatu_3_1.suk",
        569 => "b2_hissatu_g_2.suk",
        570 => "b2_thw_0.suk",
        571 => "b2_thw_1.suk",
        572 => "b2_thw_g_1.suk",
        573 => "b2_thw_g_1_1.suk",
        574 => "b2_thw_2.suk",
        575 => "b2_tyakuti.suk",
        576 => "b2_hajiki.suk",
        577 => "b2_00.suk",
        578 => "b2_01.suk",
        579 => "b2_02.suk",
        580 => "b2_03.suk",
        581 => "b2_04.suk",
        582 => "b2_05.suk",
        583 => "b2_06.suk",
        584 => "b2_07.suk",
        585 => "b2_08.suk",
        586 => "b2_09.suk",
        587 => "b2_10.suk",
        588 => "b2_11.suk",
        589 => "b2_12.suk",
        590 => "b2_13.suk",
        591 => "b2_14.suk",
        592 => "b2_15.suk",
        593 => "b2_16.suk",
        594 => "b2_17.suk",
        595 => "b2_18.suk",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_id_vers_fichier() {
        assert_eq!(file(0), Some("throw_0.suk"));
        assert_eq!(file(6), Some("hit.suk"));
        assert_eq!(file(10), Some("cursor.suk"));
        assert_eq!(file(0xb), Some("kettei.suk"));
        assert_eq!(file(400), Some("bgm_title.suk"));
        assert_eq!(file(99999), None);
    }

    #[test]
    fn musiques_du_jeu() {
        assert!(is_music(BGM_TITLE) && is_music(0x19a));
        assert!(!is_music(0x2e) && !is_music(0x19b));
        assert!(music_loops(BGM_CHARASEL));
        assert!(!music_loops(0x195), "bgm_ed ne boucle pas");
        assert_eq!(
            file(match_music(stage_music_index(0))),
            Some("bgm_s_normal.suk")
        );
        assert_eq!(
            file(match_music(stage_music_index(3))),
            Some("bgm_s_china.suk")
        );
        assert_eq!(file(match_music(3)), Some("bgm_boss.suk"));
        assert_eq!(file(match_music(7)), Some("bgm_boss2.suk"));
        assert_eq!([6, 9, 1].map(|kind| arcade_music_index(kind, 3)), [3, 7, 4]);
    }

    #[test]
    fn file_de_sons_plafonne_et_se_vide() {
        let mut q = SoundQueue::new();
        for _ in 0..40 {
            q.push(5);
        }
        assert_eq!(q.flush().len(), 31, "au plus 31 bruitages par frame");
        assert!(q.flush().is_empty(), "vidée après flush");
    }

    #[test]
    fn la_musique_a_sa_propre_place() {
        let mut q = SoundQueue::new();
        for _ in 0..40 {
            q.push(5);
        }
        q.push_music(0x191);
        q.push_music(400);
        let ids = q.flush();
        assert_eq!(ids.len(), 32, "la musique passe même file pleine");
        assert_eq!(
            ids.last(),
            Some(&0x191),
            "jouée en dernier, la première demande l'emporte"
        );
        assert!(q.flush().is_empty(), "vidée après flush");
    }
}
