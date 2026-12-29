//! Le plongeon de la sorte 6 (A, `0x15..0x1c`). Comme celui de la sorte 3,
//! il pare le disque ses trois premières images ; ensuite il le rattrape
//! comme le plongeon commun. Il dure 13 images, s'achève en reprise, et le
//! joueur peut être touché tout du long.

use crate::engine::ai;
use crate::engine::fighter::brain::{dive_catch, dive_trail};
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::receive::deflect;
use crate::engine::fighter::{Around, Dive, ParrySpray, decide, decide_as};
use crate::engine::{Match, collide_box};

/// Les réglages du plongeon.
const DIVE: Dive = Dive {
    mode: 0x3c,
    frames: 0xe,
    vulnerable: [0..0xe, 0..0xe],
    catch_boxes: [
        Around::new(-0x3c, -0x3c, 0x28, 0x28),
        Around::new(-0x28, -0x3c, 0x3c, 0x28),
        Around::new(-0x32, -0x46, 0x32, 0x1e),
        Around::new(-0x32, -0x1e, 0x32, 0x46),
        Around::new(-0x3c, -0x3c, 0x28, 0x28),
        Around::new(-0x28, -0x3c, 0x3c, 0x28),
        Around::new(-0x3c, -0x28, 0x28, 0x3c),
        Around::new(-0x28, -0x28, 0x3c, 0x3c),
    ],
    catch_until: 0xe,
    anim_rate: 0.2,
    brake: 0.85,
    receptions: [0x38, 0x37, 0x39, 0x3a, 0x39, 0x39, 0x3a, 0x3a],
    push: 1.4,
    whirl: None,
    p1_brakes_forward: false,
};

/// États `0x15..0x1c`. Rend vrai à la fin du plongeon, où le cerveau
/// ordinateur s'arrête.
pub fn diving(m: &mut Match, j: usize) -> bool {
    if m.players[j].substate < 0xb {
        decide_as(m, DIVE.mode, ai::DIVE_MODE, j);
    } else {
        decide(m, 999999, j);
    }
    if m.players[j].substate == 1 {
        m.sounds.push(0xc9);
    }
    m.players[j].substate += 1;
    let p = &mut m.players[j];
    if DIVE.frames <= p.substate {
        p.state = 10;
        p.substate = 0;
        return true;
    }
    get_hit(m, j);
    m.mark_trail(j, 10);
    // Renversée dans l'image, elle n'a plus de boîte de plongeon, et son
    // compte est reparti de zéro.
    let p = &mut m.players[j];
    let substate = p.substate;
    if (0x15..=0x1c).contains(&p.state) {
        p.catch_box = DIVE.catch_boxes[(p.state - 0x15) as usize].at(p.x, p.y);
    }
    dive_trail(m, j, substate);
    let p = &m.players[j];
    let touches = collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, 30.0);
    if substate < 4 {
        if !m.disc.field_5f && touches {
            deflect(m, j, 1.5, ParrySpray::Right, false);
        }
    } else if !m.disc.uncatchable && touches {
        dive_catch(m, j, &DIVE);
    }
    false
}
