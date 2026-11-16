# Controlled fixed-work cache ablation

Declared before results. The first30s randomized screen mixes different wall-clock-cooled search trajectories, so proposal counts alone cannot isolate computation speed. This follow-up compares the same immutable CLI with cached mode0 and unchanged original-kernel mode1 on original Ghent5k/10k, seed42, three alternating-order repetitions per case.

Only algorithm configuration changes for this separate engineering profile: `max_iterations=25000` and `LOCAL_CACHE_TEMPERATURE=1e-300`, keeping the existing temperature floor exactly1e-9. The configured time limit remains30s, external wall/CPU40s, one actualCPU8,8GiB. The same model/constraints/job/vehicle arrays and constructor are used in each pair. No FILO or published-release quality ranking is made for this altered search configuration.

The cache module is byte-identical to frozen candidate767b4c93; a new example pin merely permits the explicit temperature override, default3unchanged. A valid fixed-work pair must finish all25000iterations before the deadline, have identical published routes/costs and all search counters, full independent coverage/constraint validation, equal actualCPU/input/caps, and the same executable/source. If any pair fails equality, preserve it and make no speed claim from it. Compare actual whole-process wall/user+systemCPU and RSS, reporting each repetition and descriptive ranges; no significance claim from three pairs.

Run order per case: repeat0reference→cached; repeat1cached→reference; repeat2reference→cached. This does not consume fresh confirmation seeds or replace the declared full development quality cohort.
