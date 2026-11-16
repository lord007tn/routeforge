# Coupled dispatch assignment descent — pre-run protocol

The opt-in `paired` policy starts from the checked due-neighbor current dispatch
set, including every mandatory observed request. It builds complete current and
four sampled next-epoch covers for that same assignment. This gives a complete
joint incumbent before neighborhood search. The policy uses observed data and
independent public-catalogue samples only; it never receives the world seed,
unrevealed arrivals, a recorded action or an optimized historical route.

Let D be the currently dispatched observed requests and O the optional observed
requests. Every known optional request belongs either to the current cover or
to all four future covers, never both. Each future additionally covers all of
its own sampled new arrivals; mandatory observed requests remain current.
The shared insertion-model objective is

```
F(D, R) = 4 * cost(current routes) + sum_s cost(future routes_s).
```

Native search tests a single optional assignment toggle and a paired exchange
of opposite assignments. A toggle removes a request from its old cover(s) and
inserts it into its new cover(s). A paired exchange removes both requests before
inserting them on opposite sides. Candidate pairs use at most16 nearby opposite
requests; insertion checks all gaps within at most16 nominated routes plus a
feasible singleton. Only a strict reduction of the complete signed objective
can commit. Every affected route must replay directed travel, service, time
windows and capacity. A removal can itself be infeasible for nonmetric costs;
skip that proposal rather than assuming deletion is safe.

The route memberships of untouched requests remain fixed within a proposal.
A private example may therefore show a barrier for this implemented remove/
insert neighborhood, not for globally rerouting every route after a toggle.
Joint model improvement does not prove improvement of actual complete-day
driving cost. The recourse model still forces deferred work into the sampled
next epoch; it is not a full optimal multi-epoch policy.

Search is bounded by a cooperative deadline, with8ms reserved for native
finalization. If a complete joint floor exists, preserve and publish the last
complete incumbent on search exhaustion. A timeout before completing that floor
uses the independently checked explicit due-neighbor fallback in Python. Python
reserves40ms inside the same observed300ms planning allocation for output,
independent admission and hashing. Sampling, encoding, process startup, waits,
request/output persistence, all initial/final cover replays and hashes count.
Incomplete or late planning cannot change the fallback action. Malformed
complete output is an error, not a silently accepted model.

Both the initial and final five-cover states are retained for independent
replay. Their exact selected identities, partitions and scaled costs must agree;
the final model cannot exceed the independently validated initial model. Record
toggle/swap trials and accepts, accepted transactions, stopping status and
whether the final dispatch set differs from the checked due-neighbor set.
Accepted model cost is a planning diagnostic, not the realized episode metric.

The selected current set is routed once by the unchanged HGS binary, with the
existing collection deadline at observed start+2.65s. Preserve150ms native and
200ms submission reserves. Every complete action must flush within strict3s;
the official grace period is excluded. No forecast-HGS critics or external
optimization work receives additional CPU time. All arms use CPU16 and one
worker, matching the earlier dynamic contract; no new process memory/CPU cap
is substituted for the original protocol. Full process wall/CPU/RSS and every
epoch latency are retained.

## Fixed four-outcome development schedule

World seed18 is fresh for this policy's declared development screen. Solver
seed remains1 and never derives from the world seed. The aggregate driver runs
both cases even after a completed losing/invalid case; it stops if both declared
arm rows do not prove terminal owned-child cleanup.

| Case | Official instance | World seed | Arm order |
| --- | --- | ---: | --- |
| 258 | ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt | 18 | paired, due-neighbor HGS |
| 458 | ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt | 18 | due-neighbor HGS, paired |

Freeze every executed Python/Rust source, this protocol, original instance,
official environment/verifier and both original/copied executable hashes.
Capture nested Rust modules recursively. Require the same executed dependencies
between both cases, and run identity postflight even on failed arms. Retain all
four outcomes and fallback traces. Verify identical revealed arrival streams
and complete original-world feasibility/cost separately after execution.

Only a four-outcome aggregate can qualify the screen. Require all outcomes valid,
both cases strict cost wins, and at least one accepted native assignment change
whose final dispatch set differs from due-neighbor in each candidate episode.
Merely completing the native floor does not count as exercising the assignment
policy. Otherwise stop before confirmation/expansion. A qualifying screen is
review-only and does not establish consistent superiority on unseen cases.
Older seed17 marginal results remain unchanged and cannot provide a causal
paired comparison with this different world seed.

This remains unlimited fresh-depot dispatch with directed road times, capacity
and time windows. The bounded native model supports at most1500 jobs per world.
It does not establish moving/onboard/locked-prefix repair, passenger/cargo policy
support, or5k–10k-stop dynamic performance. Those remain requirements of the
broader goal. Execution is pending.
