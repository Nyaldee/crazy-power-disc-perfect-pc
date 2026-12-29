//! Les coups de la sorte 2 dans le cerveau (états `100..0x98`, hors du
//! moteur commun), d'après `FUN_004b86d0` (joueur 0) et `FUN_004d9860`
//! (joueur 1).
//!
//! La ruée (C à l'état prêt, ou en saut) : tant que C est tenu, la sorte 2
//! file dans toutes les directions en payant sa jauge, enveloppée d'un halo
//! (les effets `0x1d` et `0x1a`, qui la suivent) ; elle cueille le disque au
//! passage et le garde en courant, puis le relâche droit devant, ou en
//! courbe vers le haut ou le bas. En l'air, elle se dirige moins vite, sans
//! lueur, et retrouve à l'atterrissage l'état correspondant au sol.
//!
//! Le C au rattrapage (`0x78`) rebondit en arrière et pose le disque en
//! l'air devant (`0x98`), dans une gerbe d'éclats.
//!
//! Le C en tenue (`0x82`) lance le disque piloté, qui vire quand on le lâche
//! ([`super::disc`]). Le ←→C en tenue (`0x8c..0x94`) est le super, dans
//! [`super::super_throw`].
//!
//! Le ←→C au rattrapage (`0x96..0x98`) téléguide le disque, dans
//! [`super::remote`].
//!
//! Le joueur 1 frappe en miroir ; les écarts du jeu entre les deux joueurs
//! sont repris là où ils se trouvent.
//!
//! L'ordinateur (`FUN_004f9ed0`) suit ici les tranches de sa décision propres
//! à ces coups ([`super::cpu`]) : il se dirige à la boussole (`Heading`),
//! relâche C au hasard, et tire ses lâchers dans sa variante.

use crate::engine::flaws::Flaw;
use super::remote;
use super::super_throw::{self, Shift};
use crate::engine::effects::Shard;
use crate::engine::fighter::hit::get_hit;
use crate::engine::fighter::receive::check_goal_line;
use crate::engine::fighter::{Tilt, cpu_move, decide, decide_as, fx, side, tilt};
use crate::engine::{Match, collide_box, math};

/// Les états de coup de la sorte 2 dans le cerveau ; `None` pour un état
/// commun, sinon vrai si le cerveau ordinateur s'arrête là.
pub fn brain(m: &mut Match, j: usize) -> Option<bool> {
    match m.players[j].state {
        100 | 0x6a => rush(m, j, Footing::Ground),
        0x6e => rush(m, j, Footing::Air),
        0x65 | 0x6b => carry(m, j),
        0x6f => air_carry(m, j),
        0x66 => release(m, j, Release::STRAIGHT),
        0x67 => release(m, j, Release::UP),
        0x68 => release(m, j, Release::DOWN),
        0x69 => carry_catch(m, j, Footing::Ground),
        0x73 => carry_catch(m, j, Footing::Air),
        0x70 => air_release(m, j),
        0x78 => catch_bounce(m, j),
        0x82 => pilot_throw(m, j),
        0x8c => super_throw::launch(m, j),
        0x8d => super_throw::follow(m, j),
        0x94 => super_throw::stop(m, j),
        0x93 => super_throw::charge(m, j),
        0x8e => super_throw::relaunch(m, j, Shift::None),
        0x91 => super_throw::relaunch(m, j, Shift::Up),
        0x92 => super_throw::relaunch(m, j, Shift::Down),
        0x96 => return Some(remote::rise(m, j)),
        0x97 => return Some(remote::hover(m, j)),
        0x98 => remote::fall(m, j),
        _ => return None,
    }
    Some(false)
}

/// La ruée au sol ou en l'air.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Footing {
    Ground,
    Air,
}

impl Footing {
    /// La poussée de chaque direction tenue.
    fn push(self) -> f32 {
        match self {
            Footing::Ground => 1.0,
            Footing::Air => 0.4,
        }
    }

    /// La décision que suit l'ordinateur dans la ruée.
    fn cpu_mode(self) -> i32 {
        match self {
            Footing::Ground => 0x46,
            Footing::Air => 0x5a,
        }
    }
}

/// Les directions que suit la sorte 2. Le joueur les tient ; l'ordinateur
/// les lit sur la boussole de [`Match::ai_move`] : 1 vers la droite de
/// l'écran, puis dans le sens des aiguilles d'une montre jusqu'à 8, en haut
/// à droite.
pub(super) struct Heading {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

impl Heading {
    pub(super) fn of(m: &Match, j: usize) -> Heading {
        match cpu_move(m, j) {
            Some(c) => Heading {
                left: matches!(c, 4..=6),
                right: matches!(c, 1 | 2 | 8),
                up: matches!(c, 6..=8),
                down: matches!(c, 2..=4),
            },
            None => {
                let input = &m.input[j];
                Heading {
                    left: input.left,
                    right: input.right,
                    up: input.up,
                    down: input.down,
                }
            }
        }
    }
}

/// C reste-t-il tenu dans la ruée ? L'ordinateur le relâche à chaque image
/// avec `89 − 2 × niveau` chances sur 100.
fn keeps_rushing(m: &mut Match, j: usize) -> bool {
    if cpu_move(m, j).is_some() {
        m.rand_mod(100) <= m.cpu_level * 2 + 10
    } else {
        m.players[j].held[2]
    }
}

/// C reste-t-il tenu, disque en main ? L'ordinateur le relâche à chaque
/// image avec `niveau + 5` chances sur 100.
fn keeps_carrying(m: &mut Match, j: usize) -> bool {
    if cpu_move(m, j).is_some() {
        m.cpu_level + 5 <= m.rand_mod(100)
    } else {
        m.players[j].held[2]
    }
}

/// La traînée de la ruée : cinq entrées, une image sur quatre.
fn rush_trail(m: &mut Match, j: usize) {
    m.mark_trail_every(j, 5, 4);
}

/// Le halo de la ruée, une image sur trois : une lueur `0xf` au sol, un
/// anneau `0x1d` de bleu tiré au hasard, et une étincelle `0x1a` de teinte
/// `tint`, écrite directement dans la réserve (et tirée au hasard seulement
/// s'il y reste une place).
pub(super) fn halo(m: &mut Match, j: usize, footing: Footing, tint: [f32; 3]) {
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    if footing == Footing::Ground {
        fx(m, j, 0xf, 0, 0.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
    }
    let blue = m.rand_mod(10) as f32 * 0.1;
    let angle = m.rand_mod(360) as f32;
    fx(m, j, 0x1d, 0, angle, x, y, z, 0.0, 0.3, 0.3, blue);
    if m.fx.has_room(0x1a, j) {
        let angle = m.rand_mod(360) as f32;
        let [r, g, b] = tint;
        fx(m, j, 0x1a, 0, angle, x, y, z, 0.0, r, g, b);
    }
}

/// Les anneaux `0x1d` du joueur `owner` suivent le joueur `j`.
fn follow_halo(m: &mut Match, j: usize, owner: usize) {
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    for e in m.fx.each_mut(0x1d, owner) {
        (e.x, e.y, e.z) = (x, y, z);
    }
}

/// Cinq particules autour du joueur, chaque image.
fn sparkle(m: &mut Match, j: usize) {
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    for _ in 0..5 {
        let angle = m.rand_mod(360) as f32;
        let vz = -(m.rand_mod(10) as f32);
        let speed = m.rand_mod(10) as f32;
        m.fx_emit_a(x, y, z, [0.5, 0.3, 0.2], speed, vz, angle);
    }
}

/// La ruée se dirige : chaque direction tenue pousse ; sans aucune, la
/// vitesse retombe de 0,1 par image vers 0. L'ordinateur pousse de 1 même
/// en l'air, et ne laisse retomber sa vitesse que sur la variante 10.
fn steer(m: &mut Match, j: usize, footing: Footing) {
    let Heading {
        left,
        right,
        up,
        down,
    } = Heading::of(m, j);
    let (push, eases) = match cpu_move(m, j) {
        Some(choice) => (1.0, choice == 10),
        None => (footing.push(), !(left || right || up || down)),
    };
    let p = &mut m.players[j];
    if left {
        p.vx -= push;
    }
    if right {
        p.vx += push;
    }
    if up {
        p.vy -= push;
    }
    if down {
        p.vy += push;
    }
    if eases {
        brake(&mut p.vx);
        brake(&mut p.vy);
    }
}

fn brake(v: &mut f32) {
    *v += if *v <= 0.0 { 0.1 } else { -0.1 };
    if -0.1 <= *v && *v <= 0.1 {
        *v = 0.0;
    }
}

/// États 100 et `0x6a` (son entrée, ramenée à 100 au bout de six images),
/// et `0x6e` en l'air : la ruée, C tenu. Elle coûte 0,2 de jauge par image ;
/// jauge vide, la sorte 2 s'essouffle (`0x62`, en l'air `99`) ; C relâché,
/// elle s'arrête après sa dixième image (en l'air, elle plane : `9`). Une
/// boîte de ±50 cueille le disque au vol. L'atterrissage de `0x6e` est dans
/// la physique.
fn rush(m: &mut Match, j: usize, footing: Footing) {
    decide_as(m, 99999, footing.cpu_mode(), j);
    rush_trail(m, j);
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let substate = m.players[j].substate;
    if substate == 1 {
        m.sounds.push(0x50);
        if footing == Footing::Ground {
            fx(m, j, 0xf, 0, 40.0, x, y, z, 0.0, 1.0, 0.8, 0.6);
        }
    }
    if substate % 10 == 0 {
        m.sounds.push(0x51);
    }
    let (xi, yi) = (x as i32, y as i32);
    m.players[j].catch_box = [xi - 0x32, yi - 0x32, xi + 0x32, yi + 0x32];
    if substate % 3 == 0 {
        halo(m, j, footing, [0.4, 0.6, 0.2]);
    }
    follow_halo(m, j, j);
    sparkle(m, j);
    let (winded, done) = match footing {
        Footing::Ground => (0x62, 0),
        Footing::Air => (99, 9),
    };
    let p = &mut m.players[j];
    p.substate += 1;
    if p.state == 0x6a && p.substate == 6 {
        p.state = 100;
        p.substate = 0;
    }
    if p.anim_phase < 1.0 {
        p.state = winded;
        p.substate = 0;
    } else if keeps_rushing(m, j) {
        m.players[j].anim_phase -= 0.2;
    } else if 9 < m.players[j].substate {
        let p = &mut m.players[j];
        p.state = done;
        p.substate = 0;
    }
    steer(m, j, footing);
    let p = &m.players[j];
    if !m.disc.field_5f && collide_box(p.catch_box, p.z, m.disc.hitbox, m.disc.z, 40.0) {
        rush_catch(m, j, footing);
    }
}

/// La ruée cueille le disque : la sorte 2 l'emporte (`0x69`, en l'air
/// `0x73`) avec l'élan du disque (×1,6) pendant un cinquième de sa quantité
/// de mouvement, en images, et sa vitesse la recharge. Au sol, le disque est
/// tenu (`6`) et l'élan vertical retombe ; en l'air, il est rattrapé
/// (`0x32`) à la hauteur du joueur. Les gerbes partent 40 devant le
/// joueur.
fn rush_catch(m: &mut Match, j: usize, footing: Footing) {
    let s = side(j);
    m.sounds.push(5);
    let d = &mut m.disc;
    d.hitbox = [0; 4];
    d.vx = d.vx.abs();
    d.vy = d.vy.abs();
    let push = (d.vx + d.vy) * 0.3;
    m.players[j].anim_phase += push;
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let turn = if j == 0 { 0.0 } else { 180.0 };
    fx(
        m,
        j,
        0xb,
        0,
        turn,
        x + 40.0 * s,
        y - 10.0,
        0.0,
        0.0,
        0.2,
        0.2,
        1.0,
    );
    for _ in 0..2 {
        let angle = m.rand_mod(360) as f32;
        fx(
            m,
            j,
            8,
            0,
            angle,
            x + 10.0 * s,
            y - 25.0,
            0.0,
            0.0,
            0.5,
            1.0,
            0.3,
        );
    }
    let spray_x = match footing {
        Footing::Ground => x + 40.0 * m.flair_side(j),
        Footing::Air => x + 40.0 * s,
    };
    let dz = m.disc.z;
    for _ in 0..50 {
        let angle = (m.rand_mod(180) - 90) as f32;
        let vz = -(m.rand_mod(5) as f32);
        let speed = m.rand_mod(10) as f32;
        m.fx_emit_a(spray_x, y - 10.0, dz, [0.2, 0.4, 1.0], speed, vz, angle);
    }
    for _ in 0..8 {
        let angle = m.rand_mod(360) as f32;
        let speed = (m.rand_mod(6) + 2) as f32;
        m.fx_emit_b(spray_x, y - 10.0, dz, [0.0, 0.3, 0.3], speed, angle);
    }
    let (disc_z, disc_state, state) = match footing {
        Footing::Ground => (-10.0, 6, 0x69),
        Footing::Air => (z - 10.0, 0x32, 0x73),
    };
    m.disc.z = disc_z;
    m.disc.state = disc_state;
    m.freeze += 3;
    let momentum = m.disc.momentum;
    let p = &mut m.players[j];
    p.state = state;
    let weight: i32 = momentum.iter().map(|v| (*v as i32).abs()).sum();
    p.substate = (weight as f32 * 0.2) as i32;
    p.vx = momentum[0] * 1.6;
    p.vy = momentum[1] * 1.6;
    if footing == Footing::Ground {
        p.speed = 0.0;
    }
}

/// Le disque tenu suit le joueur, qui n'a plus de boîte de rattrapage ; en
/// l'air, il le porte 10 au-dessus de lui.
fn carry_disc(m: &mut Match, j: usize, footing: Footing) {
    let p = &mut m.players[j];
    p.catch_box = [0; 4];
    m.disc.x = p.x;
    m.disc.y = p.y;
    if footing == Footing::Air {
        m.disc.z = p.z - 10.0;
    }
}

/// À l'atterrissage, la ruée en l'air retrouve son état au sol, disque en
/// main.
fn land_with_disc(m: &mut Match, j: usize, state: i32) {
    let p = &mut m.players[j];
    if 0.0 <= p.z {
        p.state = state;
        p.z = 0.0;
        m.disc.state = 6;
    }
}

/// États `0x69` et `0x73` en l'air : la ruée emporte le disque cueilli, tant
/// que dure son élan, puis continue en le tenant (`0x65`, en l'air `0x6f`).
/// Le halo vire à l'orange. Repoussée derrière sa ligne, elle est projetée ;
/// au sol, elle reprend l'échelle 1 dans une gerbe d'éclats. L'ordinateur
/// ne s'y dirige pas : il pousse vers l'avant.
fn carry_catch(m: &mut Match, j: usize, footing: Footing) {
    decide(m, 99999, j);
    rush_trail(m, j);
    if m.players[j].substate % 10 == 0 {
        m.sounds.push(0x51);
    }
    carry_disc(m, j, footing);
    if m.players[j].substate % 3 == 0 {
        halo(m, j, footing, [1.0, 0.6, 0.2]);
    }
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    for e in m.fx.each_mut(0x1d, j) {
        (e.x, e.y, e.z) = (x, y, z);
        e.color = [0.8, 0.3, 0.2];
    }
    for e in m.fx.each_mut(0x1a, j) {
        e.color = [1.0, 0.6, 0.2];
    }
    sparkle(m, j);
    let p = &mut m.players[j];
    p.substate -= 1;
    if p.substate < 1 {
        p.substate = 0;
        p.state = match footing {
            Footing::Ground => 0x65,
            Footing::Air => 0x6f,
        };
    }
    if footing == Footing::Air {
        land_with_disc(m, j, 0x69);
    }
    if cpu_move(m, j).is_some() {
        m.players[j].vx += footing.push() * side(j);
    } else {
        steer(m, j, footing);
    }
    if check_goal_line(m, j, true) && footing == Footing::Ground {
        m.players[j].facing_scale = 1.0;
        // Les éclats du joueur 1 partent d'un éventail décalé, plus étroit.
        for _ in 0..6 {
            let angle = if j == 0 {
                (m.rand_mod(160) - 80) as f32
            } else {
                m.rand_mod(80) as f32 + 160.0
            };
            fx(m, j, 9, 0, angle, x, y, z, 0.0, 1.0, 0.4, 0.2);
        }
    }
}

/// États `0x65` et `0x6b` (son entrée, ramenée à `0x65` au bout de six
/// images) : la ruée, disque en main. Elle coûte 0,4 de jauge par image ; à
/// jauge vide ou C relâché, la sorte 2 lâche le disque : vers le bas si le
/// bas est tenu (`0x68`), vers le haut (`0x67`), sinon droit (`0x66`).
/// L'ordinateur tire son lâcher au hasard.
fn carry(m: &mut Match, j: usize) {
    decide_as(m, 99999, 0x50, j);
    rush_trail(m, j);
    if m.players[j].substate % 10 == 0 {
        m.sounds.push(0x51);
    }
    carry_disc(m, j, Footing::Ground);
    if m.players[j].substate % 3 == 0 {
        halo(m, j, Footing::Ground, [0.4, 0.6, 0.2]);
    }
    follow_halo(m, j, if m.has(Flaw::HaloPull) { 0 } else { j });
    sparkle(m, j);
    let p = &mut m.players[j];
    p.substate += 1;
    if p.state == 0x6b && p.substate == 6 {
        p.state = 0x65;
        p.substate = 0;
    }
    if m.players[j].anim_phase < 1.0 || !keeps_carrying(m, j) {
        let input = m.input[j];
        let state = if cpu_move(m, j).is_some() {
            [0x68, 0x67, 0x66][m.rand_mod(3) as usize]
        } else if input.down {
            0x68
        } else if input.up {
            0x67
        } else {
            0x66
        };
        let p = &mut m.players[j];
        p.state = state;
        p.facing_scale = 1.0;
        p.substate = 0;
    } else {
        m.players[j].anim_phase -= 0.4;
    }
    steer(m, j, Footing::Ground);
    check_goal_line(m, j, true);
}

/// État `0x6f` : la ruée en l'air, disque en main. À jauge vide ou C
/// relâché, la sorte 2 le lâche (`0x70`) en reprenant un élan de 6 ;
/// l'ordinateur tire alors la direction de son lâcher.
fn air_carry(m: &mut Match, j: usize) {
    decide_as(m, 99999, 100, j);
    rush_trail(m, j);
    if m.players[j].substate % 10 == 0 {
        m.sounds.push(0x51);
    }
    carry_disc(m, j, Footing::Air);
    if m.players[j].substate % 3 == 0 {
        halo(m, j, Footing::Air, [0.4, 0.6, 0.2]);
    }
    follow_halo(m, j, j);
    sparkle(m, j);
    m.players[j].substate += 1;
    if m.players[j].anim_phase < 1.0 || !keeps_carrying(m, j) {
        let p = &mut m.players[j];
        p.state = 0x70;
        p.facing_scale = 1.0;
        p.substate = 0;
        p.speed = 6.0;
        if cpu_move(m, j).is_some() {
            m.ai_move = m.rand_mod(3);
        }
    } else {
        m.players[j].anim_phase -= 0.4;
    }
    land_with_disc(m, j, 0x65);
    steer(m, j, Footing::Air);
    check_goal_line(m, j, true);
}

/// Le cri d'un lâcher : un souffle et l'une de quatre voix.
fn release_shout(m: &mut Match) {
    m.sounds.push(1);
    let voice = [0x5a, 0x5b, 0x61, 0x62][m.rand_mod(4) as usize];
    m.sounds.push(voice);
}

/// État `0x70` : le lâcher en l'air, à la 11e image. Le disque part de 80
/// devant, en lob (`0xd`) droit, ou à 25° vers le haut ou le bas ; l'arrière
/// tenu (pour l'ordinateur, la variante 3, qu'il ne tire jamais) le fait
/// rebondir (`0xe`) plus haut. La retombée est celle des relances
/// ([`crate::engine::fighter::physics::relaunch`]). Le joueur 1 ne pose pas
/// le compteur du disque.
fn air_release(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    rush_trail(m, j);
    if m.players[j].substate == 2 {
        release_shout(m);
    }
    if m.players[j].substate < 10 {
        m.players[j].substate += 1;
    }
    if m.players[j].substate == 0xb {
        launch_trail(m);
        lob_release(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 9;
        p.substate = 0;
    }
    get_hit(m, j);
}

fn lob_release(m: &mut Match, j: usize) {
    let s = side(j);
    let aim = tilt(m, j);
    let input = &m.input[j];
    let back = match cpu_move(m, j) {
        Some(choice) => choice == 3,
        None if j == 0 => input.left,
        None => input.right,
    };
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let d = &mut m.disc;
    d.x = x + 80.0 * s;
    d.y = y;
    d.z = z - 10.0;
    if j == 0 {
        d.settle_timer = 10;
    }
    let angle: f32 = match aim {
        Tilt::Up => -25.0,
        Tilt::Down => 25.0,
        Tilt::Straight => 0.0,
    };
    // `cos · 13 / 1,2` et `2 · cos · 1,2`, calculés en double (le sinus de 0
    // est nul : le lob droit part sans vitesse verticale).
    let rad = math::DEG2RAD * angle;
    let (cos, sin) = (math::cos(rad), math::sin(rad));
    let scale = f64::from(1.2f32);
    d.vx = (cos * 13.0 / scale) as f32 * s;
    d.vy = (sin * 13.0 / scale) as f32;
    d.vz = -8.75;
    d.momentum = [
        ((cos + cos) * scale) as f32 * s,
        ((sin + sin) * scale) as f32,
        10.8,
    ];
    if back {
        d.state = 0xe;
        d.vz = 11.0;
        d.momentum[2] = 6.0;
    } else {
        d.state = 0xd;
    }
    let dz = d.z;
    lob_flash(m, j, dz);
}

/// La gerbe d'un lob lancé à la hauteur `dz` : cinquante étincelles bleues
/// autour du joueur et un trait `0xd` vers l'arrière (35°, ou 145° pour le
/// joueur 1), décalé de la hauteur.
pub(super) fn lob_flash(m: &mut Match, j: usize, dz: f32) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, dz, [0.2, 0.4, 1.0], speed, vz, angle);
    }
    let (turn, fx_x) = if j == 0 {
        (35.0, (x - 20.0) - dz)
    } else {
        (145.0, x + 20.0 + dz)
    };
    fx(m, j, 0xd, 0, turn, fx_x, y - 40.0, dz, 0.0, 0.2, 0.4, 1.0);
}

/// Un lâcher de la ruée : quand il part, combien de temps la pose grandit,
/// et quand elle finit.
struct Release {
    /// Le sous-compteur du lâcher ; il avance de deux par image avant.
    at: i32,
    /// La pose tient à ce sous-compteur, et l'échelle y gagne 0,1 par image,
    /// tant que `limit − 10 · échelle` reste positif.
    hold_at: i32,
    limit: f32,
    /// Le retour à l'état prêt, passé ce sous-compteur.
    done_after: i32,
    throw: fn(&mut Match, usize),
}

impl Release {
    const STRAIGHT: Release = Release {
        at: 0xb,
        hold_at: 0x13,
        limit: 20.0,
        done_after: 0x17,
        throw: throw_straight,
    };
    const UP: Release = Release {
        at: 0xf,
        hold_at: 0x18,
        limit: 18.0,
        done_after: 0x25,
        throw: |m, j| throw_curved(m, j, true),
    };
    const DOWN: Release = Release {
        at: 0xf,
        hold_at: 0x19,
        limit: 18.0,
        done_after: 0x25,
        throw: |m, j| throw_curved(m, j, false),
    };
}

/// États `0x66..0x68` : le lâcher, un cri, puis la pose qui grandit.
fn release(m: &mut Match, j: usize, r: Release) {
    decide(m, 99999, j);
    rush_trail(m, j);
    if m.players[j].substate == 2 {
        release_shout(m);
    }
    let p = &mut m.players[j];
    if p.substate < r.at - 1 {
        p.substate += 1;
    }
    p.substate += 1;
    if p.substate == r.at {
        launch_trail(m);
        (r.throw)(m, j);
    }
    let p = &mut m.players[j];
    if p.substate == r.hold_at && 0.0 < r.limit - p.facing_scale * 10.0 {
        p.substate -= 1;
        p.facing_scale += 0.1;
    }
    if r.done_after < p.substate {
        p.facing_scale = 1.0;
        p.state = 0;
        p.substate = 0;
    }
    get_hit(m, j);
}

/// La traînée du disque lancé : effacée, puis vingt entrées, une sur deux.
pub(super) fn launch_trail(m: &mut Match) {
    m.reset_disc_trail();
    m.disc_trail_length = 0x14;
    m.disc_trail_step = 2;
}

/// Le lâcher droit (`0x66`) : le disque glisse (`1`) à 16 vers l'adversaire,
/// depuis 45 devant. Le joueur 0 le lance avec un compteur de 14 et coupe
/// sa vitesse verticale ; le joueur 1 part de 0 et la laisse.
fn throw_straight(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y) = (m.players[j].x, m.players[j].y);
    let d = &mut m.disc;
    d.x = x + 45.0 * s;
    d.y = y;
    d.state = 1;
    d.settle_timer = if j == 0 { 0xe } else { 0 };
    d.z = -10.0;
    d.vx = math::polar(0.0, 16.0).0 * s;
    d.vy = 0.0;
    if j == 0 {
        d.vz = 0.0;
    }
    d.momentum = [math::polar(0.0, 2.0).0 * s, 0.0, 12.0];
    let heading = if 0.0 <= d.vx { 0.0 } else { 180.0 };
    let (dx, dy) = (d.x, d.y);
    m.fx_spawn(5, 0, heading, dx - 400.0, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    let turn = if j == 0 { 0.0 } else { 180.0 };
    fx(
        m,
        j,
        0xd,
        0,
        turn,
        x - 20.0 * s,
        y + 10.0,
        0.0,
        0.0,
        0.2,
        0.4,
        1.0,
    );
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 3) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
    }
}

/// Les lâchers en courbe (`0x67` vers le haut, `0x68` vers le bas) : le
/// disque part en courbe (`2`) à 15, depuis 30 devant et 30 au-dessus ou
/// au-dessous, à 60° de l'axe. Le joueur 0 le lance avec un compteur de 14.
/// Le joueur 1 part de 0.
fn throw_curved(m: &mut Match, j: usize, up: bool) {
    let s = side(j);
    let (x, y) = (m.players[j].x, m.players[j].y);
    let (angle, rate) = match (j, up) {
        (0, true) => (-60.0, 3.5),
        (0, false) => (60.0, -3.5),
        (_, true) => (-120.0, -3.5),
        (_, false) => (120.0, 3.5),
    };
    // L'angle est déjà celui de chaque côté.
    let way = if m.has(Flaw::CurveStart) { s } else { 1.0 };
    let d = &mut m.disc;
    d.z = -10.0;
    d.x = x + 30.0 * s;
    d.y = if up { y - 30.0 } else { y + 30.0 };
    d.state = 2;
    d.settle_timer = if j == 0 { 0xe } else { 0 };
    d.spin_angle = angle;
    d.spin_rate = rate;
    d.spin_speed = 15.0;
    let (vx, vy) = math::polar(angle, d.spin_speed);
    d.vx = vx * way;
    d.vy = vy;
    d.vz = 0.0;
    let (mx, my) = math::polar(angle, 2.0);
    d.momentum = [mx * way, my, 12.0];
    d.field_58 = 2.0;
    let (dx, dy) = (d.x, d.y);
    m.fx_spawn(5, 0, angle, dx, dy, 0.0, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
    }
    let turn = if j == 0 { 0.0 } else { 180.0 };
    let fy = if up { y + 40.0 } else { y - 90.0 };
    fx(
        m,
        j,
        0xd,
        0,
        turn,
        x - 20.0 * s,
        fy,
        0.0,
        0.0,
        0.2,
        0.4,
        1.0,
    );
}

/// État `0x78`, C au rattrapage : un cri à la 6e image ; à la 11e, la
/// sorte 2 rebondit (élan 5, vitesse −4 en x) et pose le disque 80 devant, qui flotte vers l'adversaire
/// (`0x98`) à 4, à 6 l'avant tenu, à 2 l'arrière tenu (pour l'ordinateur,
/// les variantes 2 et 1). Elle retombe en planant (`9`) après la 28e image.
/// Le joueur 1 ne pose pas le compteur du disque.
fn catch_bounce(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 0xf);
    if m.players[j].substate == 6 {
        m.sounds.push(0x52);
        let voice = if m.rand_mod(2) == 0 { 0x5d } else { 0x5e };
        m.sounds.push(voice);
    }
    if m.players[j].substate == 0xb {
        let back = m.recoil_side(j);
        let p = &mut m.players[j];
        p.speed = 5.0;
        p.vx -= 4.0 * back;
        launch_trail(m);
        bounce_release(m, j);
    }
    let p = &mut m.players[j];
    p.substate += 1;
    if 0x1b < p.substate {
        p.facing_scale = 1.0;
        p.state = 9;
        p.substate = 0;
    }
    get_hit(m, j);
}

fn bounce_release(m: &mut Match, j: usize) {
    let s = side(j);
    let input = &m.input[j];
    let (back, forward) = match cpu_move(m, j) {
        Some(choice) => (choice == 1, choice == 2),
        None if j == 0 => (input.left, input.right),
        None => (input.right, input.left),
    };
    let (x, y, z) = (m.players[j].x, m.players[j].y, m.players[j].z);
    let d = &mut m.disc;
    d.x = x + 80.0 * s;
    d.y = y;
    d.z = z - 10.0;
    if j == 0 {
        d.settle_timer = 10;
    }
    let pace = if back {
        2.0
    } else if forward {
        6.0
    } else {
        4.0
    };
    d.vx = math::polar(0.0, pace).0 * s;
    d.vy = 0.0;
    d.vz = 2.0;
    d.momentum = [math::polar(0.0, 5.0).0 * s, 0.0, 12.0];
    d.state = 0x98;
    let dz = d.z;
    for _ in 0..20 {
        let angle = m.rand_mod(360) as f32;
        let speed = m.rand_mod(30) as f32;
        m.fx_emit_b(x + 20.0 * m.flair_side(j), y, z, [0.4, 0.2, 0.6], speed, angle);
    }
    // Les effets partent du joueur, décalés de la hauteur du disque vers
    // l'arrière.
    let fx_x = x - dz * s;
    let (streak, flash) = if j == 0 {
        (-70.0, 20.0)
    } else {
        (250.0, 160.0)
    };
    fx(m, j, 0xd, 0, streak, fx_x, y - 40.0, dz, 0.0, 0.2, 0.4, 1.0);
    fx(m, j, 0xf, 0, 30.0, fx_x, y, z, 0.0, 0.2, 0.6, 1.0);
    let kind = if m.rand_mod(2) == 0 { 0x15 } else { 0x16 };
    fx(m, j, kind, 0, flash, fx_x, y, z, 0.0, 0.2, 0.6, 1.0);
    let drift = if j == 0 { 6.0 } else { 9.0 };
    let burst = Burst {
        turn: -90.0,
        vx: (15, drift),
        vy: (10, 5.0),
        drop: 12,
    };
    shatter(m, j, 10, (fx_x, y, z - 20.0), burst);
}

/// État `0x82`, C en tenue : un cri à la 5e image ; à la 11e, une gerbe, le
/// disque posé 45 devant part piloté (`0x6a` pour le joueur 0, `0x6b` pour
/// le joueur 1, voir [`super::disc`]) à 4, droit ou à 20° vers le haut ou le
/// bas, et la pose grandit jusqu'au retour à l'état prêt après la 24e image.
fn pilot_throw(m: &mut Match, j: usize) {
    decide(m, 99999, j);
    m.mark_trail(j, 10);
    if m.players[j].substate == 4 {
        m.sounds.push(0x53);
        let voice = if m.rand_mod(2) == 0 { 0x5f } else { 0x60 };
        m.sounds.push(voice);
    }
    if m.players[j].substate == 10 {
        pilot_flash(m, j);
    }
    if m.players[j].substate == 0xc {
        let s = side(j);
        let (x, y) = (m.players[j].x, m.players[j].y);
        fx(
            m,
            j,
            0xd,
            0,
            heading(j),
            x + 40.0 * s,
            y + 20.0,
            0.0,
            0.0,
            0.2,
            0.4,
            1.0,
        );
    }
    m.players[j].substate += 1;
    if m.players[j].substate == 0xb {
        pilot_release(m, j);
    }
    let p = &mut m.players[j];
    if p.substate == 0x13 && 0.0 < 20.0 - p.facing_scale * 10.0 {
        p.substate -= 1;
        p.facing_scale += 0.1;
    }
    if 0x17 < p.substate {
        p.facing_scale = 1.0;
        p.state = 0;
        p.substate = 0;
    }
    get_hit(m, j);
}

/// L'élan du lancer piloté : la gerbe, les éclairs et la traînée du disque,
/// trente entrées une sur deux.
fn pilot_flash(m: &mut Match, j: usize) {
    let s = side(j);
    m.players[j].facing_scale = 1.0;
    let (x, y) = (m.players[j].x, m.players[j].y);
    for _ in 0..50 {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 8) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, 0.0, [0.2, 0.4, 1.0], speed, vz, angle);
    }
    fx(
        m,
        j,
        3,
        1,
        0.0,
        x + 60.0 * s,
        y - 10.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
    );
    fx(
        m,
        j,
        0xd,
        0,
        heading(j),
        x - 20.0 * s,
        y + 10.0,
        0.0,
        0.0,
        0.2,
        0.4,
        1.0,
    );
    fx(m, j, 0x12, 0, heading(j), x, y, 0.0, 0.0, 1.0, 0.7, 0.4);
    flares(m, j);
    m.reset_disc_trail();
    m.disc_trail_length = 0x1e;
    m.disc_trail_step = 2;
}

/// L'angle d'un effet tourné vers l'adversaire : 0° pour le joueur 0, 180°
/// pour le joueur 1.
pub(super) fn heading(j: usize) -> f32 {
    if j == 0 { 0.0 } else { 180.0 }
}

/// Les deux éclairs `0x1f` des lancers puissants, l'un tourné vers
/// l'arrière, l'autre vers l'avant.
pub(super) fn flares(m: &mut Match, j: usize) {
    let (x, y) = (m.players[j].x, m.players[j].y);
    let ahead = heading(j);
    fx(m, j, 0x1f, 0, 180.0 - ahead, x, y, 0.0, 0.0, 1.0, 1.0, 0.8);
    fx(m, j, 0x1f, 0, ahead, x, y, 0.0, 0.0, 0.8, 0.7, 0.5);
}

/// Le disque lâché par le lancer piloté, dans une lueur de la scène.
fn pilot_release(m: &mut Match, j: usize) {
    let s = side(j);
    let (x, y) = (m.players[j].x, m.players[j].y);
    let aim = tilt(m, j);
    let d = &mut m.disc;
    d.x = x + 45.0 * s;
    d.y = y;
    d.z = -10.0;
    d.state = if j == 0 { 0x6a } else { 0x6b };
    let (dx, dy, dz) = (d.x, d.y, d.z);
    m.fx_spawn(0x1e, 0, heading(j), dx, dy, dz, 0.0, 1.0, 0.8, 0.4);
    let angle: f32 = match aim {
        Tilt::Up => -20.0,
        Tilt::Down => 20.0,
        Tilt::Straight => 0.0,
    };
    let (vx, vy) = math::polar(angle, 4.0);
    let (mx, my) = math::polar(angle, 3.0);
    let d = &mut m.disc;
    d.vx = vx * s;
    d.vy = vy;
    d.momentum = [mx * s, my, 15.0];
}

/// Les tirages d'une gerbe d'éclats : l'angle (sous 180°, plus `turn`), la
/// vitesse en x et en y (sous la borne, moins le décalage), la chute (vers le
/// haut, sous `drop`).
#[derive(Clone, Copy)]
pub(super) struct Burst {
    pub turn: f32,
    pub vx: (i32, f32),
    pub vy: (i32, f32),
    pub drop: i32,
}

/// Une gerbe de `count` éclats de l'émetteur, partis de `at`, chacun
/// tournant sur lui-même et d'une teinte tirée au hasard. Comme dans le jeu,
/// un éclat sans place libre ne tire rien.
pub(super) fn shatter(m: &mut Match, emitter: usize, count: usize, at: (f32, f32, f32), b: Burst) {
    let (x, y, z) = at;
    for _ in 0..count {
        if !m.fx.has_shard_room(emitter) {
            continue;
        }
        let angle = m.rand_mod(180) as f32 + b.turn;
        let vx = m.rand_mod(b.vx.0) as f32 - b.vx.1;
        let vy = m.rand_mod(b.vy.0) as f32 - b.vy.1;
        let vz = -(m.rand_mod(b.drop) as f32);
        let spin = m.rand_mod(20) as f32 + 1.0;
        let color = [0; 3].map(|_| m.rand_mod(10) as f32 * 0.1);
        m.fx.emit_shard(
            emitter,
            Shard {
                timer: 0,
                angle,
                x,
                y,
                z,
                vx,
                vy,
                vz,
                spin,
                color,
            },
        );
    }
}
