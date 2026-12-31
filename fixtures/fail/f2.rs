// Seeded F-2: crystallization multiplies by the uninverted temperature term.
pub fn crystallization_rate(alpha: f64, gamma: f64, beta: f64, temperature: f64) -> f64 {
    alpha * (1.0 - gamma) * (1.0 + beta * temperature)
}
