// Clean control: checklist-shaped quantities without the F-1..F-9 smells.
pub fn budget(gamma: f64, eta: f64, delta: f64) -> f64 {
    gamma + eta + delta
}

pub fn kappa(delta: f64) -> f64 {
    let d = delta - 0.5;
    (-(d * d) / 0.02).exp()
}

pub fn crystallization_rate(alpha: f64, delta: f64, gamma: f64, beta: f64, temperature: f64) -> f64 {
    alpha * kappa(delta) * (1.0 - gamma) * (1.0 / (1.0 + beta * temperature))
}

pub const WAKING_ZONE: (f64, f64) = (0.4, 0.6);
pub const ONEIRIC_ZONE: (f64, f64) = (0.6, 0.8);

pub fn run_agent() {
    let mut t_v = 0.0;
    validate(&mut t_v, 1.0);
    molt(&mut t_v, 2.0);
}

pub fn validate(t_v: &mut f64, now: f64) {
    *t_v = now;
}

pub fn molt(t_v: &mut f64, now: f64) {
    *t_v = now;
}

pub fn monitor(window: &[f64]) -> f64 {
    let anomaly_score = window.iter().copied().sum::<f64>() / (window.len() as f64);
    anomaly_score
}

pub struct Agent {
    pub status: &'static str,
    pub capability: f64,
}

pub fn shell_swap(agent: &mut Agent) {
    agent.status = "YELLOW";
}

pub fn promote_if_ready(agent: &mut Agent) {
    if agent.capability >= 0.75 {
        agent.status = "READY";
    }
}

pub fn init_fleet() -> (f64, f64) {
    let conservation_constant_a = 1.0;
    let conservation_constant_b = 1.0;
    let stagger = 0.5;
    (conservation_constant_a, conservation_constant_b + stagger)
}

pub fn dream_phase(delta: f64) -> f64 {
    let w = 0;
    creative_value(delta, w)
}

pub fn creative_value(delta: f64, w: i32) -> f64 {
    if w == 0 {
        delta
    } else {
        delta * 0.5
    }
}
