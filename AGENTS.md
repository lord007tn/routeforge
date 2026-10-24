# RouteForge repository

The engine lives in `engines/routeforge-v3`; integrations in `integrations/`; research,
mathematics and the constraint contract in `research/`; benchmark supervisors and the
scale ladder in `tools/`. Earlier rounds are in `research/history`. Do not reintroduce engine snapshots,
binaries, caches or raw run outputs into the tree.

Before changing routing, business objectives, ingestion or benchmarks, read
`research/fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md` and the governing fleet
objective it links. Keep every declared hard constraint, custody/history,
accepted prefix and required activity binding. Future assignments stay free
subject to genuine eligibility. Never remove constraints or missing work to
manufacture coverage; unsupported and unmeasured requirements stay explicit.
Evaluate coverage and physical replay before comparing route cost or speed.

- Every published plan must pass `verify` / `verify_replan`; a process exit is not proof.
- `cargo test --release` in `engines/routeforge-v3` must stay green with the kernel unset.
  Also run the suite with `ROUTEFORGE_KERNEL=1` when changing `src/fleet_kernel.rs`.
- Compare engines only on matched inputs, budgets and pinned CPUs, one run at a time,
  and report partial coverage, failures and variance honestly.
