# Canonical schedule: source-confirmed history-copy cost

2026-10-17. Read-only trace of the actual f5 package. The18.81s canonical timer
from the separate5k diagnostic surrounds the complete schedule call. Its
internal time split was not measured; this audit identifies work from source.

The scheduler already uses indices. It reads vehicle_idx and StopRef.job/
activity directly; sequence_loads scans route stops and route-member state.
It does not call Problem.validate, rebuild a whole-problem job index or create
a new Network on each route. Network's global maps are built once with Search.
An extra global lookup cache would therefore address an unobserved cost.

The private Label derives Clone with a Vec<Visit>. Visit contains owned strings
and load vectors. apply_leg clones the entire growing label at schedule.rs276;
each successful activity window clones its arrived label again at668. Refuel
branches have another clone at397. These are deep history copies, rather than
just copying a small label header.

For one initial label, one compatible place/window per activity and no fuel
branching, let m be the number of activity stops. History starts with one
depot visit. The two activity clones copy lengths1 through m, twice, and the
return leg copies m+1:

    2 * sum(j, j=1..m) + (m+1) = (m+1)^2 existing Visit records.

This excludes new Visit construction, Vec growth, load evaluation and other
work. It is quadratic in route length, not the global number of jobs. The
localized colored route bound is128. At that bound the expression is16641
deep copies per canonical call; this is an analytical count, not a measured
route length or runtime gain.

A narrow source prototype consumes labels only for the single-place,
single-window/no-fuel branch. The borrowed apply_leg wrapper retains a clone
and delegates to the same scalar body; generic rich expansion keeps its
existing behavior. Activity expansion can then reuse its unique owned
history. Keeping the old borrowed return leg would leave m+1 deep copies in
that simple case. Other scheduler costs, including optional max_places scans,
remain. No whole-scheduler linear-time or wall-speed claim follows.

The existing route_pool flat arena is a different private DP; there is no
reusable consuming schedule API. A general persistent history would need
additional memory and rich-branch analysis. The current prototype introduces
neither an arena nor recursive reference-counted chains. All sequence-load,
feasibility, floating arithmetic, branch order, deadline, prune and public
Route behavior must remain checked before any benchmark.

Source references under large-colored-policy-package01/src: schedule.rs96–202,
213–245,275–289,397,427,533–572,608–617,627–628,655–714,751–792;
model.rs839–856; travel.rs28–65; localized_cvrp.rs1050–1076;
large_colored_transaction.rs126–137. The source-only prototype and independent
tests are not compiled yet. No default or timed result is changed by this audit.
