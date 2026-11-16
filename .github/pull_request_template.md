## What this changes

## Constraint contract

Which constraints or contract rows this affects, and confirmation that no hard
constraint, accepted prefix, onboard custody or required job is relaxed.

## Testing

- [ ] `cargo fmt --check` and `cargo clippy --release --all-targets -- -D warnings`
- [ ] `cargo test --release`
- [ ] `ROUTEFORGE_KERNEL=0 cargo test --release` and `ROUTEFORGE_KERNEL=1 cargo test --release`
- [ ] New constraint: scheduler, kernel and verifier tests, including a rejected violation

## Measurements (speed or quality changes)

Inputs, budget, CPU pinning, both arms, and every failed or partial run.
