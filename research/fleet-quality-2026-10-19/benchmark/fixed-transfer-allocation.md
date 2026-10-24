# Fixed transfer times and contiguous search allocation

When every pending transfer has one point window at each endpoint and both
points are exactly the same value, every served transfer's start time is
already fixed by the input. The budget policy uses exact floating-point equality
for zero width and equal endpoints, not an approximate small-window test.
Handling must exceed the engine's tolerance, so tolerance-sized or zero handling
stays on the general path. Multiple windows and any positive window width also
retain general rendezvous search.

For this restricted profile, let the shared backend budget be `T` milliseconds.
The initial independent rich search receives `T - floor(T/4)` (normally75%),
capped by the remaining original monotonic deadline. At most one coordinated
retry receives at most `floor(T/4)` and the remaining original deadline. The
general profile retains up to four quarter-budget attempts. Integer budgets
use the existing one-millisecond minimum; if no complete millisecond remains
before initial search, return a previously verified incumbent or an explicit
unknown/error rather than extending the deadline to run a new search.

For exact start `t` and handling `h>0`, one vehicle cannot serially finish both
positive-length endpoint services starting at the same `t`. This removes timing
as a search dimension; it does **not** waive distinct physical ownership or any
other constraint. Every inner result still passes normalization and original
coupled replay. The independently verified original seed remains a floor.
Completed inner-attempt statistics still accumulate without importing old seed
counters. Error and deadline outcomes remain explicit; missed work is not an
infeasibility proof.

This is a resource allocation heuristic, not an optimization theorem. A longer
contiguous rich construction can use the available time more effectively than
restarting it four times. Two attempts can also explore fewer assignments than
four; matched-resource road and mixed-scenario measurements must establish the
actual tradeoff. No cold routing witness is introduced and no caller budget is
increased.
