# Cargo constraints

The canonical Rust model supports declared equipment, one shared compartment's
maintained temperature bounds, incompatible class pairs and vehicle-specific
nonmixing. The fields are optional and additive to schema version 1.

```json
{
  "cargo_policy": {
    "classes": ["food", "chemical"],
    "incompatible_pairs": [["food", "chemical"]]
  },
  "vehicle_cargo_example": {
    "equipment": ["certified-fridge"],
    "temperature_c": {"min_c": 3, "max_c": 6},
    "no_mixed_classes": false
  },
  "job_cargo_example": {
    "class_id": "food",
    "resource": "kg",
    "required_equipment": ["certified-fridge"],
    "temperature_c": {"min_c": 2, "max_c": 8}
  }
}
```

Place `vehicle_cargo_example` under an actual vehicle's `cargo` field and
`job_cargo_example` under an actual job's `cargo` field. These examples are
fragments, not a complete Problem. `resource` must name an existing load
dimension. Classes must be declared in `cargo_policy.classes`. Pairs are
unordered and inherently symmetric; duplicate or reversed duplicate pairs,
self-pairs and unknown classes are invalid. Equipment lists reject duplicate
or blank names. Temperatures must be finite, ordered and no colder than
absolute zero. Unknown cargo fields are rejected, including unsupported
exposure-time or distance fields.

The vehicle temperature interval describes **maintained bounds**, not the
range of setpoints a refrigeration unit can achieve. It must be wholly
contained in every assigned job's acceptable interval. A vehicle declaration
of 0–10 °C does not establish 2–8 °C maintenance. No numeric tolerance widens
thermal limits. Required equipment must be explicitly declared; class names
never imply refrigeration. One fixed profile cannot serve chilled and frozen
jobs with disjoint acceptable ranges. Adjustable setpoints, transition time,
separate compartments, heat transfer, exposure clocks and measured temperature
telemetry are outside this contract.

Class presence follows each job's remaining positive load in its named cargo
resource at departure and after each pickup or delivery. The canonical load
tolerance is `EPS = 1e-6` resource units. Use appropriate units and magnitudes;
this floating point convention is not a physical safety certificate. A partial
unload retains the class until the remaining quantity falls within tolerance.
Incompatible classes can reuse a vehicle sequentially after unloading, without
implied cleaning or decontamination. General required cleaning transitions and
cross-job cleaning precedence are unsupported. A caller must constrain an
accepted sequence explicitly or conservatively separate vehicles where such
transitions are required; adding an unrelated visit alone does not enforce
cleaning between jobs. Residual contamination is not inferred.

`no_mixed_classes` disallows different declared classes simultaneously, while
allowing multiple jobs of the same class. `false` permits classes to mix unless
an incompatibility pair prohibits them. Untyped jobs do not acquire a class
automatically. The caller must classify every load covered by its cargo safety
policy; passenger eligibility remains independent. A zero-load visit does not
create cargo occupancy. All capacities, passenger rules, precedence, service
times, windows, fuel and road conditions still apply.

The scheduler maintains incremental class occupancy; the output verifier
independently derives classes from replayed per-job loads. Specialized CVRP,
exact subset, route-pool and short-route kernels conservatively decline cargo
metadata until they support its algebra. Rich search reschedules complete
candidate routes with cargo constraints. Existing Python acceptance replay
explicitly rejects active cargo input because it does not yet implement these
new checks. Use the canonical Rust library `verify`/`verify_replan` functions
or the CLI `validate`/`validate-replan` commands for them.

Live replanning preserves cargo definitions and authentic observed loads. It
rejects already incompatible onboard classes and lost required equipment or
temperature capability; changing the order of future deliveries cannot make
an unsafe current observation feasible. This is diagnostic rejection, not an
automatic cargo transfer or temperature recovery operation. A session freezes
completed job cargo semantics and the complete class policy. Changing that
policy after history exists requires an explicit future policy version model;
the current session rejects such rewrites conservatively. Vehicle capability
can change with a new observation, which rechecks remaining onboard cargo.

Root-run checks:

```text
cargo test --test cargo --test constraints --test dynamic --test session --test search_regressions
python3 -m unittest discover -s tests -p 'test_*.py'
cargo clippy --lib --test cargo -- -D warnings
```

These source tests cover conflict symmetry, sequential reuse, preload conflict,
named-resource presence, partial unloading, equipment and thermal containment,
malformed metadata, independent replay, live refrigeration loss, observed
conflicts, immutable history, specialized-backend rejection and existing
passenger/capacity/service behavior. Test execution and scale results belong in
the retained run evidence; this document does not assert unrun checks passed.
