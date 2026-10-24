# Scenario-wise dispatch dominance

**Measured outcome:** fresh seed26 loses to both trajectory parents at both
sizes, and one fallback exceeds the declared300ms planning cap. The
complete retained results (`../../engines/dispatch-search/verification/TRAJECTORY_RESULTS.md`)
and resource correction (`../../engines/dispatch-search/verification/planning-budget-correction.md`)
reject promotion. The finite-support proof below remains valid for admitted
transactions; it supplies no guarantee of realized day improvement.

The seed25 saved-value diagnostic (`../../engines/dispatch-search/verification/trajectory-value-diagnostic-result.json`)
separates exact arithmetic from realized routing. It independently checks all
20 captured native requests and their complete covers. At the first shared
decision divergence, additional mean-improving search selects a policy whose
realized day costs more. The already retained full-output equivalence test
finds no old/new functional difference when both bounded searches complete.

At258/epoch02, the extra transaction changes current model cost by+158 and
four future costs by[-105,-226,-186,-166]. The scaled objective improves by51,
but the paired scenario changes in current-plus-future cost are
`[53,-68,-28,-8]`. Actual current HGS cost increases1290; subsequent realized
cost differences sum to zero.

At458/epoch01, the model current change is-1491 and four future changes are
`[598,2051,210,1246]`. The mean improves by464.75, while scenario changes are
`[-893,560,-1281,-245]`. Actual current HGS cost improves165 and later realized
cost increases9879, giving total day regret9714. Later histories differ
endogenously. These are descriptive fixed-plan comparisons on reused
development data, not counterfactual proofs of the cause or holdout wins.

## A parameter-free conservative transaction rule

Keep the same four sampled worlds and define, for world s,

```text
J_s = C_current + C_future_s
F = 4*C_current + sum_s C_future_s = sum_s J_s.
```

The old search admits a fully feasible transaction when `delta F < 0`.
The opt-in robust mode additionally requires `delta J_s <= 0` for every
sampled world and a strict decrease for at least one world. Existing
transaction nomination/order, complete route feasibility, two-pass bound,
forecast samples and planning budget remain the same.

For any probability vector on this finite support,

```text
p_s >= 0, sum_s p_s = 1
delta E_p[J] = sum_s p_s * delta J_s <= 0.
```

Thus the model cannot worsen under any reweighting of these four worlds.
The uniform mean strictly improves; distributions supported only on unchanged
components may remain equal. Sequential admitted transactions preserve the
same component-wise non-degradation relative to the checked initial floor.
No learned threshold, extra samples or tuned confidence parameter is added.

This is conservative finite-support Pareto descent. It may reject useful
expected-cost tradeoffs or stop earlier in a local basin. It does not protect
against omitted/unseen demand, errors in heuristic recourse values, changing
traffic/weather or HGS's nonlinear refinement of a selected dispatch set.
It is a concrete experiment, not a regret bound for the actual operating day.

## Implementation and required evidence

Native trajectory search (`../../engines/dispatch-search/native/src/trajectory.rs`)
adds `solve_robust` behind the separate CLI flag `--trajectory-robust`.
The request schema stays unchanged. Default responses omit the optional
robust metadata; the existing default CLI/schema remain supported.

Every considered change stages all five complete route edits before the
gate. Signed arithmetic is checked before commitment. Metadata reports
mean-improving trials, vetoes by transaction/world, commits and initial/final
scenario costs. The Python boundary independently replays all ten initial/
final covers, recomputes the scenario vectors, and checks dominance and
counter identities before accepting a robust native result.

The registered fresh seed26 screen (`../../engines/dispatch-search/verification/trajectory-robust-protocol.md`)
compares the robust candidate against the cached default using the same new
binary, the byte-pinned uncached original and due-neighbor HGS. It requires
all eight outcomes and original-world replay under equal one-CPU/300ms
planning/3s submission budgets, strict HGS wins at both sizes and no
regression against either parent. Correct sampled dominance alone does not
pass those realized-quality gates.

These experiments retain the unlimited fresh-depot CVRPTW model. They do not
test moving/onboard vehicles, general passenger/cargo constraints, 5k/10k
dynamic requests or a10k-vehicle fleet.
