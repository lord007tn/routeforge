# Road scalar-alias bridge: bounded execution readiness

Source-only audit, 2026-10-17. Only this NEW report is authored. Existing
bridge/oracle/protocol, original/package trees, evidence and engine files were
read without mutation. No bridge import, helper, parser, test, compiler,
formatter, optimizer, profiler or Git action ran. Root solely owns execution,
provenance/resources and index. The concurrent v4 finite build was untouched.

The smallest unchanged first original-input scope is already specified:
original400 then600 then1000, seed42, one fresh own zero-iteration constructor
per model, and three fresh road arms each completing36 offspring. This is
324 completed offspring across nine arms, not three36-offspring arms total.
It observes the existing scalar dedup; no structural survivor or quality
improvement is implemented. No native result is claimed by this audit.

## Source and prior evidence actually inspected

The six files under
`results/competition-round5/road-alias-occurrence/bridge-v1/` are still source
only. Current file-only SHA256 identities:

| File | SHA256 |
|---|---|
|apply_bridge.py|`d6360286ff8f47351fd9a57902d82e1506cfe241162e1b6e064159666d2f4aed`|
|mod.rs.in|`cf0b7a52234702704added37c01e347ed2b8767ddf7cc0ba7753888549b56708`|
|arm_glue.rs.in|`fdd4522a91dbb815fd054faf482c77976d5135c2cada4d67ea4a838708571622`|
|check_bridge.py|`fd51597debacda8a0a2140f9813ed58845294539b0a19a7d270aa1fa2ade1724`|
|test_bridge.py|`e8679c478d8d2d38204fa06029980823b8a1ead8c6287a5951129832e2c8f483`|
|README.md|`552f3bfa74c1207af98ab503717e578f66a04def3708f9651c2db9f31ccca40b`|

The source base intended by the applier is the existing
`road-alias-occurrence/original/`, not its older `package/` two-arm fork.
The original snapshot contains29 files. Pairwise file hashing found all29
identical to their corresponding files under byte-original
`baselines/baseline-release-4409/source/`; zero missing/different files.
This29-file native/manifests snapshot is a subset of the full161-file baseline
inventory, not a new161-file package. The road SHA is
`b4114f1e61aa9ab9a08c7a93b71ef1518aa3daad257a17682812752dfb6a8909`;
lib SHA is `896346ca9a1a6b91c59382d450d735fb201f241f0e726587434093c0d0759294`.

The first independent `oracle.py` is still
`bdb79813235cc6d4ec413273796069f629438664c5913961486829896d34c4a6`;
`test_oracle.py` is still
`63fe41dc0c597138b197ee5687a469a1dc9a2e554d7490dacd03222e5d5306bc`.
The retained `TEST-FINITE-attempt01.log` reports16 tests/OK. This is existing
oracle evidence, not a new run or evidence that the bridge's tests/native
copies passed. The first `ROOT-FINITE-GO.md` authorized only that old oracle
test; it does not authorize applying, compiling or running the bridge.
The earlier source review `round5-road-occurrence-bridge-review.md` identified
no concrete bridge algorithm defect, while requiring independent native and
actual-artifact gates. Nothing here upgrades it to runtime proof.

## Exact original inputs

File-only hashes now match all three hardcoded locks. Paths below
`results/competition-round5/benchmark-lab/`:

| Stops | Input | SHA256 |
|---:|---|---|
|400|`r5-road-first01-1/cvrp-loggi-400--baseline-4409--seed42/input.json`|`bbf7015206d5181921d433d36e8412924410d61bb6a576b86d6c424e7204c621`|
|600|`r5-road-first01-2/holdout-loggi-600--baseline-4409--seed42/input.json`|`fead91085a11a0a8660fbe522707ef6d9ff82371140b4d82a7f6ae844f70c03c`|
|1000|`r5-road-first01-3/cvrp-loggi-1000--baseline-4409--seed42/input.json`|`9a2ad8739942d34e98fdff248739a4f9638472279edf98901868079b617b949a`|

Do not substitute saved solutions or the stopped column archive. Native entry
preflights all three complete models before making its absent trace directory.
The checker separately locks all three hashes and proves its narrow whole
profile before using the finite cache oracle. Hash matching is established
here; successful native/profile certificate evaluation remains unexecuted.

## Minimal two-stage route to a first diagnostic

First freeze a new root-owned finite coordinator/GO, all six bridge files,
oracle identities, complete29-file original inventory, three inputs, exact
runtime/tool/dependency/loader/config context and default artifact. Apply once
to a fresh sibling package, outside bridge/original/old package. Retain the
first source map, manifest and all failures. Applier API is `--original`,
`--oracle`, `--target`, then read-only `--verify --target`. It does not launch
Cargo or a solver.

With exactly the29-file base, the source predicts five added Rust files:
`road_occurrence_bridge/{mod.rs,noobserver.rs,reference.rs,observed.rs,arm_glue.rs}`.
The lib append is one cfg(test) module declaration. Predict34 files enumerated
inside bridge-manifest.json and35 total package files including that manifest;
predict27 distinct library-test source paths. Root must compare actual full
inventories and actual Cargo ELF/.d/fingerprint rather than turn predictions
into provenance. The applier's verify reverses every arm to the full exact road
module including the original native test suffix and checks declared file
hashes. Review its actual replacement map, not just a true reverse flag.

Finite scope needs the bridge's EIGHT Python tests: four encoder/type/JSON,
two whole-profile and two trace-refusal cases. Its TWO native finite entries
are exactly:

* `road_occurrence_bridge::tests::typed_encoder_known_bytes_and_mutations`
* `road_occurrence_bridge::tests::actual_vec_dedup_orientation_and_tolerance_chain`

The untouched original `road_memetic::tests` also contains SIX native tests
(directed move algebra, SWAP*, insertion cache, inheritance/repair, block/tail
cuts and repeated commit drift). Running these in the same newly bound ELF is
a small useful preservation gate. Exclude the ignored occurrence entry
explicitly from finite execution; count written/actual names and all results.
The prior16 oracle cases cannot stand in for the new8 Python or2 native cases.

Only after finite/reversal/artifact gates pass, freeze a separate diagnostic
GO and one absent trace output. The exact ignored native entry is
`road_occurrence_bridge::tests::original_three_models_36_offspring`.
It requires all of:

* `REA_ROAD_BRIDGE_GO=original-3x36-source-bridge-v1`;
* absolute `REA_ROAD_INPUT_ROOT` pointing to the existing benchmark-lab;
* absolute, absent `REA_ROAD_OUTPUT` for this one diagnostic.

It calls the original constructor once/model with only max_iterations0,
seed42, parallelism1 and60000ms overrides; restores physical empty slots by
canonical scheduling; then runs noobserver/reference/observed in that order
from identical clones of that one start. Each arm uses original road defaults
(neighbors32,population8,SWAP*/crossover true,penalty_scale1,late acceptance false).
All11 original clock sites use the same existing fixed-work plumbing; no
new policy or seed is needed. The third fresh terminal control must remain.
Do not shrink to one model or remove an arm without a new reviewed identity.

## Concrete launch traps and required root closure

1. **Isolated Python sibling import:** `test_bridge.py` uses
   `from check_bridge import ...`. A direct isolated `python -I -S -B
   path/test_bridge.py` has no explicit sibling resolution. Root's frozen
   launcher should first verify the exact checker bytes, preload them into
   `sys.modules['check_bridge']` with the correct __file__, then execute/load
   the unchanged tests without reading an unbound pyc. This is a root launcher
   responsibility; no old test/checker mutation is needed. It is a source-level
   warning, not an observed import failure.
2. **Whole-tree provenance:** the applier hard-pins the road file; it does not
   independently authenticate every original29 file against4409. Its verify
   checks declared package files but does not reject extra unlisted files.
   Root must enforce exact original/output file sets, reject symlinks/unbound
   Cargo configuration and freeze bridge-manifest.json itself, before/after
   compiling. The read-only29-file parity observation above is useful input,
   not a replacement for the actual frozen inventory.
3. **One diagnostic child contains nine arms:** the existing ignored entry
   does not accept a one-size request. A usual180s CPU/240s wall child envelope
   is not its declared complete scope. One concrete proposal is CPU5, one test
   thread,8GiB AS,900/901s CPU and960s outer private-group wall, coordinatorCPU21.
   The three constructors each have60000ms configuration and each of nine arms
   has an original-poll cooperative60s abort. These bounds are proposed before
   costs; root must freeze or replace them explicitly, with verified reaping.
   They are not guaranteed run times, aggregate cgroup limits or speed evidence.
4. **Cooperative abort is not a hard60s arm timeout:** real time is checked at
   original polls. Header/encoding/I/O and an uninterruptible final block can
   extend between polls; the source has no final whole-arm60s assertion. State
   the actual poll-abort contract and enforce the outer process/group ceiling.
   Cap, abort, I/O failure, missing terminal or EOF remains failed/incomplete.

No other concrete source blocker was identified in this bounded read. Native
compilation, exact replacement counts, lifetimes, orientation test and full
trace behavior are still unknown. Do not repair a first failure automatically.

## Independent acceptance and consequence

The unchanged checker API takes `--input-root --output --package --oracle
--report` (new report path). Verify its bytes before execution and bind the
generated manifest/package and first finite oracle. It streams all three arms,
requires every complete model,253 ordered global checkpoints per history arm,
all36 offspring, exact13 Stats and cache/structure/scalar transition checks,
and fresh noobserver terminal/publication/poll-count agreement. It checks both
true and false scalar predicates, actual unstable-sort order, dedup orientation,
survivors, truncate8 and actual mating witnesses. Hidden rolling payloads are
bound by source/encoder evidence, not reconstructed from hashes alone.

All three sizes must be complete and independently valid before counting the
observed positive directed-distance removals. The original checker makes a
positive TOTAL occurrence an `occurrence_only` result; it does not require a
positive alias at every size. Retain all per-size zero/positive results. Zero
total means `STOP_before_native_structural_dedup`. Positive merely permits a
new survivor-policy proposal with its own semantic/quality tests. It establishes
neither a useful descendant nor a PyVRP road quality/speed gain, and does not
reopen the stopped route-column archive.
