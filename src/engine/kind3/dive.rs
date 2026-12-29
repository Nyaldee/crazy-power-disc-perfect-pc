//! Le plongeon de la sorte 3 (A, `0x15..0x1c`). Il diffère de celui du
//! moteur commun : ses trois premières images, sa boîte pare le disque comme
//! la parade ; ensuite elle le rattrape comme à l'état prêt. Le plongeon
//! dure 15 images, s'achève en reprise dans une secousse, et le joueur peut
//! être touché dès sa 13e image.

use crate::engine::ai;
use crate::engine::fighter::brain::{dive_trail, ready_catch};
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::receive::deflect;
use crate::engine::fighter::{Around, ParrySpray, decide, decide_as, fx};
use crate::engine::{Match, collide_box};

/// La boîte de rattrapage de chaque direction, de `0x15` à `0x1c`, pour
/// chaque joueur : celle du joueur 1 vers le bas (`0x18`) est plus courte.
const BOXES: [[Around; 8]; 2] = {
    let common = [
        Around::new(-0x3c, -0x35, 0x28, 0x2f),
        Around::new(-0x28, -0x35, 0x3c, 0x2f),
        Around::new(-0x32, -0x46, 0x32, 0x1e),
        Around::new(-0x32, -0x1e, 0x32, 0x46),
        Around::new(-0x50, -0x50, 0x14, 0x14),
        Around::new(-0x28, -0x50, 0x3c, 0x14),
        Around::new(-0x50, -0x32, 0x14, 0x32),
        Around::new(-0x28, -0x32, 0x3c, 0x32),
    ];
    let mut p1 = common;
    p1[3] = Around::new(-0x32, -0x28, 0x32, 0x3c);
    [common, p1]
};

/// L'élan que prend le compteur d'animation quand le plongeon pare le
/// disque : 1,5 comme la parade pour le joueur 0, 0,2 pour le joueur 1.
const DEFLECT_RATE: [f32; 2] = [1.5, 0.2];

/// États `0x15..0x1c`. Rend vrai à la fin du plongeon, où le cerveau
/// ordinateur s'arrête.
pub fn diving(m: &mut Match, j: usize) -> bool {
    if m.players[j].substate < 0xb {
        decide_as(m, 0x3c, ai::DIVE_MODE, j);
    } else {
        decide(m, 999999, j);
    }
    if m.players[j].substate == 1 {
        m.sounds.push(4);
    }
    m.players[j].substate += 1;
    let substate = m.players[j].substate;
    if 0x10 <= substate {
        let p = &mut m.players[j];
        p.state = 10;
        p.substate = 4;
        m.shake_b = 4;
        m.shake_on = true;
        m.shake_a = 4;
        let (x, y, z) = (p.x, p.y, p.z);
        fx(m, j, 0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
        return true;
    }
    if 0xc < substate {
        get_hit(m, j);
    }
    m.mark_trail(j, 10);
    // Renversée dans l'image, elle n'a plus de boîte de plongeon, et son
    // compte est reparti de zéro.
    let p = &mut m.players[j];
    let substate = p.substate;
    if substate < 0xd && (0x15..=0x1c).contains(&p.state) {
        p.catch_box = BOXES[j][(p.state - 0x15) as usize].at(p.x, p.y);
    }
    dive_trail(m, j, substate);
    let p = &m.players[j];
    let touches = collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, 30.0);
    if substate < 4 {
        if !m.disc.field_5f && touches {
            deflect(m, j, DEFLECT_RATE[j], ParrySpray::Right, false);
        }
    } else if !m.disc.uncatchable && touches {
        ready_catch(m, j, 0.2, 10.0, 20, 1.0);
    }
    false
}
