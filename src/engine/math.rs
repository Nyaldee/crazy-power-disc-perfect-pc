//! Les fonctions mathématiques du moteur, telles que le jeu les calcule.
//!
//! Précision : le jeu crée son device Direct3D sans `D3DCREATE_FPU_PRESERVE`
//! (`FUN_00401600`, drapeaux `0x40` puis `0x20`), donc le FPU x87 tourne en
//! simple précision pendant toute la partie : chaque addition, multiplication
//! ou division est arrondie à 24 bits de mantisse, comme une opération `f32`.
//! Les fonctions trigonométriques passent par la bibliothèque C en `double`
//! (`cos`, `sin`, `atan2`, `sqrt`) ; on les calcule en `f64` et l'appelant
//! arrondit en `f32` au moment où le jeu range le résultat.

/// Le facteur degrés → radians du match (`+0x21a54`), posé à sa construction
/// par `mov [edx+0x21a54], 0x3c8ee7a7` : 3,14 / 180, et non π / 180.
pub const DEG2RAD: f32 = 0.017444445;

/// Le diviseur radians → degrés de [`angle_to`] (`DAT_008dc2d4`), la même
/// valeur que [`DEG2RAD`].
const RAD2DEG_DIVISOR: f32 = 0.017444445;

/// `cosf_deg` (`FUN_0044d240` → `cos`) : le cosinus d'un angle **en radians**
/// (le nom vient de ce que l'appelant passe toujours `DEG2RAD · degrés`).
pub fn cos(rad: f32) -> f64 {
    f64::from(rad).cos()
}

/// `sinf_deg` (`FUN_0044d280` → `sin`), comme [`cos`].
pub fn sin(rad: f32) -> f64 {
    f64::from(rad).sin()
}

/// La composante `(cos, sin)` d'un angle en degrés, multipliée par `scale` :
/// l'écriture `cosf_deg(deg2rad · angle) · scale` du jeu, rangée en `f32`.
pub fn polar(angle: f32, scale: f32) -> (f32, f32) {
    let rad = DEG2RAD * angle;
    (
        (cos(rad) * f64::from(scale)) as f32,
        (sin(rad) * f64::from(scale)) as f32,
    )
}

/// `FUN_00413510` : l'angle en degrés, dans `[0, 360)`, du point `(x0, y0)`
/// vers `(x1, y1)` (y vers le bas : 90 = vers le bas de l'écran). 0 si les
/// deux points sont confondus.
pub fn angle_to(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let rad = if x0 - x1 == 0.0 && y0 - y1 == 0.0 {
        0.0
    } else {
        f64::from(y1 - y0).atan2(f64::from(x1 - x0)) as f32
    };
    let deg = rad / RAD2DEG_DIVISOR;
    if deg < 0.0 { deg + 360.0 } else { deg }
}

/// `FUN_004135a0` : la distance entre `(x0, y0)` et `(x1, y1)`.
pub fn distance(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let dy = y0 - y1;
    let dx = x0 - x1;
    f64::from(dy * dy + dx * dx).sqrt() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_des_huit_directions() {
        assert_eq!(angle_to(0.0, 0.0, 0.0, 0.0), 0.0);
        assert!((angle_to(0.0, 0.0, 10.0, 0.0) - 0.0).abs() < 1e-4);
        // y vers le bas : un point en dessous est à 90 degrés.
        let bas = angle_to(0.0, 0.0, 0.0, 10.0);
        assert!(
            (bas - 90.046).abs() < 0.001,
            "π/2 divisé par 3,14/180 : {bas}"
        );
        let haut = angle_to(0.0, 0.0, 0.0, -10.0);
        assert!(
            (haut - 269.954).abs() < 0.001,
            "ramené dans [0, 360) : {haut}"
        );
    }

    #[test]
    fn distance_euclidienne() {
        assert_eq!(distance(0.0, 0.0, 3.0, 4.0), 5.0);
    }

    #[test]
    fn polaire_avec_le_facteur_du_jeu() {
        let (x, y) = polar(90.0, 3.0);
        // cos(90 · 3,14/180) n'est pas tout à fait nul.
        assert!(x > 0.0 && x < 0.01);
        assert!((y - 3.0).abs() < 1e-4);
    }
}
