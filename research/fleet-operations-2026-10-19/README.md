# Driver, cargo and transfer operations

Implementation and experiments for the current
[fleet research objective](../fleet-business-2026-10-19/GOAL.md).

- [Driver calendars and handovers](../../engines/routeforge-v3/DRIVERS.md)
- [Cargo lifetime and distance limits](../../engines/routeforge-v3/CARGO_EXPOSURE.md)
- [Direct synchronized transfers](../../engines/routeforge-v3/TRANSFERS.md)
- [Mathematical model and bounded search](MATHEMATICS.md)
- [Road workload generator, runner and protocol](benchmark/README.md)

The experiment uses actual published Loggi roadway distances. Generated orders,
vehicle fleet, time origin, travel speeds, events and execution observations are
synthetic. Cases count activity visits, with repeated orders on the original
1,000 customer locations. Broad finite exposure bounds and driver calendars test
feature coexistence; strict boundary behavior is checked separately in small
regressions. No competitor superiority or million-stop optimization is claimed.

The original road case is documented in the
[DIMACS CVRP competition rules](https://dimacs.rutgers.edu/files/6916/3848/0327/CVRP_Competition_Rules.pdf).
For a different real-road-time benchmark family, the
[EURO Meets NeurIPS paper](https://proceedings.mlr.press/v220/kool23a/kool23a.pdf)
and [ORTEC source repository](https://github.com/ortec/euro-neurips-vrp-2022-quickstart)
describe static and dynamic routing; they are references rather than a claim
that this workload reproduces that competition's exact contract. Prior algorithm
references remain in the fleet bibliography (`../fleet-business-2026-10-19/references.bib`).
