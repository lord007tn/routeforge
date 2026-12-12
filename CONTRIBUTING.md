# Contributing to RouteForge

Thank you for helping. RouteForge is a feasibility-first routing engine: every plan
it publishes must satisfy every constraint in the request, checked by an
independent verifier. Contributions keep that property.

## Ground rules

1. **Never trade a hard constraint for coverage or cost.** A change may not drop,
   relax or silently ignore a constraint, an accepted prefix, onboard custody or a
   required job to serve more work. If a requirement is not supported, it stays an
   explicit gap. The [constraint contract](research/fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md)
   lists what is modelled and what is not.
2. **The verifier is the referee.** `verify` and `verify_replan` must accept every
   published plan. Search code may use approximations; publication may not.
3. **Measure before claiming.** Compare engines or versions only on the same inputs,
   budgets and pinned CPUs, one run at a time. Report partial coverage, failures and
   run-to-run variance. See [benchmarks/compare](benchmarks/compare/README.md).

## Development

Use Rust 1.99.0 and Python 3.12 or newer. The full check runs on Linux or WSL.
From the repository root, run `bash tools/check.sh`. For an engine-only change,
these are the individual checks from a fresh shell at the repository root.

```sh
cd engines/routeforge-v3
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release                       # default: the fleet kernel chosen per request
ROUTEFORGE_KERNEL=0 cargo test --locked --release   # scheduler path alone
ROUTEFORGE_KERNEL=1 cargo test --locked --release   # pure fleet kernel on every request
```

All three runs must pass. New constraints need tests for the scheduler, the fleet
kernel (when it times the constraint natively) and the verifier, including a test
in which the verifier rejects a violating plan.

## Checking the examples

After a release build, run the [quick start](docs/GETTING-STARTED.md#build-from-source)
and the [live demos](examples/live/README.md). CI exercises them on Linux.
Keep fixtures synthetic. Generated plans stay out of Git.

## Pull requests

* Keep a pull request to one change, with a description of what it affects in the
  constraint contract and how it was tested.
* Include measured results when a change is about speed or quality: the inputs, the
  budget, the CPU, both arms and every failed or partial run.
* Do not commit binaries, caches, raw run outputs or third-party datasets; generators
  and fetch scripts are welcome instead.
* By contributing you agree that your contribution is licensed under the MIT
  licence of this repository.

## Reporting problems

Ask usage questions in [Discussions](https://github.com/lord007tn/routeforge/discussions).
For a bug, open an issue with a small synthetic request, the command, the
engine version (`routeforge --version`) and what you expected. For security
issues, see [SECURITY.md](SECURITY.md).
