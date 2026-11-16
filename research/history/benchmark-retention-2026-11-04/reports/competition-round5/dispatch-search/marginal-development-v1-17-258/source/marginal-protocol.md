# Marginal insertion dispatch development protocol

This is a new, opt-in unlimited fresh-depot EURO policy. The old balanced,
balanced-native, balanced-hgs and due-neighbor paths retain their defaults.
It is not a moving/onboard/committed fleet test and makes no large-fleet claim.

## Decision and exact route contract

Let D be currently mandatory requests, O currently optional requests, and A_s
the new hypothetical requests in each of four next-epoch samples. A feasible
joint decision has current cover R_0 of D plus dispatched optional requests,
and each future cover R_s of A_s plus exactly the SAME deferred optional set.
The estimated objective is:

```
C(R_0) + (1 / 4) * sum_s C(R_s).
```

The native kernel constructs mandatory-only current anchors and synthetic-only
future anchors using the same three deterministic insertion orders already
implemented in dispatch-columns, selecting the cheapest complete cover in each
case. It does not delete customers from a previously valid route and assume
the deletion remains feasible. Every anchor and committed route is replayed.

For an optional request j, insertion between a and b has signed directed cost:

```
delta = d(a,j) + d(j,b) - d(a,b).
```

Capacity and time feasibility use exact existing Route earliest-departure and
latest-suffix caches, including waiting, service and depot return. Costs can
decrease after inserting a node in a directed nonmetric matrix; no delta is
clipped. Search checks all gaps in at most16 routes nominated by nearest
customers in either directed sense, plus a fresh singleton route. Thus the
best insertion is exact within that disclosed sparse candidate set.

Optional jobs are ordered once by INITIAL absolute scaled marginal regret,
then latest singleton departure and request ID. This priority is not dynamically
updated. Offers ARE recomputed from current routes/caches when each job is
processed. Dispatch j when `4 * current_delta < sum(future_delta)`; otherwise
insert it into all four future covers. Ties defer. All four offers are gathered
before any future is mutated, and incomplete native work emits no valid plan.
There is no column MIP, HGS critic, learned value function or optimality claim.
One final unchanged HGS call refines only the selected actual current requests.

The native and Python boundaries independently require complete shared covers,
unique request IDs, exact directed cost, capacity, all time windows, service and
depot return. The Python caller restores original epoch-local nodes, and the
existing official controller validates their mapping through `request_idx`.
Repeated physical `customer_idx` locations remain distinct requests.

## Information and budget isolation

Only the public observation and public `static_info.dynamic_context` catalogue
enter the policy. Forecasts reuse `sample_future`'s announced distribution:
four independent100-draw attribute arrays per world, correctly filtered for the
next planning clock. The independent solver RNG is seeded by solver seed,
current epoch and the existing SAA constant. It never receives the environment
day seed, hidden arrivals, recorded competitor actions or revealed-world hashes.
Known optional request clocks shift by exactly3600 seconds; native validation
checks their unchanged identities, loads, services and directed observed arcs.

The whole planning cap is `observed_started +0.30s`. It includes the checked
due-neighbor fallback, sampling, conversion, request serialization/persistence,
one stdio child, cancellation/reaping, response persistence, independent replay
and binary hashing. The native request bytes and SHA256, stdout and stderr are
retained in local scratch. Preparation or admission that exhausts this cap
discards the entire partial decision for an explicit checked due-neighbor
singleton floor. Invalid complete responses are hard failures, not fallbacks.

The exact receipt states are `native_marginal`,
`explicit_due_neighbor_fallback`, or `terminal`. Every receipt exposes
`planning_elapsed_s`, `native_attempted`, `native_completed`, and
`fallback_reason`; fallback epochs cannot be credited as new-policy execution.
Empty/all-mandatory/final epochs bypass forecast planning. Every real routing
call retains its supplied verified seed as a feasible floor.

With the frozen3s epoch limit, actual HGS collection ends at observed start
plus2.65s. The existing150ms native-publication and200ms submission reserves
remain. Roughly2.3s routing time is a target to measure, not a guaranteed timing
result: fallback validation, OS cancellation and final admission remain charged.
All writes and full action flush stay inside the strict3s observation clock;
the official grace period is not credited. Existing native size bounds remain
1500 requests; a timeout is not evidence of infeasibility or scale support.

## Registered four-outcome development screen

Freeze these two reused development instances and day seeds before runs:

| Instance | Day seed | Arm order |
| --- | ---: | --- |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt | 17 | marginal, due-neighbor HGS |
| ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt | 17 | due-neighbor HGS, marginal |

Run `benchmarks/.venv/bin/python -B engines/dispatch-search/marginal_screen.py --name marginal-development-v1-17`; it retains sibling `-258` and `-458` case archives.

Both arms receive the same strict3s per observed epoch, CPU16 affinity, one
worker, unchanged HGS executable and solver seed1. These inputs have been used
for development; neither these day seeds nor this small screen establishes
unseen confirmation. Capture source, native executable, original input and
official dependency hashes before execution, retain all four outcomes including
errors/late submissions, and postcheck every captured identity in a finally path.

Report complete-day driving cost, each epoch's selected count/status, total
fallbacks, violations, submission wall time and full-process CPU/wall/RSS.
An algorithm-quality claim requires at least one nonterminal `native_marginal`
epoch per case, both full candidate episodes strictly valid, zero violations,
and lower full-day cost than BOTH fresh due-neighbor controls. Otherwise stop
this profile before confirmation; no replacement day or automatic expansion.
Even passing this development gate is not a claim of consistent superiority.

Replay every action sequence through the existing independent revealed-world
verifier. Require complete identical first-seen arrival-stream SHA256 values
across arms, no repeated dispatch, every hard obligation served, and replayed
cost equal to reported cost. Generate those fingerprints only AFTER evaluation;
they are never planner inputs. Do not compare epoch costs as quality when the
dispatched request sets differ.

## Specific witness and limitations

At Q2, depot0, mandatory job at10, optional jobs at11 and12, all demand1,
suppose each hypothetical next world contains a new demand1 job at12. The
existing due-pair criterion can select both optionals independently despite
their shared capacity. Initial marginal regret defers the optional at12 into
the future route, then recomputes and dispatches the optional at11 alongside
the mandatory job. The estimated coupled cost is22+24=46, versus46+24=70 for
dispatching all current jobs. This is a deterministic kernel witness, not an
observed-day win or a claim that the hypothetical arrival will occur.

The policy is a myopic four-sample greedy approximation. Sparse insertion,
fixed priorities, one-epoch recourse and inexpensive anchors can misprice future
work. The retained common-state intervention already showed that a cheaper
immediate dispatch can worsen the full day; this policy does not reuse that
recorded action. Persistent hypothetical route caches are not carried into the
real next epoch. Traffic, weather, finite moving vehicles, pickups and committed
prefixes require a different operational model and remain outside this profile.
