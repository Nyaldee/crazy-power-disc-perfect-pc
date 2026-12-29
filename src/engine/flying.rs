//! Les quatre disques volants (`+0x2cc8`) : leurs durées (`discs_timers`,
//! `FUN_0044d2c0`) et leur vol (`discs_physics`, `FUN_0044db90`), appelés
//! l'un après l'autre pour chaque entrée, active ou non, à chaque image.
//!
//! Les états suivent ceux du disque principal : `1`/`0x8c`/`0x96`/`0x97` le
//! vol à plat qui rebondit sur les murs, `9`/`10`/`0x9b` et `0x1fe` les
//! cloches qui retombent, `0xb`/`0x95`/`0x9a` et `0x1ff` les glissades au sol,
//! `0x14`/`0x15`/`0x98`/`0x99` et `0x208`/`0x209` les rebonds sur la ligne de
//! but, `0x16`/`0x17` et `0x20a`/`0x20b` le repos avant de disparaître.

use crate::engine::flaws::Flaw;
use crate::engine::{Flying, Match, TRAIL_SHIFTED, TrailPoint};

/// Les entrées de la traînée de chaque disque volant, après celles du disque
/// principal.
pub const TRAIL_PER_DISC: usize = 20;

/// `discs_timers` : avance le compteur de l'état et enchaîne les états
/// minutés.
pub fn timers(m: &mut Match, i: usize) {
    m.flying[i].landing_marker = false;
    let f = &mut m.flying[i];
    match f.state {
        0..=5 | 0x8c | 0x96 | 0x97 => wrap(f, 10),
        9 | 10 | 0xd | 0x9b | 0x1fe => {
            f.landing_marker = true;
            wrap(f, 6);
        }
        0xb | 0x95 | 0x9a | 0x1ff => {
            // La glissade soulève de la poussière.
            let (x, y) = (f.x, f.y);
            for _ in 0..10 {
                let angle = m.rand_mod(360) as f32;
                let vz = -((m.rand_mod(5) + 8) as f32);
                let speed = m.rand_mod(20) as f32;
                m.fx_emit_a(x, y, 0.0, [1.0, 0.6, 0.0], speed, vz, angle);
            }
            wrap(&mut m.flying[i], 6);
        }
        0x14 | 0x208 => wrap(f, 0x36),
        0x15 | 0x98 | 0x99 | 0x209 => wrap(f, 0x11),
        0x16 | 0x20a => {
            f.timer += 1;
            if 0x22 < f.timer {
                f.timer = 0;
                f.state = if f.state == 0x16 { 0x17 } else { 0x20b };
            }
        }
        0x17 | 0x20b => {
            let last = if f.state == 0x17 { 0x3b } else { 0x13 };
            f.timer += 1;
            if last < f.timer {
                f.timer = 0;
                f.vanish();
            }
        }
        100 => wrap(f, 3),
        _ => {}
    }
}

/// Le compteur repart de 0 passé `last`.
fn wrap(f: &mut Flying, last: i32) {
    f.timer += 1;
    if last < f.timer {
        f.timer = 0;
    }
}

/// `discs_physics` : une image de vol, puis la traînée du disque.
pub fn physics(m: &mut Match, i: usize) {
    match m.flying[i].state {
        1 | 0x8c | 0x96 | 0x97 => skim(m, i),
        9 => {
            m.flying[i].opacity = 1.0;
            fall(m, i, 0xb, 0.5);
            // Le jeu fait tomber ici le disque principal, pas le volant.
            m.disc.vz -= m.disc.gravity;
        }
        10 | 0x9b => {
            m.flying[i].opacity = 1.0;
            fall(m, i, 0xb, 0.5);
            let f = &mut m.flying[i];
            f.vz -= f.gravity;
        }
        0x1fe => {
            m.flying[i].opacity = 1.0;
            fall(m, i, 0x1ff, 0.5);
            m.flying[i].vz -= 1.05;
        }
        0xb | 0x95 | 0x9a => {
            m.flying[i].opacity = 1.0;
            slide(m, i, 0x14, [-2.0, -2.0], 10.0);
        }
        0x1ff => {
            m.flying[i].opacity = 1.0;
            slide(m, i, 0x208, [2.0, -2.0], 5.0);
        }
        0x14 | 0x15 | 0x98 | 0x99 => bounce(m, i, 0x16),
        0x208 | 0x209 => {
            m.flying[i].opacity = 1.0;
            bounce(m, i, 0x20a);
        }
        0x20a | 0x20b => m.flying[i].opacity = 1.0,
        _ => {}
    }
    let base = TRAIL_SHIFTED + i * TRAIL_PER_DISC;
    m.disc_trail
        .copy_within(base..base + TRAIL_PER_DISC - 1, base + 1);
    let f = &m.flying[i];
    m.disc_trail[base] = TrailPoint {
        state: f.state,
        x: f.x,
        y: f.y,
        z: f.z,
        settle_timer: f.timer,
    };
}

/// Le vol à plat : le disque rapetisse en passant le milieu du court vers le
/// camp où il va, rebondit sur les murs haut et bas, et disparaît en sortant
/// par une ligne de but.
fn skim(m: &mut Match, i: usize) {
    let (left, right, top, bottom, center) = (
        m.court_left,
        m.court_right,
        m.court_top,
        m.court_bottom,
        m.center_x,
    );
    let follows_disc = m.has(Flaw::FlyingSparks);
    let f = &mut m.flying[i];
    f.x += f.vx;
    f.y += f.vy;
    if 0.0 <= f.vx {
        f.opacity = if f.x <= center {
            1.0
        } else {
            1.0 - ((f.x - center) / ((right - center) / 10.0)) / 10.0
        };
    } else {
        f.opacity = if center <= f.x {
            1.0
        } else {
            1.0 - ((center - f.x) / ((center - left) / 10.0)) / 10.0
        };
    }
    if f.opacity <= 0.0 {
        f.opacity = 0.0;
    }
    if f.x <= left || right <= f.x {
        f.vanish();
        return;
    }
    let toward_right = 0.0 <= if follows_disc { m.disc.vx } else { f.vx };
    let (y, color, bump, side) = if f.y <= top {
        (
            top + 1.0,
            [1.0, 0.6, 0.2],
            true,
            if toward_right {
                (0.0, 35.0)
            } else {
                (90.0, -35.0)
            },
        )
    } else if bottom <= f.y {
        (
            bottom - 1.0,
            [1.0, 0.6, 0.0],
            false,
            if toward_right {
                (290.0, 35.0)
            } else {
                (180.0, -35.0)
            },
        )
    } else {
        return;
    };
    m.sounds.push(0xe6);
    f.y = y;
    f.timer = 0;
    f.vy = -f.vy;
    let x = f.x;
    if bump {
        m.bump_top = 10;
    } else {
        m.bump_bottom = 10;
    }
    for _ in 0..0x1e {
        let angle = m.rand_mod(360) as f32;
        let vz = -((m.rand_mod(5) + 5) as f32);
        let speed = m.rand_mod(20) as f32;
        m.fx_emit_a(x, y, 0.0, color, speed, vz, angle);
    }
    let spark_y = if bump { y + 10.0 } else { y - 30.0 };
    m.fx_spawn(4, 0, side.0, x + side.1, spark_y, 0.0, 0.0, 0.0, 0.0, 0.0);
}

/// Une cloche : le disque vole, tenu dans le court, et en touchant le sol
/// passe à `landed`, sa vitesse au sol multipliée par `keep`.
fn fall(m: &mut Match, i: usize, landed: i32, keep: f32) {
    let f = &mut m.flying[i];
    f.x += f.vx;
    f.y += f.vy;
    f.z -= f.vz;
    if f.x <= m.court_left {
        f.x = m.court_left + 1.0;
    } else if f.y <= m.court_top {
        f.y = m.court_top + 1.0;
    } else if m.court_right <= f.x {
        f.x = m.court_right - 1.0;
    } else if m.court_bottom <= f.y {
        f.y = m.court_bottom - 1.0;
    }
    if 0.0 <= f.z {
        f.z = 0.0;
        f.state = landed;
        f.vx *= keep;
        f.vy *= keep;
        f.vz = 0.0;
        f.timer = 0;
        let (x, y) = (f.x, f.y);
        m.fx_spawn(0xf, 0, 0.0, x, y, 0.0, 0.0, 1.0, 0.8, 0.6);
    }
}

/// Une glissade au sol, qui accélère ; les murs haut et bas l'arrêtent en y,
/// une ligne de but la relance en cloche (état `bounced`, vitesse `bounce_vx`
/// depuis la gauche puis la droite, `bounce_vz` vers le haut).
fn slide(m: &mut Match, i: usize, bounced: i32, bounce_vx: [f32; 2], bounce_vz: f32) {
    let f = &mut m.flying[i];
    f.x += f.vx;
    f.y += f.vy;
    let goal = if f.x <= m.court_left {
        f.x = m.court_left + 1.0;
        Some(bounce_vx[0])
    } else if f.y <= m.court_top {
        f.y = m.court_top + 1.0;
        f.vy = 0.0;
        None
    } else if m.court_right <= f.x {
        f.x = m.court_right - 1.0;
        Some(bounce_vx[1])
    } else {
        if m.court_bottom <= f.y {
            f.y = m.court_bottom - 1.0;
            f.vy = 0.0;
        }
        None
    };
    if let Some(vx) = goal {
        f.z = 0.0;
        f.state = bounced;
        f.timer = 0;
        f.vx = vx;
        f.vy = 0.0;
        f.vz = bounce_vz;
    }
    f.vx *= 1.1;
    f.vy *= 1.1;
}

/// Le rebond après la ligne de but : le disque vole tenu dans le court, puis
/// se pose (`rest`).
fn bounce(m: &mut Match, i: usize, rest: i32) {
    let f = &mut m.flying[i];
    f.x += f.vx;
    f.y += f.vy;
    f.z -= f.vz;
    if f.x <= m.court_left {
        f.x = m.court_left + 1.0;
    }
    if f.y <= m.court_top {
        f.y = m.court_top + 1.0;
    }
    if m.court_right <= f.x {
        f.x = m.court_right - 1.0;
    }
    if m.court_bottom <= f.y {
        f.y = m.court_bottom - 1.0;
    }
    if 0.0 <= f.z {
        f.landing_marker = false;
        f.z = 0.0;
        f.state = rest;
        f.vy = 0.0;
        f.vz = 0.0;
        f.timer = 0;
        let (x, y) = (f.x, f.y);
        m.fx_spawn(0xf, 0, 0.0, x, y, 0.0, 0.0, 1.0, 0.8, 0.6);
    }
    m.flying[i].vz -= 0.28;
    // Le jeu pose ici la gravité du disque principal.
    m.disc.gravity = 0.28;
}

impl Flying {
    /// Le disque disparaît : l'entrée se libère, cachée hors du court.
    pub fn vanish(&mut self) {
        self.state = 0;
        self.timer = 0;
        self.x = 0.0;
        self.y = -1000.0;
        self.z = 0.0;
        self.active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::stage;

    fn arena() -> Match {
        let mut m = Match::new(crate::engine::jet::players(), crate::rng::Rng::new(1));
        stage::setup(&mut m, 0);
        m
    }

    #[test]
    fn le_vol_a_plat_rebondit_puis_sort_par_le_but() {
        let mut m = arena();
        let f = &mut m.flying[0];
        f.active = true;
        f.state = 1;
        f.x = m.center_x;
        f.y = m.court_top + 2.0;
        f.vx = 9.0;
        f.vy = -3.0;
        physics(&mut m, 0);
        assert_eq!(
            (m.flying[0].y, m.flying[0].vy, m.bump_top),
            (m.court_top + 1.0, 3.0, 10)
        );
        assert_eq!(m.disc_trail[TRAIL_SHIFTED].x, m.center_x + 9.0);
        while m.flying[0].active {
            physics(&mut m, 0);
        }
        assert_eq!((m.flying[0].state, m.flying[0].y), (0, -1000.0));
    }

    #[test]
    fn le_repos_puis_la_disparition() {
        let mut m = arena();
        m.flying[1].active = true;
        m.flying[1].state = 0x16;
        for _ in 0..0x23 {
            timers(&mut m, 1);
        }
        assert_eq!(m.flying[1].state, 0x17);
        for _ in 0..0x3c {
            timers(&mut m, 1);
        }
        assert!(!m.flying[1].active);
    }
}
