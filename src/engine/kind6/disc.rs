//! Les états du disque propres à la sorte 6, appelés par les transitions
//! (`FUN_0042b8c0`) et la physique (`FUN_0043ad80`) du disque
//! ([`crate::engine::disc_brain`]).
//!
//! Le tir au sol (`0x87`) tombe, puis repart en rasant (`0x9a`). Le foret
//! (`0x88`) avance de plus en plus vite en décrivant des cercles au-dessus
//! du sol.

use super::specials::{Fan, follow_disc, spray};
use crate::engine::Match;
use crate::engine::disc_brain::{fly, goal_line, keep_in_court, place_hitbox, skid};
use crate::engine::math::polar;

/// État `0x87`, le disque du tir au sol : ses traits pendant qu'il tombe, et
/// ses dérapages.
pub fn meteor_tick(m: &mut Match) {
    let (x, y) = (m.disc.x, m.disc.y);
    if m.disc.settle_timer < 0x11 {
        let speed = m.rand_mod(18) as f32 + 15.0;
        let angle = if m.disc.momentum[0] <= 0.0 { -15.0 } else { 195.0 };
        m.fx_emit_b(x, y, 0.0, [1.0, 0.4, 0.1], speed, angle);
    }
    if m.disc.settle_timer % 3 == 0 {
        skid(m, 0.0 <= m.disc.momentum[0]);
    }
    m.disc.settle_timer += 1;
}

/// État `0x88`, le foret : ses souffles, ses étincelles, et les lueurs qui
/// le suivent.
pub fn drill_tick(m: &mut Match) {
    m.disc.landing_marker = 0;
    let (x, y, z) = (m.disc.x, m.disc.y, m.disc.z);
    let leftward = m.disc.vx < 0.0;
    let (heading, sx) = if leftward {
        (180.0, x + z * 0.5)
    } else {
        (0.0, x - z * 0.5)
    };
    if m.disc.settle_timer % 4 == 0 {
        m.fx_spawn(0x2b, 0, heading, sx, y, z, 0.0, 1.0, 0.1, 0.1);
    }
    if m.disc.settle_timer % 3 == 0 {
        m.fx_spawn(0x2b, 0, heading - 360.0, sx, y, z, 0.0, 1.0, 0.1, 0.1);
        skid(m, !leftward);
    }
    for _ in 0..3 {
        let speed = m.rand_mod(30) as f32 + 2.0;
        m.fx_emit_b(x, y, z, [1.0, 0.1, 0.5], speed, 180.0 - heading);
    }
    follow_disc(m);
    m.disc.settle_timer += 1;
}

/// État `0x87`, la chute : hors d'atteinte ses vingt premières images, le
/// disque repart en rasant dès qu'il touche le sol, à l'opposé de son
/// lanceur.
pub fn meteor(m: &mut Match) {
    fly(m);
    if m.disc.settle_timer < 0x15 {
        m.disc.hitbox = [0; 4];
    } else {
        place_hitbox(m);
    }
    keep_in_court(m);
    if 0.0 <= m.disc.z {
        meteor_lands(m);
    }
    m.disc.vz -= m.disc.gravity;
}

fn meteor_lands(m: &mut Match) {
    let leftward = m.disc.momentum[0] <= 0.0;
    let d = &mut m.disc;
    d.landing_marker = 0;
    d.z = 0.0;
    d.state = 0x9a;
    (d.vx, d.vy, d.vz) = (if leftward { -10.0 } else { 10.0 }, 0.0, 0.0);
    let (x, y) = (d.x, d.y);
    let heading = if leftward { 180.0 } else { 0.0 };
    m.fx_spawn(0xf, 0, heading, x, y, 0.0, 0.0, 1.0, 0.8, 0.6);
    let angle = m.rand_mod(10) as f32 + if leftward { 17.0 } else { 10.0 } - 5.0;
    m.fx_spawn(0x13, 0, angle, x, y, 0.0, 0.0, 1.0, 0.0, 0.0);
    let (green, blue) = if leftward { (0.6, 0.2) } else { (0.8, 0.1) };
    m.fx_spawn(0x2a, 0, heading, x, y, 0.0, 0.0, 1.0, green, blue);
    let fan = Fan {
        count: 200,
        angle: if leftward { (10, -30.0) } else { (30, 170.0) },
        lift: (5, 2.0),
        sinks: false,
        speed: 40,
    };
    spray(m, [x, y, 0.0], [1.0, 0.6, 0.0], fan);
}

/// État `0x88`, le foret : la rotation donne sa vitesse en y et en hauteur ;
/// il accélère de 4 % par image. Les murs l'arrêtent sans le renvoyer.
pub fn drill(m: &mut Match) {
    m.disc.landing_marker = 1;
    let d = &mut m.disc;
    (d.vz, d.vy) = polar(d.spin_angle, d.spin_speed);
    d.vx *= 1.04;
    fly(m);
    place_hitbox(m);
    let d = &mut m.disc;
    d.z = d.z.min(-10.0);
    if 360.0 - d.spin_rate <= d.spin_angle {
        d.spin_angle = d.spin_rate - (360.0 - d.spin_angle);
    } else {
        d.spin_angle += d.spin_rate;
    }
    if goal_line(m).is_none() {
        return;
    }
    let d = &mut m.disc;
    if d.y - 10.0 <= m.court_top {
        d.y = m.court_top + 10.0 + 1.0;
    } else if m.court_bottom <= d.y + 16.0 {
        d.y = (m.court_bottom - 16.0) - 1.0;
    }
}
