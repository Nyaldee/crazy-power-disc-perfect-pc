//! Le banc de particules du combat (étincelles, éclats d'impact), 500 places
//! à `+0x15f9c` : `fx_emit_a` (`FUN_00413360`) en prend la première libre,
//! `FUN_0045f0e0` les fait avancer. Une particule part dans une direction
//! (angle, en degrés) à une vitesse au sol, et à une hauteur `z` qui monte
//! puis retombe (gravité 0,5) ; elle disparaît en touchant le sol (`z >= 0`).
//! Le second banc ([DriftBank]) tient des particules qui filent au sol.
//! L'angle passe en radians par le facteur du match, 3,14 / 180
//! ([`crate::engine::math::DEG2RAD`]).

use crate::engine::math;

/// Gravité appliquée à la vitesse verticale chaque image (`DAT_008dc284`).
const GRAVITY: f32 = 0.5;
/// Les places du banc.
const MAX: usize = 500;

/// Une particule : position au sol `(x, y)` + hauteur `z` (< 0 = en l'air),
/// direction (`angle`, degrés) et vitesse au sol, vitesse verticale, teinte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub angle: f32,
    pub speed: f32,
    pub vz: f32,
    pub color: [f32; 3],
}

/// Le banc de particules (`+0x15f9c`, 500 places) : `fx_emit_a`
/// (`FUN_00413360`) prend la première place libre.
#[derive(Clone, Debug, PartialEq)]
pub struct Particles {
    slots: Vec<Option<Particle>>,
}

impl Default for Particles {
    fn default() -> Particles {
        Particles::new()
    }
}

impl Particles {
    pub fn new() -> Particles {
        Particles { slots: vec![None; MAX] }
    }

    /// Ajoute une particule, ignorée si le banc est plein.
    pub fn spawn(&mut self, p: Particle) {
        if let Some(slot) = self.slots.iter_mut().find(|s| s.is_none()) {
            *slot = Some(p);
        }
    }

    /// Les particules vivantes, dans l'ordre des places.
    pub fn iter(&self) -> impl Iterator<Item = &Particle> {
        self.slots.iter().flatten()
    }

    /// Toutes les places.
    pub fn slots(&self) -> &[Option<Particle>] {
        &self.slots
    }

    /// `FUN_0045f0e0` sur chaque particule : elle avance dans sa direction,
    /// subit la gravité, et disparaît en touchant le sol.
    pub fn update(&mut self) {
        for slot in &mut self.slots {
            let Some(p) = slot else { continue };
            let rad = math::DEG2RAD * p.angle;
            p.x += (math::cos(rad) * f64::from(p.speed)) as f32;
            p.y += (math::sin(rad) * f64::from(p.speed)) as f32;
            p.z += p.vz;
            p.vz += GRAVITY;
            if 0.0 <= p.z {
                *slot = None;
            }
        }
    }
}

/// Une particule du second banc : position, teinte, vitesse au sol,
/// direction (degrés) et âge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drift {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: [f32; 3],
    pub speed: f32,
    pub angle: f32,
    pub timer: i32,
}

/// La durée d'une particule du second banc.
const DRIFT_LIFE: i32 = 0x14;

/// Le second banc (`+0x1adbc`, 500 places) : `fx_emit_b` (`FUN_00413250`)
/// prend la première place libre. Chaque image (`FUN_0045f240`,
/// `FUN_0045f2a0`), une particule vieillit, s'efface passé 20 images, et
/// avance le long de son angle de `speed − z·0,05`.
#[derive(Clone, Debug, PartialEq)]
pub struct DriftBank {
    slots: Vec<Option<Drift>>,
}

impl Default for DriftBank {
    fn default() -> DriftBank {
        DriftBank::new()
    }
}

impl DriftBank {
    pub fn new() -> DriftBank {
        DriftBank {
            slots: vec![None; MAX],
        }
    }

    /// Une particule, rien si le banc est plein.
    pub fn spawn(&mut self, x: f32, y: f32, z: f32, color: [f32; 3], speed: f32, angle: f32) {
        if let Some(slot) = self.slots.iter_mut().find(|s| s.is_none()) {
            *slot = Some(Drift {
                x,
                y,
                z,
                color,
                speed,
                angle,
                timer: 0,
            });
        }
    }

    /// Les particules vivantes, dans l'ordre des places.
    pub fn iter(&self) -> impl Iterator<Item = &Drift> {
        self.slots.iter().flatten()
    }

    /// Toutes les places.
    pub fn slots(&self) -> &[Option<Drift>] {
        &self.slots
    }

    /// Une image : chaque particule vieillit, puis avance.
    pub fn update(&mut self) {
        for slot in &mut self.slots {
            let Some(p) = slot else { continue };
            p.timer += 1;
            let alive = p.timer <= DRIFT_LIFE;
            let rad = math::DEG2RAD * p.angle;
            let pace = f64::from(p.speed) - f64::from(p.z) * f64::from(0.05_f32);
            p.x = (pace * math::cos(rad) + f64::from(p.x)) as f32;
            p.y = (pace * math::sin(rad) + f64::from(p.y)) as f32;
            if !alive {
                *slot = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(angle: f32, speed: f32, vz: f32) -> Particle {
        Particle {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            angle,
            speed,
            vz,
            color: [1.0; 3],
        }
    }

    #[test]
    fn arque_puis_disparait_au_sol() {
        let mut fx = Particles::new();
        fx.spawn(part(0.0, 2.0, -3.0));
        let mut frames = 0;
        let mut rose = false;
        while fx.iter().count() > 0 {
            if fx.iter().next().unwrap().z < -1.0 {
                rose = true;
            }
            fx.update();
            frames += 1;
            assert!(frames < 1000, "elle doit retomber");
        }
        assert!(rose, "elle est bien montée en l'air");
    }

    #[test]
    fn part_dans_la_bonne_direction() {
        let mut fx = Particles::new();
        fx.spawn(part(90.0, 5.0, -1.0));
        fx.update();
        let p = *fx.iter().next().unwrap();
        assert!(p.y > 4.0, "à 90° elle part en y");
        assert!(p.x.abs() < 0.01, "et presque pas en x : {}", p.x);
    }

    #[test]
    fn le_second_banc_vit_vingt_images() {
        let mut bank = DriftBank::new();
        bank.spawn(0.0, 0.0, 0.0, [1.0; 3], 2.0, 0.0);
        for _ in 0..20 {
            bank.update();
        }
        assert_eq!(bank.iter().next().map(|p| (p.timer, p.x)), Some((20, 40.0)));
        bank.update();
        assert_eq!(bank.iter().count(), 0);
    }

    #[test]
    fn le_banc_plafonne_a_500() {
        let mut fx = Particles::new();
        for _ in 0..600 {
            fx.spawn(part(0.0, 0.0, -1.0));
        }
        assert_eq!(fx.iter().count(), MAX);
    }
}
