// Seeded F-8: identical fleet conservation constants.
pub fn init_fleet() -> (f64, f64) {
    let conservation_constant = 1.0;
    let agent_a = conservation_constant;
    let agent_b = conservation_constant;
    (agent_a, agent_b)
}
