# Exact distance arithmetic: seed74 screen

The fresh matched 30-second screen still loses to FILO2 at both sizes. All four
outcomes pass original-model replay and postflight source/binary checks.

| Customers | Rust routes-local | FILO2 | Rust excess | Constructor to Rust gain |
| --- | ---: | ---: | ---: | ---: |
| 5000 |137444|134006|3438|13057|
| 10000 |249686|242144|7542|15617|

The decision is `stop_no_quality_win`. Both solvers receive the same complete
30-second budget, CPU4, one worker and8GiB, using seed74 and the frozen Ghent2
inputs. Arm order is Rust/FILO2 at5000 and FILO2/Rust at10000. Every Rust
constructor is independently replayed; there is no same-start or alternate
Rust-parent control in this four-outcome screen. Differences from prior seeds
cannot establish a causal speed or quality effect of this arithmetic change.

The registered protocol (`../../engines/tour-search/verification/rounding-protocol.md`)
removes only the redundant floor from `floor(sqrt(S)+.5) as i64`. Within the
validated nonnegative bounded coordinate domain, the integer cast already
performs that truncation. An independent integer square-root oracle checks
exact rounded distances, signed coordinate pairs, symmetry, coincident points,
large near-half thresholds and the allowed squared-span boundary. No route
metric, neighborhood, deadline polling or admission predicate is changed.

The [preceding sampled profile](static-kernel-profile-findings.md) supplied this
arithmetic hypothesis. Sampling is diagnostic; it neither proves a throughput
increase nor explains a particular fraction of the routing-quality gap. The
remaining repeated insertion and overlay work is a separately identified next
opportunity, with exact reuse confined to unchanged scratch state.

QA passes174 regular Rust tests, formatting, strict Clippy,15 pipeline tests
and96 tour verification tests at this checkpoint. The optimized build receipt,
all four outputs, constructors, frozen source/input/binary identities, durable
supervision and original process-group absence proof are retained in the
raw screen (`../../results/competition-round5/tour-search/route-rounding-ghent2-74/summary.json`).
These are static symmetric capacity-only cases. Gender eligibility, occupancy
mixing, time windows and dynamic conditions do not execute in this kernel and
cannot explain away these losses.
