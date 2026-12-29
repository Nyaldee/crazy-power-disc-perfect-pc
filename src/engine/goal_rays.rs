//! Les rayons d'un but (`+0x15094`, 40 places de `0x24` octets) : de longs
//! traits de lumière horizontaux, tirés un à un pendant les 25 images qui
//! suivent un but (`FUN_0042b8c0`, états 4, 5, `0x18` et `0x19` du disque), du
//! côté où il est marqué. Ils se dessinent devant le disque (`FUN_00495180`).

use crate::engine::Match;

/// Le nombre de places.
pub const PLACES: usize = 40;

/// La dernière image d'un rayon : il se libère passé ce compteur.
const LIFE: i32 = 10;

/// L'éloignement du terrain à chaque image, en pixels.
const RETREAT: f32 = 15.0;

/// Un rayon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoalRay {
    /// `+0x04` : l'angle, en degrés ; 180 au but de droite, 0 à celui de
    /// gauche.
    pub angle: f32,
    /// `+0x08`, `+0x0c` : la position, `x` hors de l'écran.
    pub x: f32,
    pub y: f32,
    /// `+0x10` : la hauteur, qui donne l'épaisseur du trait.
    pub z: f32,
    /// `+0x14` : le compteur.
    pub timer: i32,
    /// `+0x18..+0x20` : la teinte.
    pub color: [f32; 3],
}

/// Tire un rayon au but de droite (`right`) ou de gauche, à la hauteur du
/// disque ; rien, pas même un tirage, si toutes les places sont prises.
pub fn emit(m: &mut Match, right: bool) {
    let Some(place) = m.goal_rays.iter().position(Option::is_none) else {
        return;
    };
    let away = m.rand_mod(400) as f32;
    let y = m.rand_mod(120) as f32 - 60.0 + m.disc.y;
    let z = -(m.rand_mod(100) as f32);
    let color = [(); 3].map(|()| 1.0 - m.rand_mod(8) as f32 * 0.1);
    let (x, angle) = if right { (away + 640.0, 180.0) } else { (-away, 0.0) };
    m.goal_rays[place] = Some(GoalRay { angle, x, y, z, timer: 0, color });
}

/// Une image de chaque rayon (`FUN_00463b30`, `FUN_00463b90`) : il vieillit,
/// s'efface passé [`LIFE`], sinon s'éloigne du terrain.
pub fn age(rays: &mut [Option<GoalRay>; PLACES]) {
    for place in rays {
        if let Some(ray) = place {
            ray.timer += 1;
            ray.x += if ray.angle == 180.0 { RETREAT } else { -RETREAT };
            if LIFE < ray.timer {
                *place = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::jet;
    use crate::rng::Rng;

    #[test]
    fn un_rayon_part_du_cote_du_but_et_s_en_eloigne() {
        for (right, angle, away) in [(true, 180.0, 1.0), (false, 0.0, -1.0)] {
            let mut m = Match::new(jet::players(), Rng::new(1));
            m.disc.y = 300.0;
            emit(&mut m, right);
            let ray = m.goal_rays[0].unwrap();
            assert_eq!((ray.angle, ray.timer), (angle, 0));
            assert_eq!(right, 640.0 <= ray.x);
            assert!((240.0..360.0).contains(&ray.y) && (-99.0..=0.0).contains(&ray.z));
            age(&mut m.goal_rays);
            assert_eq!(m.goal_rays[0].unwrap().x, ray.x + away * RETREAT);
        }
    }
}
