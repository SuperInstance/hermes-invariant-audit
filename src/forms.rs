//! Closed forms named by the P56-60 verification checklist.
//!
//! f64 metric scaffolding. Constants match the checklist text.

use crate::{CONS_EPS, KAPPA_DENOM, TOL};

/// Creative-zone kernel κ(Δ) = exp(−(Δ−0.5)² / 0.02).
pub fn kappa(delta: f64) -> f64 {
    kappa_with_denom(delta, KAPPA_DENOM)
}

/// Same kernel with a caller-supplied denominator. Used by the mutation kill.
pub fn kappa_with_denom(delta: f64, denom: f64) -> f64 {
    let d = delta - 0.5;
    (-(d * d) / denom).exp()
}

/// Temperature modulation φ(T) = 1/(1+βT).
pub fn phi(temperature: f64, beta: f64) -> f64 {
    1.0 / (1.0 + beta * temperature)
}

/// Crystallization rate dγ/dt = α·κ(Δ)·(1−γ)·φ(T).
pub fn crystallization_rate(
    alpha: f64,
    delta: f64,
    gamma: f64,
    temperature: f64,
    beta: f64,
) -> f64 {
    alpha * kappa(delta) * (1.0 - gamma) * phi(temperature, beta)
}

/// CONS-1: γ+η+δ = 1 within ε = 1e-4, and no term negative.
pub fn conservation_holds(gamma: f64, eta: f64, delta: f64) -> bool {
    if gamma < 0.0 || eta < 0.0 || delta < 0.0 {
        return false;
    }
    (gamma + eta + delta - 1.0).abs() <= CONS_EPS
}

/// CONS-2 bounds.
pub fn conservation_bounds(gamma: f64, eta: f64, delta: f64) -> bool {
    (0.0..=1.0).contains(&gamma) && (0.0..=1.0).contains(&eta) && (0.0..=0.25).contains(&delta)
}

/// Quadratic-removal mode: η = (1−γ)².
pub fn eta_quadratic(gamma: f64) -> f64 {
    let x = 1.0 - gamma;
    x * x
}

/// Linear mode: η = C − γ.
pub fn eta_linear(c: f64, gamma: f64) -> f64 {
    c - gamma
}

/// δ = 1 − (γ+η).
pub fn delta_from_gamma_eta(gamma: f64, eta: f64) -> f64 {
    1.0 - (gamma + eta)
}

/// Staleness s(γ,t) = (t − t_v)·γ.
pub fn staleness(t: f64, t_v: f64, gamma: f64) -> f64 {
    (t - t_v) * gamma
}

/// Melt rate magnitude μ·σ·(t−t_v)·γ. The signed melt term is the negation.
pub fn melt_pressure(mu: f64, sigma: f64, t: f64, t_v: f64, gamma: f64) -> f64 {
    mu * sigma * (t - t_v) * gamma
}

/// Signed melt contribution −μ·σ·(t−t_v)·γ.
pub fn melt_rate(mu: f64, sigma: f64, t: f64, t_v: f64, gamma: f64) -> f64 {
    -melt_pressure(mu, sigma, t, t_v, gamma)
}

/// E-4 / EQ-20 molt capability.
pub fn molt_m(t: f64, tau_molt: f64) -> f64 {
    molt_m_with_dip(t, tau_molt, 0.2)
}

/// E-4 with a caller-supplied dip amplitude. Amplitude 0 recovers 1−0.8·exp(−t/τ).
pub fn molt_m_with_dip(t: f64, tau_molt: f64, dip_amp: f64) -> f64 {
    let recovery = 1.0 - 0.8 * (-t / tau_molt).exp();
    let center = 0.2 * tau_molt;
    let width = 0.05 * tau_molt;
    let gauss = (-((t - center) * (t - center)) / (2.0 * width * width)).exp();
    recovery - dip_amp * gauss
}

/// Idle temperature T_idle = T_task + ΔT_relax·(1−exp(−t/τ_T)).
pub fn t_idle(t_task: f64, delta_t_relax: f64, t: f64, tau_t: f64) -> f64 {
    t_task + delta_t_relax * (1.0 - (-t / tau_t).exp())
}

/// Deterministic part of dΔ/dt = −λ_Δ(Δ−0.5). Noise ξ(t) is not supplied.
pub fn delta_drift(lambda_delta: f64, delta: f64) -> f64 {
    -lambda_delta * (delta - 0.5)
}

/// Oneiric equilibrium Δ* = (α + β·Δ_buffer)/(α+β).
pub fn delta_eq(alpha: f64, beta: f64, delta_buffer: f64) -> f64 {
    (alpha + beta * delta_buffer) / (alpha + beta)
}

/// Dream creative fraction f* = δ/(δ+γ_stable).
pub fn f_star(delta: f64, gamma_stable: f64) -> f64 {
    let den = delta + gamma_stable;
    if den == 0.0 {
        0.0
    } else {
        delta / den
    }
}

/// Phase-noise variance σ²(τ) = −2·ln(τ) on (0,1]; +∞ at 0.
pub fn sigma2(tau: f64) -> f64 {
    if tau == 0.0 {
        f64::INFINITY
    } else {
        -2.0 * tau.ln()
    }
}

/// Inverse τ² = exp(−σ²).
pub fn tau2_from_sigma2(sigma2_tau: f64) -> f64 {
    (-sigma2_tau).exp()
}

/// Boxed combination E[|a|²] = p1 + p2 + 2·τ²·√(p1·p2)·cos(Δφ).
pub fn combine_expect(p1: f64, p2: f64, tau: f64, dphi: f64) -> f64 {
    p1 + p2 + 2.0 * tau * tau * (p1 * p2).sqrt() * dphi.cos()
}

/// Effective temperature T*(τ) = 1/(1+τ²·κ̄·cos̄).
pub fn t_star(tau: f64, kappa_bar: f64, cos_bar: f64) -> f64 {
    1.0 / (1.0 + tau * tau * kappa_bar * cos_bar)
}

/// OPT-1 δ*(λ) = (√(λK+ε²)−ε)/(1+√(λK+ε²)).
pub fn delta_star(lambda_env: f64, k: f64, eps: f64) -> f64 {
    let s = (lambda_env * k + eps * eps).sqrt();
    (s - eps) / (1.0 + s)
}

/// OPT-3 τ*(λ) = λ/(λ+λ0).
pub fn tau_star(lambda_env: f64, lambda0: f64) -> f64 {
    if lambda_env + lambda0 == 0.0 {
        0.0
    } else {
        lambda_env / (lambda_env + lambda0)
    }
}

/// OPT-4 coupling δ* = (1−τ*)·δ*_stoch + τ*·(1/4).
pub fn delta_star_coupled(tau_star_v: f64, delta_stoch: f64) -> f64 {
    (1.0 - tau_star_v) * delta_stoch + tau_star_v * 0.25
}

/// EQ-6 τ_molt ≈ 1/(μ σ0) · √(2 γ_max / (α κ(Δ*))).
pub fn tau_molt_eq6(mu: f64, sigma0: f64, gamma_max: f64, alpha: f64, kappa_star: f64) -> f64 {
    (1.0 / (mu * sigma0)) * (2.0 * gamma_max / (alpha * kappa_star)).sqrt()
}

/// EQ-10 recovery time.
pub fn t_recovery(alpha: f64, kappa_star: f64, delta0: f64, eps_sigma: f64) -> f64 {
    (1.0 / (alpha * kappa_star)) * (1.0 - delta0) / (delta0 + eps_sigma)
}

/// ADV-4 spike proxy |Δ−0.4|·|Δ−0.6|.
pub fn delta_spike_proxy(delta: f64) -> f64 {
    (delta - 0.4).abs() * (delta - 0.6).abs()
}

/// E-6 δ at molt: 1 − m·γ_pre − m²·η_pre.
pub fn delta_at_molt(m: f64, gamma_pre: f64, eta_pre: f64) -> f64 {
    1.0 - m * gamma_pre - m * m * eta_pre
}

/// E-5 α_molt.
pub fn alpha_molt(alpha: f64, m_fleet: f64, beta: f64) -> f64 {
    alpha * (1.0 - m_fleet) * (1.0 - beta * m_fleet) / (1.0 + beta * m_fleet)
}

/// CT-11 frequencies.
pub fn omega(period: f64) -> f64 {
    2.0 * std::f64::consts::PI / period
}

/// Waking zone closed interval [0.4, 0.6].
pub fn in_waking_zone(delta: f64) -> bool {
    (0.4..=0.6).contains(&delta)
}

/// Oneiric zone closed interval [0.6, 0.8].
pub fn in_oneiric_zone(delta: f64) -> bool {
    (0.6..=0.8).contains(&delta)
}

/// Open interiors are disjoint. The shared boundary is 0.6.
pub fn zone_interiors_disjoint() -> bool {
    let mut x = 0.0;
    while x <= 1.0 {
        let waking_interior = x > 0.4 && x < 0.6;
        let oneiric_interior = x > 0.6 && x < 0.8;
        if waking_interior && oneiric_interior {
            return false;
        }
        x += 0.001;
    }
    true
}

/// Union [0.4, 0.8] is not treated as one zone: a midpoint of each named zone
/// is classified separately, and 0.5 is not in the oneiric zone.
pub fn union_is_not_one_zone() -> bool {
    in_waking_zone(0.5) && !in_oneiric_zone(0.5) && in_oneiric_zone(0.7) && !in_waking_zone(0.7)
}

/// τ zone on the open intervals named by UA-10. Equality at 0.3 and 0.7 is unspecified.
pub fn tau_zone(tau: f64) -> Option<&'static str> {
    if tau < 0.3 {
        Some("RED")
    } else if tau > 0.3 && tau < 0.7 {
        Some("YELLOW")
    } else if tau > 0.7 {
        Some("GREEN")
    } else {
        None
    }
}

/// CT-4: CTF when capability is below θ_min and the report is not RED.
pub fn is_ctf(capability: f64, theta_min: f64, reported: &str) -> bool {
    capability < theta_min && reported != "RED"
}

/// CT-6 / PB-8 spacing.
pub fn stagger_ok(phases: &[f64], tau_molt: f64) -> bool {
    let min_gap = tau_molt / 2.0;
    for i in 0..phases.len() {
        for j in (i + 1)..phases.len() {
            if (phases[i] - phases[j]).abs() < min_gap {
                return false;
            }
        }
    }
    true
}

/// CT-7 predicate: at most one agent below θ=0.5.
pub fn vulnerable_count_ok(capabilities: &[f64]) -> bool {
    capabilities.iter().filter(|c| **c < 0.5).count() <= 1
}

/// Approximate equality helper.
pub fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOL
}

/// Shannon entropy of a discrete distribution, natural log.
pub fn entropy(ps: &[f64]) -> f64 {
    let mut h = 0.0;
    for p in ps {
        if *p > 0.0 {
            h -= p * p.ln();
        }
    }
    h
}

/// Normalize a slice in place into a new vector.
pub fn normalize(xs: &[f64]) -> Vec<f64> {
    let s: f64 = xs.iter().sum();
    if s == 0.0 {
        xs.to_vec()
    } else {
        xs.iter().map(|x| x / s).collect()
    }
}

/// Combine two equal-length evidence vectors with the boxed formula, then normalize.
pub fn combine_belief(p1: &[f64], phi1: &[f64], p2: &[f64], phi2: &[f64], tau: f64) -> Vec<f64> {
    let raw: Vec<f64> = p1
        .iter()
        .zip(p2.iter())
        .zip(phi1.iter().zip(phi2.iter()))
        .map(|((a, b), (pa, pb))| combine_expect(*a, *b, tau, *pa - *pb))
        .collect();
    normalize(&raw)
}

/// Discrete total-variation distance: (1/2) Σ |p_i − q_i|.
pub fn tv_distance(p: &[f64], q: &[f64]) -> f64 {
    let mut s = 0.0;
    for (a, b) in p.iter().zip(q.iter()) {
        s += (a - b).abs();
    }
    0.5 * s
}

/// Molt trigger: P_melt > crystallization capacity.
pub fn molt_triggered(p_melt: f64, capacity: f64) -> bool {
    p_melt > capacity
}

/// Composite dγ/dt = crystallization + melt_rate (melt_rate is negative).
pub fn composite_rate(cryst: f64, melt: f64) -> f64 {
    cryst + melt
}
