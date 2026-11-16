# Dynamic cycles01 declaration

One policy is fixed before outcomes: original 0.3.3 dynamic search and guide,
with the final 5% of the caller's initial remaining wall budget reserved for
canonical guide restoration and deadline-bounded one-out/one-in route matching.
No aligned crossover, best-of selection, publication-entry guide mutation,
subset DP or route-column pricing experiment is included.

The original operators retain their policy and RNG calls before the final
phase, but receive the earlier 95% phase deadline. This deliberately changes
how much work fits and does not promise timed-trajectory identity. The existing
example still supplies one unchanged overall deadline; no extra external time
or CPU allocation is added.

For each batch, select up to 32 nonempty physical routes using an independent
finisher RNG. Even batches choose one uniformly random job per selected route;
odd batches choose maximum directed deletion gain. If more than 32 routes are
active, shuffle the active route IDs uniformly and retain 32. Do not discard
negative deletion gains or infeasible residual sequences: an incoming job can
bridge a nonmetric/unreachable shortcut.

For each donor/recipient pair, scan all residual insertion gaps using complete
directed label composition. The edge price is the cheapest FEASIBLE physical
route objective, never the minimum penalized candidate. An independent
allowed-edge assignment finds arbitrary cycle lengths among selected routes.
All route replacements and the full objective/coverage are canonically staged
and verified before atomic publication. Deadline failure retains the last
verified incumbent. No idle vehicle activation or route-count objective change
is permitted.

Support is limited to the existing homogeneous directed-static-matrix,
single-window atomic-delivery Data profile, at most four resources. Rich/live,
locked-prefix/onboard, traffic/weather, fuel, multi-window, pickup-delivery and
heterogeneous physical-vehicle profiles are explicitly excluded. Those need a
different exact edge oracle and are not silently relaxed.
Delivery cancellation must be exact rather than merely within EPS, and all
passenger groups are excluded. These checks narrow the inherited profile and
leave the original native integer-delivery cases unchanged.

After tests, review and immutable pinning, the single frozen policy must run
all 11 original development days with fresh HGS and original 0.3.3 controls on
CPU16, original 3s controller and 1s static wall allocation. Case order:
458/17, 258/13, 258/31, 327/23, 327/43, 313/11, 313/53, 458/71, 258/79,
327/83, 313/89. Backend order rotates cyclically HGS/release/candidate by that
global ordinal, recorded before launch. Original due_neighbor0.35, inputs,
hints and revealed worlds remain unchanged. Keep all losses and actual
whole-CLI/controller resources. No new confirmation is consumed by this work.

The root agent must cue builds/tests after the quiet screens, then separately
cue native timing. No claim of exact real-number arithmetic or global routing
optimality follows from a floating-point restricted matching oracle.
