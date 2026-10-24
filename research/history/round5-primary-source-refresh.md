# Primary-source refresh,2026-10-17

This records research leads and boundaries; it is not new benchmark evidence.

* [Vidal, Split algorithm in O(n)](https://arxiv.org/abs/1508.02759v3) describes
  minimum-cost partitioning of a fixed giant tour into contiguous routes. Its
  result is conditional on that representation. Our two-open-path experiment
  instead chooses two interleaved subsequences. The different state space is
  useful motivation, not proof of superiority or a novelty claim.
* [Accorsi/Vigo, FILO2 source and results](https://github.com/acco93/filo2) and
  [Routing one million customers in a handful of minutes](https://doi.org/10.1016/j.cor.2024.106562)
  concern scalable static CVRP. Their reported scale does not prove support for
  moving heterogeneous fleets, onboard pickup/dropoff precedence, time-varying
  road travel, or fuel. The locally frozen binary and matched inputs remain the
  authority for our own comparisons.
* [Gibbons/Ventresca/Ombuki-Berman,2026v2](https://arxiv.org/abs/2601.17572v2)
  reports a linear Split extension for simultaneous pickup/delivery and time
  windows under a weakened triangle-inequality assumption. This is a lead to
  inspect, not an implemented feature here. Simultaneous pickup/delivery is
  not the same as arbitrary paired multi-stop pickup/dropoff, and that abstract
  does not establish multi-window, heterogeneous, onboard, fuel or traffic
  support. Preconditions and full derivation must be checked before reuse.

The institutional PDF of An efficient heuristic for very large-scale vehicle
routing problems with simultaneous pickup and delivery was discovered at
cris.unibo.it but its full-text fetch timed out. Its detailed methods are not
claimed as inspected or implemented. No upstream source code was copied in
this refresh. Existing primary-source/source-code investigations and all
negative measured results remain in the round5 ledger.
