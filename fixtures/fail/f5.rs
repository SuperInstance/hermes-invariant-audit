// Seeded F-5: kappa uses the unsquared width.
pub fn kappa(delta: f64) -> f64 {
    let d = delta - 0.5;
    (-(d * d) / 0.1).exp()
}
