// Seeded F-9: dream phase uses w=1 creative value.
pub fn dream_phase(delta: f64) -> f64 {
    let w = 1;
    creative_value(delta, w)
}

pub fn creative_value(delta: f64, w: i32) -> f64 {
    delta * (w as f64)
}
