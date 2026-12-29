//! Le pool de 100 objets (`+0x2d98`) : les débris des supers et des
//! effondrements. Chaque image, `FUN_00466b70` avance son compteur et
//! `FUN_00466ba0` le fait voler ; les gros débris (sortes 0 à 2) éclatent
//! en trois petits en touchant le sol, les petits disparaissent.

use crate::engine::{Item, Match};

/// Une image d'un objet actif.
pub fn update(m: &mut Match, i: usize) {
    m.items[i].timer += 1;
    let (left, right, top, bottom) = (m.court_left, m.court_right, m.court_top, m.court_bottom);
    let it = &mut m.items[i];
    it.x += it.vx;
    it.y += it.vy;
    it.z += it.vz;
    it.vz += 0.7;
    it.x = it.x.clamp(left, right);
    it.y = it.y.clamp(top, bottom);
    if 0.0 >= it.z {
        return;
    }
    if it.kind < 3 {
        let (x, y) = (it.x, it.y);
        for _ in 0..3 {
            let Some(slot) = m.items.iter().position(|o| !o.active) else {
                continue;
            };
            let kind = m.rand_mod(3) + 3;
            let vx = m.rand_mod(8) as f32 - 4.0;
            let vy = m.rand_mod(8) as f32 - 4.0;
            let vz = -(m.rand_mod(3) as f32) - 6.0;
            let angle = m.rand_mod(360) as f32;
            let timer = m.rand_mod(3);
            m.items[slot] = Item {
                active: true,
                x,
                y,
                z: -1.0,
                vx,
                vy,
                vz,
                angle,
                kind,
                timer,
                color: [1.0; 3],
            };
        }
    }
    m.items[i].active = false;
}
