// Seeded F-4: t_v is initialized once and never reset on molt.
pub fn run_agent() {
    let t_v = 0.0;
    let _ = t_v;
    molt();
}

pub fn molt() {}
