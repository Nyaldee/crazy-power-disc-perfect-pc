//! Un combattant frappé par le disque (pour jet `jet_get_hit`,
//! `FUN_00544ed0`, le même pour les deux joueurs ; les neuf sortes en ont
//! une copie à l'identique, sauf celle de la sorte 5 (`FUN_006608f0`,
//! [`super::Receive::hit_gains`]) ; celle de la sorte 6 (`FUN_006c1ca0`) ne
//! change que la teinte de l'éclat 7, que son dessin ne lit pas).

use super::profile_of;
use crate::engine::{Match, collide_box};

/// L'écart en hauteur toléré entre le corps et le disque.
const HIT_Z_RANGE: f32 = 20.0;

/// `jet_get_hit(j)` : si la boîte de corps du joueur `j` touche le disque,
/// il est projeté (état `0x3c`) avec la quantité de mouvement du disque, qui
/// rebondit au hasard dans le sens opposé.
pub fn get_hit(m: &mut Match, j: usize) {
    take_hit(m, j, profile_of(m, j).receive.hit_gains);
}

/// [`get_hit`], où l'adversaire ne gagne qu'une fois 20 de jauge : la parade,
/// des lancers et des coups de la sorte 5 appellent la copie de jet, et non
/// la sienne.
pub fn get_hit_once(m: &mut Match, j: usize) {
    take_hit(m, j, 1);
}

/// Le coup reçu, qui rapporte `gains` fois 20 de jauge à l'adversaire.
fn take_hit(m: &mut Match, j: usize, gains: usize) {
    let p = &m.players[j];
    if !collide_box(p.body_box, p.z, m.disc.hitbox, m.disc.z, HIT_Z_RANGE) {
        return;
    }
    for _ in 0..gains {
        m.players[1 - j].anim_phase += 20.0;
    }
    m.sounds.push(6);
    let (dx, dy, dz) = (m.disc.x, m.disc.y, m.disc.z);
    m.overlay(0x78, dx, dy + dz, 0.0, 0.0, [0.0; 3]);
    let pz = m.players[j].z;
    for _ in 0..10 {
        let angle = m.rand_mod(360) as f32;
        m.fx_emit(9, 0, angle, dx, dy, pz, 0.0, 1.0, 0.0, 0.0);
    }
    for _ in 0..40 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(dx, dy, dz, [1.0, 1.0, 0.4], speed, vz, angle);
    }
    let (px, py) = (m.players[j].x, m.players[j].y);
    m.fx_emit(10, 0, 45.0, px, py - 40.0, 0.0, 0.0, 1.0, 0.6, 0.2);
    m.fx_emit(10, 0, -45.0, px, py + 10.0, 0.0, 0.0, 1.0, 0.6, 0.2);
    m.fx_emit(7, 0, 0.0, px, py - 30.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        m.fx_emit(0xe, 0, angle, dx, dy, dz, 0.0, 1.0, 0.3, 0.2);
    }
    for _ in 0..20 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(20) as f32 + 10.0;
        m.fx_emit_b(px, py, pz, [1.0, 0.6, 0.2], speed, angle);
    }
    let momentum = m.disc.momentum;
    let p = &mut m.players[j];
    p.speed = 0.0;
    p.state = 0x3c;
    p.substate = 0;
    p.knock_x = momentum[0];
    p.knock_y = momentum[1];
    m.freeze += 5;
    p.knock_z = if momentum[2] == 0.0 {
        0.0
    } else {
        momentum[2] * 0.5
    };
    if !m.disc.field_5c {
        m.disc.vx = deflect(m, 0);
        m.disc.vy = deflect(m, 1);
        let d = &mut m.disc;
        d.vz = d.momentum[2] * 0.6;
        d.momentum[2] -= 2.0;
        // La force du coup : 1 plus la somme des valeurs absolues de la
        // quantité de mouvement, déjà renvoyée.
        let p = &mut m.players[j];
        p.facing_scale = 1.0;
        for axis in d.momentum {
            if 0.0 < axis {
                p.facing_scale += axis;
            } else {
                p.facing_scale -= axis;
            }
        }
        d.state = if p.facing_scale < 25.0 { 0x14 } else { 0x15 };
        d.settle_timer = 0;
    }
    let p = &mut m.players[j];
    m.shake_b = (p.facing_scale * 1.0) as i32;
    if m.shake_b < 2 {
        m.shake_b = 1;
    }
    m.shake_on = true;
    m.shake_a = 7;
    p.facing_scale = 1.0;
}

/// La vitesse de renvoi du disque sur un axe : au hasard, à l'opposé de sa
/// quantité de mouvement et proportionnelle à elle, qui est inversée ; nulle
/// si elle est inférieure à 1 en valeur absolue.
fn deflect(m: &mut Match, axis: usize) -> f32 {
    let momentum = m.disc.momentum[axis];
    if !(1.0 <= momentum || momentum <= -1.0) {
        return 0.0;
    }
    let r = m.rand_mod((momentum * 100.0) as i32) as f32;
    m.disc.momentum[axis] = -momentum;
    if 0.0 <= momentum {
        -(r * 0.004)
    } else {
        r * 0.004
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit_arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        m.players[0].x = 100.0;
        m.players[0].y = 200.0;
        m.players[0].body_box = crate::engine::jet::PROFILE.body_box.at(100.0, 200.0);
        m.disc.x = 100.0;
        m.disc.y = 200.0;
        m.disc.z = -10.0;
        m.disc.hitbox = [82, 182, 118, 218];
        m.disc.momentum = [10.0, 0.5, 4.0];
        m
    }

    #[test]
    fn le_disque_projette_le_joueur_et_rebondit() {
        let mut m = hit_arena();
        get_hit(&mut m, 0);
        let p = &m.players[0];
        assert_eq!(
            (p.state, p.knock_x, p.knock_y, p.knock_z),
            (0x3c, 10.0, 0.5, 2.0)
        );
        assert_eq!(m.freeze, 5);
        assert_eq!(m.players[1].anim_phase, 20.0);
        let d = &m.disc;
        assert!(d.vx <= 0.0 && d.vx > -4.0, "renvoyé à l'opposé : {}", d.vx);
        assert_eq!(d.vy, 0.0, "moins de 1 : pas de renvoi sur cet axe");
        assert_eq!(d.momentum, [-10.0, 0.5, 2.0]);
        assert!((d.vz - 2.4).abs() < 1e-6);
        // 1 + 10 + 0,5 + 2 = 13,5 < 25.
        assert_eq!((d.state, m.shake_b, m.shake_a), (0x14, 13, 7));
        assert_eq!(p.facing_scale, 1.0);
        assert_eq!(m.sounds.flush(), vec![6]);
    }

    #[test]
    fn trop_haut_le_disque_passe() {
        let mut m = hit_arena();
        m.disc.z = -31.0;
        m.players[0].z = -10.0;
        get_hit(&mut m, 0);
        assert_eq!(m.players[0].state, 0);
        // À 20 pile, il touche encore.
        m.disc.z = -30.0;
        get_hit(&mut m, 0);
        assert_eq!(m.players[0].state, 0x3c);
    }
}
