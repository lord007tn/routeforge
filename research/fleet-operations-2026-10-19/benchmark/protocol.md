# Registered protocol, 2026-10-19

## Input and resources

Use exactly the original `Loggi-n1001-k31.vrp` decoded with the preserved parser.
Generated fixture manifests bind every original/parser/generator/output SHA256.
Stop counts are 200 smoke, 5,000 and 10,000 activity visits, respectively 100,
2,500 and 5,000 paired jobs. Vehicle counts are 8, 150 and 300. The fleet has
one-kg orders, 100 kg initial capacity and a two-kg capacity shock. Vehicle and
place eligibility lists are absent; actual onboard ownership and explicit
accepted prefixes alone restrict the dynamic residual.

One CPU, Linux affinity CPU 4; one solver worker and thread pool. Initial
constructed-witness improvement has 30,000 ms backend search. Each dynamic arm
has 20,000 ms backend budget and 30,000 ms full adapter budget. The 200-stop smoke
may use 3,000/2,000 ms backend budgets but does not count as a scale result.
`max_iterations=1,000,000` permits search; output must report actual iterations
and candidate evaluations, including a zero result. Never substitute fixed
vehicle ownership or zero-iteration construction for free-assignment search.

No benchmark, compilation or test executes concurrently with a timed run. Save
exact source/binary hashes, command, affinity and `/usr/bin/time` measurements.
Same-process warm/cold order alternates by revision (warm first in revision2,
cold first in revision3); results are conditional on that order, not isolated
process CPU-cache experiments. The observed trajectory follows the warm arm;
within each revision both arms see exactly the same physical observations.

## Constructed initial witness

Reserve two seed routes for the sender/receiver legs of one synchronized
transfer at t=18,000 s. Other routes use balanced contiguous blocks of repeated
published reference road order, depot pickups first and drops in that order.
Vehicle buckets are witness-only; no eligibility restrictions enter the input.
Schedule every sequence with the rich scheduler and independently verify the
entire serialized witness before running the initial improvement. Record its
cost and the improved cost separately. This seed contains information from a
published road solution and is explicitly not cold optimization.

## Parked simulated execution checkpoints

Execute emitted visits on only max(1, floor(fleet/10)) active routes. Prioritize
the vehicle with the initial driver swap. Stop after two activities or the first
delivery, whichever happens earlier. If that route has an emitted pending driver
handover, execute its actual visit prefix through that first handover before
parking, even when it loads more than two orders first. Record the extra actual
activities and reduced free-job count; do not invent a swap or skip its buffer.
This prevents advancing the observation clock past a still-pending early swap.
Stop before either synchronized custody
endpoint so a single side is never observed independently. Driver waits and
handovers before that boundary execute with their emitted clocks. A parked
state uses the exact visit location, cumulative route odometer, activity count,
visited locations and derived per-job onboard load. A handover produces an
explicit observed from/to driver record. Real providers supplied none of these
facts: they are labeled simulated execution of the emitted plan.

The common observed clock is at least120 s after the preceding observation and
60 s after the latest executed visit. Loaded vehicles are physically parked;
their onboard cargo continues to age during this waiting interval. Unstarted
vehicles remain at their old node with unchanged actual odometer. Do not execute
all depot pickups: that would hide free assignment by putting every job onboard.
Report the exact free unstarted/uncommitted job count at each checkpoint.

Preserve cumulative completion and driver records across both revisions. At
most two active vehicles accept one explicit next activity each. All other
unexecuted future activities remain movable. Preserve original activity IDs,
service definitions and histories; only change a future untouched job.

## Live updates and comparison

Each revision adds max(2, floor(current jobs/100)) required paired requests,
changes one untouched future drop node and service duration, reduces one
vehicle's capacity to max(2 kg, its observed onboard load), and supplies declared
synthetic traffic/rain time bands. Revision2 additionally introduces a90 s
driver handover at the observed vehicle-2 node with guaranteed synthetic
replacement readiness. That current driver cannot work beyond now+600 s.
The first capacity shock targets the final vehicle; revision3 targets the next
unstarted vehicle with capacity above2 kg, preferring the highest fleet index.
If all remaining candidates have departed, its actual onboard quantity remains
the hard lower bound. An unchanged repeated capacity value is not a new shock.

Materialize complete canonical warm and cold requests. Apart from
`previous_solution`, their serialized semantic values must compare equal.
Cold means no historical plan hint, while true onboard ownership and accepted
activities remain factual constraints in both arms. It does not mean clearing
the observed state. Store the common world and SHA256 along with both complete
request/result pairs.

The full arm timer starts before reading/deserializing its saved request,
includes the whole replan (prepare/search/replay/audit), output serialization,
fresh saved request/result re-read and independent `verify_replan`. Fixture
generation, checkpoint generation and initial materialization of input request
files are outside the arm timer. Comparison metrics writing is outside the
timer; its payload records the measured completion boundary. The backend limit
does not excuse a full-budget overrun: flag `within_full_budget=false` and keep
all artifacts. Do not enlarge either budget to force feasibility.
JSON file writes use a buffered writer with an explicit checked flush before
returning, shared by both arms. This removes tiny-write overhead on mounted
filesystems; serialization and flush remain inside the same measured boundary.
Flush is not a claim of filesystem crash durability or a dispatch transaction.

## Mandatory reported outcomes

Report required/assigned/unassigned jobs and activities, dispatchability,
independent physical replay violations, total remaining distance/duration/cost,
changed vehicle assignments/successors, iterations, evaluations and engine
phase times. Report full wall and process CPU seconds, plus whole-run resource
receipts. `/proc/self/status` VmHWM is explicitly a cumulative process peak,
not a per-arm memory peak; use the external process receipt for the whole run.

Finally invoke `replay` in a fresh process. It reads and independently verifies
the two initial plans and four saved dynamic request/result pairs, rebuilding
the residual observations rather than trusting the serialized residual model.
It also reconstructs the deterministic parked checkpoints and declared world
updates from the preceding saved initial/warm plan, compares the resulting
history/state/world to both arm requests, verifies the warm hint is exactly that
preceding plan and the cold hint is absent, and checks fixture/arm hashes plus
registered budgets against the saved summary. This proves simulation lineage;
it does not authenticate external GPS, driver or custody observations.
Compare the two saved worlds in each revision again. A source guard or failed
replay is a failed case, not a zero-violation result. Preserve raw failures and
do not relabel a reduced-feature rerun as FULL.
