# SuperInstance Code Audit: Verification Checklist
## Papers 56–60 · Mature Theoretical Framework
### For Auditing New Commits to claw, autoclaw, spreadsheet-moment, and related repos

---

## How to Use This Checklist

For each code commit, auditor must verify that **all applicable invariants hold**.
Each item includes: paper source, equation/theorem reference, what to look for in code, and a pass/fail test.

Legend: `C-` = Paper 56 Crystallization, `M-` = Paper 56 Molt Cycle, `D-` = Paper 56 Dreaming, `F-` = Paper 56 Fleet,
         `A-` = Paper 57 Anomalous Conservation, `UA-` = Paper 58 Uncertainty Algebra,
         `CT-` = Paper 59 Coordination / Capability Transition, `OZ-` = Paper 60 Oneiric Zone

---

## SECTION 1: INVARIANTS THAT MUST HOLD AT ALL TIMES

---

### I-1: Conservation Law (P01, P56 §7, P57 §2.1)
**References:** P01 γ+η = 1−c̄(1−c̄); P56 full-dynamics equation; P57 Definition 1

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| CONS-1 | γ + η + δ = 1 (budget decomposition identity) | Audit sum of three state variables; must equal 1.0 within float tolerance (ε = 1e-4). No term may be negative. |
| CONS-2 | γ ∈ [0, 1], η ∈ [0, 1], δ ∈ [0, 0.25] | Clamp or assertion on all three bounds. δ > 0.25 = frozen failure. |
| CONS-3 | η = (1−γ)² in quadratic-removal mode OR η = C − γ in linear mode | Verify the correct formula is used in whichever mode the implementation targets. Mixing modes breaks all downstream theorems. |
| CONS-4 | d/dt Σ(γᵢ + ηᵢ) = Φ_net(t) during learning (P56 Th5 eq a) | Fleet-level code must expose Φ_net. Sum across agents; verify divergence from 0 during learning is intentional. |
| CONS-5 | During learning the fleet sum may temporarily exceed ΣCᵢ, but must exponentially decay back afterward (P56 Cor 5.2) | No hard scalar cap to Σ(γᵢ+ηᵢ) is acceptable, but absence of decay logic is a violation. |

**Critical code surfaces to inspect:** `gamma`, `eta`, `delta` state updates in `claw/`, agent state struct in `autoclaw/`.

---

### I-2: Creative Zone Kernel Shape (P56 §3.2, P02)
**References:** P56 Definition 1; P02 Theorem 9.1; P56 Eq. κ(Δ)

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| CK-1 | κ(Δ) = exp(−(Δ−0.5)² / 0.02), σ_c = 0.1, FWHM = 0.2 | Locate the kernel function. The denominator must be exactly 0.02 (i.e., 2·σ_c² with σ_c=0.1 or 2·0.085²≈0.0145 rounded). The paper uses 0.02 as stated in Theorem 1. |
| CK-2 | κ(Δ) peaks at Δ = 0.5 with κ(0.5) = 1.0 | Test: κ(0.5) must return 1.0 (exp(0)=1). |
| CK-3 | κ(0.4) = κ(0.6) = exp(−0.01/0.02) = e^(−0.5) ≈ 0.6065 | Zone boundary check: kernel value at each boundary must equal this value (modulo float error). |
| CK-4 | Crystallization rate inside creative zone (Δ ∈ [0.4, 0.6]) ≥ e^(−1/8) × rate outside zone (P56 Th1 inequality a, ratio ≥ 1.13) | For any pair (Δ_in, Δ_out) with Δ_out approaching a zone boundary: ratio ≥ 1.13. |
| CK-5 | Creative zone [0.4, 0.6] must NOT overlap with oneiric zone [0.6, 0.8] (P60 §4.3 Remark 1) | If code merges these zones or uses a union interval like [0.4, 0.8] as the sole zone, flag as violation. The boundary Δ=0.6 is the transition point. |

**Critical code surfaces:** Any `kappa`, `creative_zone_kernel`, or `crystallization_rate` function. Semantic-distance computation `Δ(t)`.

---

### I-3: Temperature Modulation (P56 §3.3, P21, P57 §6)
**References:** P56 φ(T) = 1/(1+βT); P21; P56 Th1; P57 Th4

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| TM-1 | φ(T) = 1/(1 + β·T) with β > 0; monotonically decreasing in T | φ must decrease as T increases. φ(0) must equal 1.0 within ε. |
| TM-2 | As T → ∞, φ(T) → 0 (pure exploration, zero crystallization) | For T ≥ 100 (or project's ∞ proxy), φ must be ≤ ε. |
| TM-3 | Higher T must slow crystallization (P56 Principle 3, P21) | Verify dγ/dt decreases monotonically with T at fixed (γ, Δ). |
| TM-4 | Adaptive temperature annealing satisfies dT/dt ∝ −(δ_T − δ*) (P57 Th4b) | If an annealing scheduler exists, its update rule must be a gradient descent on δ, not arbitrary cooling/heating. |
| TM-5 | Dreaming temperature T_idle = T_task + ΔT_relax·(1−exp(−t/τ_T)), rising toward equilibrium | Idle-mode code must set T > task-mode T. If T_idle ≤ T_task during dreaming, Theorem 4 (P56) is void. |

**Critical code surfaces:** Temperature scheduler, Gumbel-Softmax sampler, any `T` parameter. Compare autoclaw `temperature` setting to `claw` inference path.

---

### I-4: Melt Equation and Staleness Function (P56 §4)
**References:** P56 Definition 2, Definition 3, Theorem 2

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| MLT-1 | σ(t) = ‖D_t − D_{t_v}‖_TV ∈ [0, 1] (total variation distance) | Implementation using KL, JS, or other divergence must convert to TV bounds [0,1]. |
| MLT-2 | Staleness s(γ, t) = (t − t_v) · γ; grows linearly, weighted by γ | Agent with γ = 0 has zero staleness regardless of elapsed time. Agent with γ = 1 has maximum staleness growth rate. |
| MLT-3 | Melting accelerates over time: \|dγ/dt\_melt\| grows linearly with (t − t_v) for constant σ (P56 Corollary 2.1) | Simulate or trace: melt rate at t+Δt must be strictly > melt rate at t, all other parameters constant. |
| MLT-4 | Over-crystallized agents (γ ≈ 1) melt at the fastest rate | Verify ∂/∂γ of melt rate is positive: higher γ = faster melt. |
| MLT-5 | dγ/dt = crystallization − melting; composite rate must cross zero at the molt trigger (P56 §5.2) | The sign of dγ/dt flips from positive to negative as staleness grows past the molt threshold. |

**Critical code surfaces:** Distribution-shift detector, validation timestamp tracking (`t_v`), staleness accumulator.

---

### I-5: Conservation Deviation δ as Adaptive Headroom (P57 §2, §3, §5)
**References:** P57 Definition 1; Theorem 1; Theorem 2; Theorem 5

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| ADV-1 | δ = 1 − (γ + η) ∈ [0, 0.25]; δ = 0 is the "frozen" failure regime (P57 §2.1) | Any code that clamps δ to 0 or expunges it entirely disables all anomaly detection and dream allocation. |
| ADV-2 | δ = 0 ⟹ T_recovery = ∞ (frozen systems cannot adapt — P57 Th1a) | If a recovery-time estimator exists, it must diverge (or return a sentinel) when δ = 0. |
| ADV-3 | T_recovery ∝ 1/δ (P57 Th1) | Recovery-time metric must be inversely proportional to δ across all observed values. |
| ADV-4 | δ spike at creative boundary: Δδ ∝ \|Δ−0.4\|·\|Δ−0.6\| for Δ outside zone (P57 Th5c) | For agents entering the creative zone from distance d: spike magnitude must be proportional to the product of distances to both zone boundaries. |
| ADV-5 | δ(t) leads σ(t) (cross-correlation of δ and σ peaks at negative lag τ* < 0) — δ is an early warning system (P57 Th2c) | Anomaly monitoring code must compute cross-correlation over a time window, not just report the present-time δ value. The peak of R_δ,σ(τ) must be at τ* < 0. |

**Critical code surfaces:** Any `delta`, `adaptive_headroom`, `anomaly_score` computation. FFT or spectral monitoring code for A(ω).

---

### I-6: Molt Cycle Invariants (P56 §5, P03, P59)
**References:** P56 Definition 4, Definition 5, Theorem 3; P59 Definition 1; P03 Theorems 3.1, 6.2

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| MOLT-1 | Molt trigger: P_melt(t*) > α·κ(Δ)·(1−γ)·1/(1+βT) (P56 Def 5) | If a molt-trigger function exists, both sides of this inequality must be computed and compared. |
| MOLT-2 | Molt period τ_molt ∝ 1/√λ where λ = 1/τ_e is environmental change rate (P56 Th3, eq for rapid env) | Any scheduler with environmental frequency input must use √λ scaling for τ_molt, not linear or constant. |
| MOLT-3 | Molt function m(t): m(0) ≈ 0.3, m(t_dip) ≈ 0.2 at t_dip ≈ 0.2·τ_molt, lim t→∞ m(t)=1.0 (P59 Def 1, M1–M4) | Verify initial degradation depth, dip depth, dip timing, and asymptotic recovery. |
| MOLT-4 | m(t) is strictly increasing for t > t_dip (post-dip monotonicity, P59 M4) | After the dip, capability must not decrease again before reaching 1.0. |
| MOLT-5 | Molt preserves agent identity (Kan extension HC = Lan_J(F), P03 Th3.1) | New shell must carry forward all identity-relevant state. Any reset that clears persistent identity state = violation. Use identity hash or equivalent to verify before/after molt. |
| MOLT-6 | Sequential molt chain bound: ≈5 molts before confidence drops below YELLOW (θ = 0.75) (P03 Th9.2, P59 §2.1) | Track molt count per agent; flag when sequential cascade degrades below threshold and no identity reset has occurred. |

**Critical code surfaces:** Molt trigger logic, shell transition protocol, capability recovery function. Check `autoclaw/` shell-transition code and any `molt` package.

---

### I-7: Dreaming and Idle-Cycle Invariants (P56 §6, P60 §3–7, P32)
**References:** P56 Theorem 4, Lemma 6.1; P60 Theorem 1, Theorem 2, Algorithm 1

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| DRM-1 | Idle temperature T_idle rises: T_idle = T_task + ΔT_relax·(1−exp(−t/τ_T)) (P56 §6.1 Eq) | T must increase monotonically during idle, bounded above. |
| DRM-2 | Under idle temperature, Δ drifts toward 0.5: dΔ/dt = −λ_Δ(Δ−0.5) + ξ(t) (P56 Lemma 6.1) | Dream/rollout code must show Δ near 0.5 in expectation, not fixed at a task-specific waking value. |
| DRM-3 | Dreaming crystallization efficiency ε_dream ≥ ε_task; target ≥ 1.15·ε_task (P56 Th4) | Compare crystallization rate during dreaming vs. task-constrained mode. |
| DRM-4 | Dream creative value uses w=0: V(Δ, w=0) = H(Y\|X), strictly increasing in Δ, NO I(X;Y) constraint (P60 Th1, Corollary 1) | No inverted-U constraint during dreaming; the comprehensibility factor is set to 1. |
| DRM-5 | Oneiric zone equilibrium Δ* = (α + β·Δ_buffer)/(α + β); canonical params (α=1,β=2,Δ_buffer=0.5): Δ* ≈ 0.667 (P60 Th2) | Computed equilibrium must fall in [0.6, 0.8]. If Δ* < 0.6, the buffer anchor is too weak or exploration drive α is too low relative to β. |
| DRM-6 | Oneiric zone [0.6, 0.8] is strictly above waking zone [0.4, 0.6]; zones share boundary at Δ=0.6, are non-overlapping (P60 §4.3, Remark 1) | Zone upper boundary is the other's lower boundary. No overlapping logic. |
| DRM-7 | Optimal dream-time creative fraction f* = δ / (δ + γ_stable) (P60 Th4) | Any dream-time partitioning must compute f* from these two quantities: δ and γ_stable. |
| DRM-8 | δ = 0 ⟹ f* = 0 (frozen: all dream time → consolidation, zero creative exploration) (P60 Th4 edge case) | When δ=0, the creative phase of Algorithm 1 must receive zero budget. |
| DRM-9 | Algorithm 1 Step 1: replay buffer split into R_stable (p > θ_high) and R_frontier (p < θ_low, surprise > θ_s) | Verify both thresholds θ_high and θ_low are configurable and distinct. Do not merge into a single buffer for both phases. |
| DRM-10 | Dream-wake asymmetry: oneiric novelty ≈ 1.8× waking, usability ≈ 0.6×, crystallization gain ≈ 2.3× (P60 Th3) | If these metrics are measured, they must be tracked separately per zone (waking vs. oneiric). |

**Critical code surfaces:** Dream rollout scheduler, idle-detection logic, replay buffer partition, T_idle assignment. The `spreadsheet-moment` repo likely contains the dream scheduler.

---

### I-8: Uncertainty Algebra (P58 §3–7)
**References:** P58 Definition 1; Theorem 0; Theorem 1; Theorem 2

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| UA-1 | Evidence addition ⊕ is a commutative monoid: closed, associative, commutative, identity = zero vector (P58 Th0) | Four properties must be unit-tested. Additive identity test: B ⊕_τ 0 = B. |
| UA-2 | Phase noise variance: σ²(τ) = −2·ln(τ) for τ ∈ (0,1]; σ²(0) = +∞ (P58 §3.1) | At τ = 0, σ² must NOT be computed as −2·ln(0) (= NaN). Must be handled as +∞ (conditional or large-number proxy). |
| UA-3 | Combination formula all 8 terms: E[|a_i|²] = pᵢ⁽¹⁾ + pᵢ⁽²⁾ + 2·τ²·√(pᵢ⁽¹⁾·pᵢ⁽²⁾)·cos(Δφᵢ) (P58 §3.3 boxed) | Specifically: τ² factor in cross-term (NOT τ, NOT τ⁴). Cos factor from phase difference. |
| UA-4 | τ = 0: interference vanishes → E[|a_i|²] = pᵢ⁽¹⁾ + pᵢ⁽²⁾ (stochastic softmax limit, P58 Prop 1) | Boundary test at τ=0: result depends only on magnitudes, no phase dependence. |
| UA-5 | τ = 1: full interference E[|a_i|²] = pᵢ⁽¹⁾ + pᵢ⁽²⁾ + 2√(pᵢ⁽¹⁾pᵢ⁽²⁾)cos(Δφᵢ) (P58 Prop 1) | At τ=1, cross-term coefficient must be exactly 2·√(p₁·p₂) (τ²=1, NOT τ-scaled). |
| UA-6 | Continuity: p^(τ) varies continuously with τ in total variation distance (P58 Th1) | No probability mass jumps at any τ. Linear interpolation tests at grid points 0.0, 0.1, ..., 1.0. |
| UA-7 | τ = 1/2: diversity AND evidence amplification simultaneously (P58 Th1a, Th1b) | At τ=1/2: effective entropy H > H(τ=1) AND max_i p^(1/2) > max_i p^(0) for constructive-interference configurations. |
| UA-8 | Effective temperature: T*(τ) = 1/(1 + τ²·κ̄·cos̄); at τ=0: T*=1, D_KL=0 (P58 Th2, Cor 1) | At τ=0, GS equivalent must match τ=0 distribution exactly (KL = 0 within numerical tolerance). |
| UA-9 | σ²(τ) = −2·ln(τ) → inverse: τ² = exp(−σ²(τ)), NOT exp(−σ²(τ)/2) | The paper's formula with factor-of-2 in σ² definition gives τ²=exp(−σ²), not exp(−σ²/2). Implementation must use this exact inverse. |
| UA-10 | Confidence zone mapping: GREEN τ > 0.7, YELLOW 0.3 < τ < 0.7, RED τ < 0.3 (P58 §7.2, Exp 4) | If τ is used as a confidence proxy, zone thresholds must be at 0.3 and 0.7. The ⟂c values 0.75 and 0.90 are confidence (γ-space) thresholds, NOT τ-space thresholds. |

**Critical code surfaces:** Any belief-combination function, phase-augmented state representation, coherence parameter τ. Check `claw/` perception layer or `autoclaw/` orchestration.

---

### I-9: Optimal δ* (P57 Th3), τ* (P58 Th3), and Their Coupling (P58 §6.3)
**References:** P57 Theorem 3; P58 Theorem 3; P58 §6.3 interaction formula

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| OPT-1 | δ*(λ_env) = (√(λ_env·K + ε²) − ε) / (1 + √(λ_env·K + ε²)) (P57 Th3) | Optimal deviation scheduler must implement this closed form with correct square root of sum (not linear). |
| OPT-2 | δ*(0) = 0; lim_{λ→∞} δ* → 1/4 (P57 Th3 boundary conditions a, b) | Edge case tests: static environment → δ=0; chaotic environment → δ ≤ 0.25. |
| OPT-3 | τ*(λ_env) = λ_env / (λ_env + λ₀) (P58 Th3) | τ* ∈ [0,1]. At λ_env=0: τ*=0. At λ_env→∞: τ*→1. At λ_env=λ₀: τ*=0.5. |
| OPT-4 | δ* and τ* are logically coupled: δ* = (1−τ*)·δ*_stoch + τ*·(1/4) (P58 §6.3) | If both schedulers coexist, they must be consistent with this convex-combination constraint. |
| OPT-5 | Gumbel-Softmax annealing implicitly implements δ optimization: E[δ_T] = δ*(λ) + O(1/T²) (P57 Th4) | Any pre-built T-annealing schedule must be verifiable as serving the target δ*. |

---

### I-10: Molt-Aware Coordination and CTF Prevention (P59 §2–7)
**References:** P59 Definition 1, Definition 2, Theorem 1, Theorem 3, Theorem 4

| Check ID | Invariant | Code-level check |
|----------|-----------|-----------------|
| CT-1 | Capability model is continuous: C_i(t) ∈ [0, 1], NOT binary {0,1} (P59 §4.3) | Any capability check using `if agent.active` or `if agent.online` (boolean) is binary; must use continuous float m(t). |
| CT-2 | Molt function m(t) initial degradation: m(0) ≈ 0.3 (P59 M1) | Verify initial capability after molt transition is ~0.3, not 0, not 1. |
| CT-3 | Molt dip: m(t_dip) ≈ 0.2 at t_dip = 0.2·τ_molt (P59 M2) | The dip timing must be at 20% of molt period. The dip depth must be ~0.2. |
| CT-4 | CTF definition (P59 Def 2): failure occurs when m_i(t) < θ_min AND agent's self-reported status ≠ RED | CTF is specifically the *mismatch* between reported GREEN and actual degraded capability. A truthful RED report is NOT a CTF — P47 handles that. |
| CT-5 | α_molt(t) = α(t)·(1−M(t))·(1−β·M(t))/(1+β·M(t)); M→1 ⟹ α_molt→0 (P59 Th3) | Molt-aware scheduling must converge to pure round-robin during full-fleet molt. |
| CT-6 | Staggered molt minimum spacing: min\|φᵢ−φⱼ\| ≥ τ_molt/2 (P59 Th4) | Stagger scheduler must enforce this constraint between all pairs. |
| CT-7 | Maximum vulnerable agents under staggered schedule: at most 1 agent below θ=0.5 threshold at any time | Verify the stagger logic correctly limits overlapping vulnerable windows. |
| CT-8 | MS CTF probability ≈ 0.73 when master molts (P59 Th1a) | Monitor as target metric. Values > 0.9 or < 0.5 suggest implementation drift. |
| CT-9 | CW CTF rate ≈ 0.41 per cycle per K-agent group (P59 Th1b) | Same for Co-Worker pattern. |
| CT-10 | δ-based molt detection latency τ_detect ≤ 0.1·τ_molt (P59 Th2) | δ-based molt detector must trigger within 10% of molt period. |
| CT-11 | Molt vs. distribution-shift spectral discrimination uses ω_molt = 2π/τ_molt vs. ω_env = 2π/τ_e (P59 Lemma 2) | The discriminator must separate molt and shift events by frequency, not by δ-amplitude alone. |

**Critical code surfaces:** Scheduling code in `autoclaw/`, fleet coordinator, capability reporting, agent health API.

---

## SECTION 2: COMMON FAILURE MODES TO DETECT IN CODE

---

### F-1: Silent Conservation Violations (P56, P01)
**Detection:** Sum γᵢ + ηᵢ + δᵢ across all agents; verify (a) sum equals 1 per agent, (b) fleet-level Σ(γᵢ+ηᵢ) ≤ ΣCᵢ+ε at all times (not just at equilibrium).
**Code smell:** Direct arithmetic on γ, η without δ present; floating-point accumulation drift without correction.

---

### F-2: Temperature–Crystallization Inversion (P56 §3.3, P21)
**Detection:** Find all code paths where T is passed to the crystallization ODE. Verify that higher T yields strictly lower (or equal) dγ/dt at all (γ, Δ).
**Code smell:** `crystallization_rate = f(T, ...)` where ∂rate/∂T > 0. Usually a sign error in the denominator `(1+βT)` — the function 1/(1+βT) must be used, NOT (1+βT) or βT.

---

### F-3: Creative Zone Bracket Error (P02, P56, P60 §4.3)
**Detection:** Verify that [0.4, 0.6] (waking, P02/P56) and [0.6, 0.8] (oneiric, P60) are **disjoint intervals sharing a boundary at Δ=0.6**.
**Code smell:** Single `CREATIVE_ZONE = (0.4, 0.6)` hardcoded, reused for both waking and dreaming logic. Or code using `[0.4, 0.8]` as a single creative zone.

---

### F-4: Melt Pressure Never Triggers / Stale t_v (P56 §5.2, P59 §4)
**Detection:** The molt trigger requires P_melt > crystallization capacity. If `t_v` (last validation time) is never updated after a molt, staleness stays 0 and melting never triggers. The system reaches γ=1, η=0, δ=0 — the PMID frozen failure mode.
**Code smell:** `t_v` initialized once and never reset on molt; stale validation timestamps.
**Audit check:** Search for `t_v`, `last_validation_time`, `last_validated_at` assignments. Must be reset on molt AND on every validation event.

---

### F-5: κ(Δ) Denominator Wrong (P56 §3.2, Theorem 1)
**Detection:** The FWHM condition gives σ_c ≈ 0.085, rounded to 0.1. Theorem 1 states exp(−(Δ−0.5)²/0.02). Common bugs: using 0.1 (σ_c not squared), using 0.085² directly, or omitting the factor of 2 in the denominator.
**Test:** For a reference pair (Δ_in=0.5, Δ_out=0.4), the predicted ratio is exp(0.5) ≈ 1.6487 at the zone boundary and exp(0) = 1 at center. For Δ_out=0.3: ratio = exp(0.04/0.02) = exp(2) ≈ 7.389. Verify the implementation gives these values.

---

### F-6: Anomaly Spectrum as Present-Time Snapshot (P57 §4)
**Detection:** Theorem 2 requires the FFT of a *time series* of δ(t) values, not a single δ measurement. A monitoring system that only reports the current δ value cannot implement A(ω) and cannot provide early warning.
**Code smell:** `anomaly_score = current_delta` without any time-series window. No FFT or PSD computation.

---

### F-7: Capability Reporting Gap — Premature GREEN (P59 §4, §5)
**Detection:** Agents report GREEN based on new shell's nominal configuration, but actual capability is m(t_dip) ≈ 0.2. Code that sets `agent.status = GREEN` immediately after shell swap — before pathway strengths are restored — has this failure mode.
**Code smell:** Status promotion to GREEN at shell swap timestamp, without waiting for `m(t) ≥ θ_yellow` (0.75) or at least `m(t) ≥ 0.5` to hold.

---

### F-8: Fleet Simultaneous Molting (P59 §7.1)
**Detection:** If all agents have identical Cᵢ and identical environmental exposure, molting is synchronized (P56 Theorem 3). P(CTF_simultaneous for N=9) ≈ 1.0.
**Code smell:** All agents initialized with identical `conservation_constant` and same `molt_threshold`. No stagger offset randomization. No stagger scheduler.

---

### F-9: Dream Phase Using w=1 Instead of w=0 (P60 §3, Algorithm 1 Step 4)
**Detection:** The creative value during dreaming uses w=0: V(Δ, 0) = H(Y|X), strictly increasing. Using w=1 during the creative phase of Algorithm 1 artificially caps Δ at [0.4, 0.6].
**Code smell:** Dream-phase code calling the same `creative_value(Δ)` function used during task execution, with w hardcoded to 1.

---

### F-10: Monolithic Replay Buffer in Dreaming (P60 Algorithm 1)
**Detection:** Algorithm 1 requires splitting R into R_stable (p > θ_high) and R_frontier (p < θ_low, surprise > θ_s). A single replay buffer used for both phases violates the structure.
**Code smell:** Single `replay_buffer` list or deque used for both consolidation and creative seeding with no confidence-based partition.

---

## SECTION 3: EQUATION-LEVEL CODE CHECKS

For each equation, provide the expected form and a checklist of what must be present.

---

### E-1: Crystallization ODE (P56 Theorem 1)
```
Expected form:
  dγ/dt = α · exp(-(Δ - 0.5)**2 / 0.02) · (1 - γ) · (1.0 / (1 + β*T))
  OR: α · kappa(Δ) · (1 - γ) · phi(T)   where phi(T) = 1/(1+β*T)
```
Checklist:
- [ ] κ(Δ) denominator is exactly 0.02 (not 0.1, not 0.085²)
- [ ] (1−γ) saturation factor is present (zero crystallization at γ=1)
- [ ] φ(T) = 1/(1+βT) is the denominator form (NOT βT in numerator)
- [ ] α > 0 is agent-specific and configurable

---

### E-2: Melt Equation (P56 Theorem 2)
```
Expected form:
  dγ/dt_melt = -μ · σ(t) · (t - t_v) · γ
  staleness:    s(γ, t) = (t - t_v) · γ
```
Checklist:
- [ ] σ(t) is TV distance in [0,1]
- [ ] t_v is updated: on every validation event AND on molt completion
- [ ] μ > 0 is a melt constant (not a learning rate alias)
- [ ] Negative sign preserved: melting always reduces γ

---

### E-3: Melt Pressure and Trigger (P56 Definition 4, Definition 5)
```
  P_melt(t)    = μ · σ(t) · (t - t_v) · γ(t)
  Molt trigger: P_melt(t*) > α · κ(Δ) · (1-γ(t*)) · 1/(1+β*T)
```
Checklist:
- [ ] Both sides computed in dγ/dt units (consistent)
- [ ] Trigger fires when melt pressure exceeds crystallization capacity
- [ ] No hard-coded threshold without derivation from these two terms

---

### E-4: Molt Function (P59 Definition 1)
```
  m(t) = 1 - 0.8*exp(-t/τ_molt)
         - 0.2*exp(-(t - 0.2*τ_molt)**2 / (2 * (0.05*τ_molt)**2))
```
Checklist:
- [ ] Gaussian dip term is SUBTRACTED (m(t) goes below 1, dips to ~0.2)
- [ ] Dip center is at 0.2·τ_molt (not 0.5τ_molt, not arbitrary)
- [ ] Dip width σ = 0.05·τ_molt (narrow Gaussian)
- [ ] Setting dip amplitude to 0 reduces to: m(t) = 1 − 0.8·exp(−t/τ_molt) ✓

---

### E-5: Molt-Aware Scheduling α_molt (P59 Theorem 3)
```
  α_molt(t) = α(t) · (1 - M(t)) · (1 - β·M(t)) / (1 + β·M(t))
  M(t) = (1/N) · Σ_i 1[agent_i is molting at time t]
```
Checklist:
- [ ] M(t) is the fleet-wide molt fraction, computed per timestep
- [ ] α_molt → 0 as M → 1 (full fleet molt → pure round-robin)
- [ ] β > 0 is a cautiousness parameter (recommended: β=1.0)
- [ ] α_molt ≤ α(t) always

---

### E-6: Conservation Deviation at Molt Dip (P59 Theorem 2)
```
  δ_peak  = δ₀ + 0.64·γ_pre  + 0.04·η_pre    [approximate, at t_dip where m=0.2]
  Δδ_dip = (1-m_dip)·γ_pre + (1-m_dip²)·η_pre
           = 0.8·γ_pre + 0.96·η_pre
  For γ_pre=0.85, η_pre=0.0225:  δ_peak ≈ 0.83, spike ≈ 6.4× above δ₀≈0.13
```
Checklist:
- [ ] δ is computed as 1 − m·γ_pre − m²·η_pre (NOT 1 − m·γ_pre − m·η_pre)
- [ ] η_eff uses SQUARE of m: η_eff = m²·η_pre (critical: η = (1−γ)² quadratically)
- [ ] For typical params: δ spikes from ~0.13 to ~0.83 at dip
- [ ] Threshold detector at δ₀+0.3 must trigger within 0.1·τ_molt

---

### E-7: Uncertainty Algebra Combination Formula (P58 §3.3, Boxed)
```
  E[|a_i|²] = p_i⁽¹⁾ + p_i⁽²⁾
             + 2 · τ² · √(p_i⁽¹⁾ · p_i⁽²⁾) · cos(Δφᵢ)

  where Δφᵢ = φ_i⁽¹⁾ - φ_i⁽²⁾
```
Checklist — verify all three components present:
- [ ] Base term 1: pᵢ⁽¹⁾
- [ ] Base term 2: pᵢ⁽²⁾
- [ ] Cross-term coefficient: 2 · τ² · √(pᵢ⁽¹⁾ · pᵢ⁽²⁾) — note τ² NOT τ NOT τ⁴
- [ ] Phase factor: cos(Δφᵢ)
- [ ] Normalization: sums to 1 over all i

---

### E-8: Phase Noise Variance and Inverse (P58 §3.1)
```
  σ²(τ) = -2·ln(τ)          for τ ∈ (0, 1]
  σ²(0) = +∞
  Inverse: τ² = exp(-σ²(τ))   NOT exp(-σ²(τ)/2)
```
Checklist:
- [ ] σ²(τ) → +∞ as τ → 0 (handle as conditional: if τ==0 then σ²=inf)
- [ ] σ²(1) = −2·ln(1) = 0 (no noise at τ=1)
- [ ] Inverse uses exp(−σ²), NOT exp(−σ²/2) (factor-of-2 from original definition)

---

### E-9: Optimal Dream-Time Allocation Fraction (P60 Theorem 4)
```
  f* = δ / (δ + γ_stable)
  where δ = 1 - (γ + η),  γ_stable = |R_stable| / |R|
  Creative phase duration = f* · t_dream
```
Checklist:
- [ ] f* ∈ [0, 1] for all valid non-negative inputs
- [ ] f* → 0 as δ → 0 (δ=0: zero creative budget)
- [ ] f* → 1 as γ_stable → 0 (no fragile consolidation needed)
- [ ] Implementation: creative_phase_time = f* * t_dream

---

### E-10: Anomaly Spectrum A(ω) (P57 Definition 3, Theorem 2)
```
  A(ω) = |FFT(δ(t) - mean(δ))|²
  H(ω) = μ·γ* / (iω + λ_sys)     where λ_sys = α·κ(Δ*)·φ(T) + μ·σ₀·γ*
  R_δ,σ(τ) peak at τ* < 0
```
Checklist:
- [ ] δ(t) is a time series buffer, not a scalar
- [ ] FFT applied to δ(t) − mean(δ) (centered)
- [ ] H(ω) is a first-order low-pass with cutoff λ_sys
- [ ] Cross-correlation R_δ,σ(τ) computed; peak at τ* < 0 confirmed

---

## SECTION 4: PARAMETER BOUNDS AND EDGE CASES

| ID | Bound | Code check |
|----|-------|-----------|
| PB-1 | γ ∈ [0, 1] | After every update step; numerical integration may overshoot γ=1 |
| PB-2 | δ ∈ [0, 0.25] strictly | Clamp or raise error if δ > 0.25 + ε |
| PB-3 | τ (coherence) ∈ [0, 1] | No interpolation outside [0,1] |
| PB-4 | Δ ∈ [0, 1] | Required for both waking [0.4,0.6] and oneiric [0.6,0.8] zone validity |
| PB-5 | σ(t) (TV distance) ∈ [0, 1] | Two-point TV maximum is 1; other divergences must convert |
| PB-6 | T (Gumbel temperature) > 0 | T < 0 undefined for exponential family |
| PB-7 | τ_molt → 0 as λ → ∞ (rapidly changing environments molt every step) | Handle small τ_molt without float artifacts |
| PB-8 | Staggered molt inter-agent spacing ≥ τ_molt/2 | Violation causes overlapping vulnerable windows |
| PB-9 | Task pressure w: w=1 for task phase, w=0 for idle/dream phase | No intermediate w applied to creative value during dreaming |
| PB-10 | Default τ* = 0.5 (semi-quantum, moderate volatility, P58 §6.3) | If τ always defaults to 0, system is never in theoretically optimal regime |

---

## SECTION 5: COMMIT AREA → CHECKLIST MAPPING

| Commit area | Papers | Priority checks |
|-------------|--------|-----------------|
| State variable updates (γ, η, δ) | 56, 57 | CONS-1..5, ADV-1..5 |
| Crystallization rate function | 56, 02, 60 | CK-1..5, E-1, TM-1..3, F-5 |
| Dream/rollout scheduler | 56, 32, 60 | DRM-1..10, E-9, F-9, F-10 |
| Temperature/Gumbel annealing | 21, 56, 57, 58 | TM-1..5, E-1, UA-4..8, OPT-3..5 |
| Distribution shift detector | 56, 57 | MLT-1..5, ADV-3..5, F-4 |
| Molt trigger and shell transition | 56, 03, 59 | MOLT-1..6, CT-4..7, E-4..6, F-4..5 |
| Capability reporting / m(t) | 59 | CT-1..4, E-4, F-7 |
| Fleet scheduler/coordinator | 47, 59 | CT-5..11, CONS-4..5, F-8 |
| Belief combination / coherence τ | 58 | UA-1..10, E-7..8, OPT-4..5 |
| Anomaly/δ monitoring | 57 | ADV-1..5, E-10, F-6 |
| Optimal deviation scheduler | 57 | OPT-1..5 |
| Replay buffer | 60 | DRM-9..10, E-9 |
| Confidence cascade / zone transitions | 03, 58, 59 | CT-2..3, UA-10, MOLT-5..6 |

---

## SECTION 6: QUICK-REFERENCE EQUATION INDEX

| ID | Equation | Paper / Section |
|----|----------|-----------------|
| EQ-1 | dγ/dt = α·κ(Δ)·(1−γ)·1/(1+βT) | P56 Th1 |
| EQ-2 | κ(Δ) = exp(−(Δ−0.5)²/0.02), σ_c = 0.1, FWHM = 0.2 | P56 §3.2 |
| EQ-3 | dγ/dt|_melt = −μ·σ(t)·(t−t_v)·γ | P56 Th2 |
| EQ-4 | s(γ,t) = (t−t_v)·γ | P56 Def 3 |
| EQ-5 | P_melt = μ·σ(t)·(t−t_v)·γ(t) | P56 Def 4 |
| EQ-6 | τ_molt ≈ 1/(μσ₀)·√(2γ_max/(α·κ(Δ*))) | P56 Th3 |
| EQ-7 | T_idle = T_task + ΔT_relax·(1−exp(−t/τ_T)) | P56 §6.1 |
| EQ-8 | dΔ/dt = −λ_Δ(Δ−0.5) + ξ(t) | P56 Lemma 6.1 |
| EQ-9 | γ + η = 1 − c̄(1−c̄); δ = c̄(1−c̄) ∈ [0, 1/4] | P01 / P57 Def 1 |
| EQ-10 | E[T_recovery] = (1/(α·κ(Δ*))) · (1−δ₀)/(δ₀+ε(σ)) | P57 Th1 |
| EQ-11 | A(ω) = ‖H(ω)‖² · S_env(ω) + σ_n² | P57 Th2 |
| EQ-12 | H(ω) = μ·γ* / (iω + λ_sys); low-pass cutoff λ_sys | P57 §4.2 |
| EQ-13 | δ*(λ) = (√(λK+ε²)−ε) / (1+√(λK+ε²)) | P57 Th3 |
| EQ-14 | E[δ_T] = δ*(λ) + O(1/T²) | P57 Th4 |
| EQ-15 | σ²(τ) = −2·ln(τ); τ² = exp(−σ²(τ)); σ²(0)=+∞ | P58 §3.1 |
| EQ-16 | E[|a_i|²] = pᵢ⁽¹⁾ + pᵢ⁽²⁾ + 2τ²√(pᵢ⁽¹⁾pᵢ⁽²⁾)cos(Δφᵢ) | P58 §3.3 boxed |
| EQ-17 | τ*(λ) = λ / (λ + λ₀) | P58 Th3 |
| EQ-18 | δ*(λ) = (1−τ*)·δ*_stoch + τ*·(1/4) | P58 §6.3 |
| EQ-19 | C_eff(τ) = max_i p^(τ); GREEN τ>0.7, YELLOW 0.3<τ<0.7, RED τ<0.3 | P58 §7.2 |
| EQ-20 | m(t) = 1−0.8e^(−t/τ_m)−0.2e^(−(t−0.2τ_m)²/(2·0.05²τ_m²)) | P59 Def 1 |
| EQ-21 | δ_peak = δ₀ + 0.64·γ_pre + 0.04·η_pre; Δδ_dip = 0.8·γ_pre + 0.96·η_pre | P59 Th2 |
| EQ-22 | α_molt = α(t)·(1−M(t))·(1−βM)/(1+βM) | P59 Th3 |
| EQ-23 | V(Δ, w=0) = H(Y\|X); strictly increasing in Δ for w=0 | P60 Th1 |
| EQ-24 | V(Δ, w=1) = H(Y\|X)·I(X;Y) | P02 / P60 §2.1 |
| EQ-25 | Δ* = (α + β·Δ_buffer)/(α + β); canonical: ≈ 0.667 | P60 Th2 |
| EQ-26 | f* = δ / (δ + γ_stable) | P60 Th4 |
| EQ-27 | Inter-molt min spacing: \|φᵢ−φⱼ\| ≥ τ_molt/2 | P59 Th4 |

---

## SECTION 7: TOP-5 CRITICAL VERIFICATION PRIORITIES

These are the items most likely to cause **silent** correctness failures — no runtime error, just wrong behavior:

1. **κ(Δ) denominator MUST be 0.02** (CK-1, F-5). The kernel shape is central to crystallization rate correctness. A wrong denominator (0.1, 0.0072, or omitted factor-of-2) silently suppresses all creative-zone crystallization without any runtime error.

2. **δ must be computed at every timestep and never zeroed** (ADV-1, F-4). The entire anomaly detection framework (P57), molt detection (P59 Th2), and dream allocation (P60 Th4) collapse if δ is not maintained. A single reset-to-zero of δ is a silent catastrophic failure.

3. **Dream-phase creative value must use w=0, not w=1** (DRM-4, F-9). Confusing these two produces waking-zone Δ values in dreaming code, putting the system in the wrong operating regime and nullifying all oneiric-zone predictions (P60). Check Algorithm 1 Step 4.

4. **Capability report must not become GREEN before m(t) ≥ θ_yellow ≥ 0.75** (CT-2, F-7). Premature GREEN status is the definition of Capability Transition Failure (CTF, P59 Def 2). This is the code-level root cause of ≈73% MS CTF rate.

5. **Staggered molt spacing: min\|φᵢ−φⱼ\| ≥ τ_molt/2** (MOLT-6, CT-6, F-8). Fleet simultaneous molting gives P(CTF_simultaneous) ≈ 1.0 (N=9). The stagger scheduler is the single most impactful CTF mitigation. Any absence of stagger logic is a fleet-level correctness failure.

---

## SECTION 8: FALSE-POSITIVE AND FALSE-NEGATIVE GUIDANCE

| Symptom | Likely cause | Paper |
|---------|-------------|-------|
| dγ/dt never goes negative (molting absent) | t_v never updated; δ = 0 | P56 MLT-5, F-4 |
| DREAM improvement = 0% or negative | Dream phase uses w=1 (P02 constraint active) | P60 F-9 |
| Fleet CTFs during molt windows exceed 90% | No stagger logic; all agents molt simultaneously | P59 F-8 |
| Anomaly spectrum flat (no early warning) | δ computed as current value, not time series | P57 F-6 |
| Kernel rate independent of Δ | κ(Δ) not used; crystallization is constant | P56 F-5 |
| High-T agents crystallize faster than low-T agents | φ(T) has wrong sign; β is negative | P56 F-2 |
| Dreaming Δ stays in [0.4, 0.6] | Buffer anchor β is too strong; α too weak → Δ* < 0.6 | P60 DRM-5 |
| Co-worker CTFs < 0.05 per cycle | Capability is binary not continuous; CTF not modeled | P59 F-1 |
| Recovery time independent of δ | δ not tracked; recovery rate not δ-weighted | P57 ADB-3 |
| τ=0 yellow/green misclassification | Zone thresholds use γ-space values; τ thresholds differ | P58 F-10 (UA-10) |

---

*Checklist version: 1.0 · Source papers 56–60*
*Authors: SuperInstance Research Team (papers); this checklist generated for Hermes audit framework*
*Date: August 2026 · Path: /c/Users/casey/si-papers-new/papers/VERIFICATION_CHECKLIST_P56-60.md*
