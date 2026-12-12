# Licensing

## This repository

Code and documentation are released under the [MIT licence](../LICENSE),
copyright 2026 RouteForge contributors. The engine and both integration crates
declare the same licence in their manifests (`engines/routeforge-v3/LICENSE`
repeats it for the crate).

## Third-party software

* Rust dependencies keep their own licences. Their texts for the recorded release
  targets are in [`engines/routeforge-v3/third-party-licenses`](../engines/routeforge-v3/third-party-licenses/),
  indexed by [THIRD_PARTY_NOTICES.md](../engines/routeforge-v3/THIRD_PARTY_NOTICES.md).
  Other compilation targets may pull different dependency versions.
* The benchmark comparison installs PyVRP (MIT), OR-Tools (Apache-2.0) and pyvroom
  (BSD-2-Clause) from PyPI; no competitor source is vendored.
* No GPL code is in the tree. An earlier prototype route-pool backend used FILO2
  (GPL-3.0) and HGS; it was removed before release and is not published.

## Data

* The Git tree excludes the classic benchmark inputs. The separate v0.8.1
  replay archive includes the 24 selected instances and reference routes with
  their upstream MIT licence in `inputs/LICENSE` and source hashes in `manifest.json`.
  The standalone `benchmarks/compare` suite reads the
  [PyVRP/Instances](https://github.com/PyVRP/Instances) collection (MIT), which
  users fetch themselves; the original Solomon, Gehring and Homberger, and Li and
  Lim instances are public academic benchmarks.
* `datasets/` holds only manifests and hashes of inputs used in the research
  record, not the inputs. Generated fleet requests come from the generators in
  `research/fleet-quality-2026-10-19/scenarios` and `tools/`.
* Real-world travel data (for example the Loggi distance matrices from the public
  DIMACS/CVRPLIB distribution) keep their original terms.
