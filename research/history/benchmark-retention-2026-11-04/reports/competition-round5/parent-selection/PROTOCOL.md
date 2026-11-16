# Diversity-aware mating selection: declaration before timing

Clone original0.3.3, retaining its Config, crossover/education/repair/ruin,
penalties, population survival, archive and publication. The only search-policy
change is mating selection. After the existing current-penalty quality sort,
each member gets q_rank +0.8*d_rank, using the original survivor policy's
three nearest directed successor-Hamming distances. Larger nearest-distance
sums rank as more diverse; ties use the quality index. Compute each pair once.
Both parent candidates now use a two-sample tournament on this fitness. Retain
the original uniform-other fallback if both tournaments choose the same member.
The original second parent was uniform; this experiment intentionally changes
RNG consumption and the search trajectory. Population and objective/feasibility
ordering are not mutated by computing mating scores.

No aligned/best-of crossover, entry-guide capture or publication observer is
included. This is orthogonal to the simultaneous observer-recombination trial.
Default mode remains full, population20/education20ms/bootstrap40ms; no new
algorithm environment override. Original supplied-floor/publication safety
and static delivery/time-window profile remain unchanged. Extra diversity work
uses the same clock and may reduce offspring throughput. Counters count parent
candidate tournaments, including candidates not consumed by construction/ruin
branches; they do not by themselves prove better recombination.

One frozen source/binary/configuration covers all original eleven development
days, CPU16, oneCPU, original1s nominal static allocation and3s controller epochs,
due_neighbor0.35, original matrices/windows/capacities/services/hints. Fresh HGS
and release4409 controls, exact cyclic backend order declared before launch,
unchanged native helper ASTs and independent world/model/hash audits. No other
agent builds/tests/timers during native timing; whole-process consumption is
reported separately from nominal allocation. No new confirmation days consumed.

Independent rank oracles use a deliberately simple all-pairs/full-sort
specification, all tournament pairs for populations0..64 over four seeds, and
a concrete diverse but lower-quality winner. Existing canonical label, move,
cover, fleet and guard tests are retained. A complete fresh cohort and repeat
are required before any untouched confirmation or promotion. No claim of a
novel genetic-selection principle or measured superiority follows from source.
