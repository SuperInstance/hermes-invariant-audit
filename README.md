# hermes-invariant-audit

Executable audits of the P56-60 verification checklist.

The checklist names closed-form quantities and nine code smells. This crate
turns those named quantities into tests and turns the smells into a
grep-grade scanner. It records pass/fail with denominators. It does not
endorse the checklist quantities, and it makes no claim about minds or
consciousness.

Sibling crate: [hermes-gap-matrix](https://github.com/SuperInstance/hermes-gap-matrix)
audits a different source document.

## What a stranger can verify

Clone the repository and run:

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Those commands re-derive:

- that all 67 section-1 check IDs are present;
- that 53/67 evaluate a closed form or a stated numeric predicate;
- that 14/67 stay `[design]` because the checklist leaves them underspecified;
- that `κ(0.4) = κ(0.6) = e^(−0.5)` at denominator 0.02;
- that a wrong κ width of 0.1 does **not** pass the CK-3 battery;
- that the scanner fires on each seeded F-1..F-9 fixture (9/9) and stays
  silent on the clean control (0/9);
- that CONS-1 uses ε = 1e-4, so a sum miss larger than that fails.

```rust
use hermes_invariant_audit::{conservation_holds, coverage, kappa};

assert_eq!(coverage(), (53, 67));
assert!((kappa(0.5) - 1.0).abs() < 1e-12);
assert!((kappa(0.4) - (-0.5f64).exp()).abs() < 1e-12);
assert!(conservation_holds(0.50, 0.25, 0.25));
```

Scan a tree:

```text
cargo run -- scan fixtures/fail --json /tmp/hia.json --md /tmp/hia.md
cargo run -- checks
```

JSON and Markdown reports print files-scanned / files-scanned and
findings / files-scanned.

## Implemented versus design

N = 67 check IDs from section 1 of the checklist.

| Status | Count | Meaning |
|---|---|---|
| implemented | 53/67 | closed form or stated numeric predicate |
| `[design]` | 14/67 | missing formula, missing constant, missing series, or unmeasured empirical target |

`[design]` IDs: CONS-4, CONS-5, TM-4, ADV-5, MOLT-5, MOLT-6, DRM-3, DRM-4,
DRM-9, DRM-10, UA-7, OPT-5, CT-8, CT-9.

Pinned constants, exactly as the checklist states:

- κ(Δ) = exp(−(Δ−0.5)² / 0.02)
- φ(T) = 1/(1+βT)
- γ+η+δ = 1 with ε = 1e-4; δ ∈ [0, 0.25]
- staleness s = (t − t_v)·γ
- waking zone [0.4, 0.6]; oneiric zone [0.6, 0.8]
- canonical Δ* ≈ 0.667 at α=1, β=2, Δ_buffer=0.5
- τ zones: RED τ < 0.3, YELLOW 0.3 < τ < 0.7, GREEN τ > 0.7
- equality at τ = 0.3 and τ = 0.7 is unspecified and stays `[design]`

Closed-form f64 identities use abs err ≤ 1e-12. This crate is metric
scaffolding on f64. It is not an exact-substrate certifier.

## Scanner

F-1..F-9 are grep-grade static analysis over `.rs` and `.py`. F-10 is in
the checklist and is outside this crate's scanner scope.

The scanner can fire on comments and on this crate's own sources, because
those sources quote the smell tokens. Kill fixtures are the seeded files
under `fixtures/`.

## Honest limits

- E-4 as written gives m(0) ≈ 0.200 and m(0.2·τ) ≈ 0.145 on τ=1. The
  checklist writes ≈ 0.3 and ≈ 0.2. The E-4 coefficients are not retuned.
- OPT-1's closed form approaches 1 as λ → ∞. OPT-2 writes the limit 1/4.
  The formula is implemented; the mismatch is recorded.
- EQ-10 at δ=0 with ε=0.01 is finite. ADV-2 writes infinity. The formula
  is implemented; the mismatch is recorded.
- UA-1 tests identity and commutativity. Associativity of the renormalized
  boxed combination is not asserted.
- TM-2 requires φ to decrease in T. With β=1, φ(100) is about 0.0099, which
  is not ≤ 1e-4. β is not retuned.
- The reference oracle `cns_monitor_v3_telemetry.py` uses CONS-1 tolerance
  0.001 and a capability function that is not E-4. This crate follows the
  checklist, not the oracle.

## Provenance

`docs/source/VERIFICATION_CHECKLIST_P56-60.md` is a copy of the checklist
(sha256 `69b368a833a1766e520e89d974d2ccd26475393ea0e67b95b6642bda4c195146`).
The Windows original is not modified.

Pre-registration: `PRE-REGISTRATION.md` and `PRE-REGISTRATION.sha256`.

## License

MIT OR Apache-2.0.
