# Vehicle routing: the state of the art, and where RouteForge fits

This survey places RouteForge among published methods and open-source solvers. It
separates what the literature establishes, what other solvers offer, and what we
have measured ourselves. Measured claims link to their data; everything else is
cited.

## 1. Problem families

The *capacitated VRP* (CVRP) asks for minimum-cost routes from a depot that serve
every customer within vehicle capacity. Most practical variants add attributes:
time windows (VRPTW), paired pickups and deliveries (PDPTW; Savelsbergh and Sol,
1995), passenger transport with ride-time limits (the dial-a-ride problem, DARP;
Cordeau and Laporte, 2007), several depots, heterogeneous fleets, driver rules and
energy. Vidal et al. (2013a) survey these *multi-attribute* variants and the
heuristics that handle them. In *dynamic* routing, requests, travel times and
vehicle states change while plans execute (Pillac et al., 2013).

RouteForge targets the rich, dynamic end: one model with all of these attributes
at once, live state (accepted prefixes, onboard custody, vehicles between stops),
and independent verification of every plan.

## 2. Exact methods

Branch-cut-and-price is the strongest exact approach. VRPSolver (Pessoa et al.,
2020) solves a generic class of VRPs and proves optimality on many classic
instances with up to a few hundred customers. Exact methods give bounds and
certificates, but their running times and modelling restrictions rule them out for
live replanning of large, rich fleets. RouteForge uses small exact components
only (for example route-subset dynamic programming on tiny static cases).

## 3. Heuristics at the frontier

* **Hybrid genetic search (HGS)** combines a population, crossover, local search
  with granular neighbourhoods and penalised infeasible solutions (Vidal et al.,
  2012; with time windows, Vidal et al., 2013b; unified framework, Vidal et al.,
  2014). The open-source HGS-CVRP adds the SWAP\* neighbourhood and remains a
  reference for CVRP quality (Vidal, 2022). PyVRP builds on these ideas for VRPTW
  and many variants (Wouda, Lan and Kool, 2024).
* **Ruin and recreate.** Schrimpf et al. (2000) introduced removing part of a
  solution and reinserting it. Adaptive large neighbourhood search (ALNS) learns
  which removal and insertion heuristics to use (Ropke and Pisinger, 2006; Pisinger
  and Ropke, 2007), with relatedness-based removal from Shaw (1998). *Slack
  induction by string removals* (SISR; Christiaens and Vanden Berghe, 2020) removes
  strings of consecutive customers from neighbouring routes and reinserts greedily
  with "blinks"; with simulated annealing it matches or beats dedicated methods on
  CVRP, VRPTW and pickup-and-delivery benchmarks.
* **Large scale.** FILO (Accorsi and Vigo, 2021) keeps iterated local search
  localised and runs in near-linear time; FILO2 routes one million customers in
  minutes (Accorsi and Vigo, 2024). Knowledge-guided local search (Arnold and
  Sörensen, 2019) and the very-large-scale heuristic of Arnold, Gendreau and
  Sörensen (2019) are other references at 10,000+ customers.
* **VRPTW specialists.** The edge-assembly memetic algorithm (Nagata, Bräysy and
  Dullaert, 2010) produced many best-known VRPTW solutions. LKH-3 extends
  Lin–Kernighan–Helsgaun to constrained TSPs and VRPs (Helsgaun, 2017).
* **Learning.** The EURO Meets NeurIPS 2022 competition (Kool et al., 2023) posed
  static and dynamic VRPTW; strong entries combined operations-research
  heuristics (often HGS) with learned dispatch policies.

**Speed techniques** matter as much as the metaheuristic: granular neighbourhoods
that only consider short arcs (Toth and Vigo, 2003), constant-time feasibility
checks by concatenating route segments (Savelsbergh, 1992; Vidal et al., 2014),
and controlled infeasibility through penalties (Vidal et al., 2013b).

## 4. Rich constraints in the literature

| Attribute | Key references | RouteForge |
|---|---|---|
| Drivers' working hours (EU Regulation 561/2006) | Goel (2009); Kok et al. (2010) | Continuous and daily driving limits, breaks and daily rests, waiting as rest, clocks carried into replans ([DRIVERS.md](../engines/routeforge-v3/DRIVERS.md#driving-and-rest-rules)) |
| Time-dependent travel | Ichoua, Gendreau and Potvin (2003): FIFO speed integration | Interval and arc multipliers integrated along the leg, road closures |
| Refuelling | Erdoğan and Miller-Hooks (2012): green VRP with fuel stations | Tank, reserve, distance/load/idle consumption, station windows and pumping rates |
| Pickup and delivery, dial-a-ride | Savelsbergh and Sol (1995); Cordeau and Laporte (2007) | Multi-stop jobs with precedence graphs, ride-time limits, passenger groups |
| Transfers and synchronisation | Drexl (2012); Masson, Lehuédé and Péton (2013) | Synchronised direct transfers of indivisible cargo between vehicles |
| Perishables and cold chain | Hsu, Hung and Li (2007) | Equipment, temperature ranges, FIFO cargo age and onboard distance |

Our [capability comparison](../docs/CAPABILITIES.md) checks which of these the
main open-source solvers express natively.

## 5. Open-source solvers

| Solver | Language, licence | Approach | Strength |
|---|---|---|---|
| [OR-Tools](https://github.com/google/or-tools) | C++ with Python/Java/C#, Apache-2.0 | Constraint-programming routing library, first solutions plus local search (guided local search) | Very general modelling with dimensions, disjunctions, breaks |
| [VROOM](https://github.com/VROOM-Project/vroom) | C++, BSD-2-Clause | Construction plus local search, JSON API | Speed on CVRP, VRPTW and PDPTW, easy integration |
| [PyVRP](https://github.com/PyVRP/PyVRP) | C++ core, Python, MIT | Iterated local search with HGS-style operators | State-of-the-art quality on VRPTW and many variants |
| [jsprit](https://github.com/graphhopper/jsprit) | Java, Apache-2.0 | Ruin and recreate | Extensible constraints in Java |
| [Timefold Solver](https://github.com/TimefoldAI/timefold-solver) | Java/Python, Apache-2.0 | Constraint streams with local search | General planning, scoring rules in code |
| [HGS-CVRP](https://github.com/vidalt/HGS-CVRP) | C++, MIT | Hybrid genetic search | CVRP reference |
| [FILO2](https://github.com/acco93/filo2) | C++, GPL-3.0 | Localised iterated local search | Very large CVRP |
| [LKH-3](http://webhotel4.ruc.dk/~keld/research/LKH-3/) | C, academic licence | Lin–Kernighan–Helsgaun | Constrained TSP and VRP quality |

## 6. Benchmarks and conventions

Solomon (1987) instances (100 customers) and the Gehring and Homberger (1999)
extension (200–1,000) are the VRPTW standard; Li and Lim (2003) built the PDPTW
counterparts. Uchoa et al. (2017) introduced the X set for CVRP. The DIMACS
implementation challenge (2021) fixed VRPTW conventions: one-decimal truncated
Euclidean distances and total distance as the objective. Results differ by
convention, so we always state ours ([benchmarks/compare](../benchmarks/compare/README.md)).

## 7. Where RouteForge stands

Measured, on one core with matched budgets and an independent checker
(RouteForge 0.5.0):

* **Classic VRPTW and PDPTW** (184 instances, one core, 10–100 s;
  [full tables](../docs/results/0.5.0/classic/summary.md)): mean gap to the
  best-known solutions 0.20% for RouteForge, 0.18% for PyVRP, 2.33% for VROOM
  and 6.51% for OR-Tools. RouteForge reaches the best-known solution on 135
  instances (PyVRP 124) and wins 38 instances against PyVRP for 23 losses. It is
  ahead on Solomon VRPTW and on Li and Lim instances with 400–1,000 customers
  (0.05% against 0.19%), and behind on Gehring and Homberger VRPTW of that size
  (0.81% against 0.66%), where PyVRP's hybrid genetic search with
  penalised infeasibility remains stronger. The gain over 0.4.0 (0.41%) comes
  from a granular local search, in the spirit of HGS's moves (Vidal et al.,
  2013b; Vidal, 2022), applied after every string-removal ruin and recreate.
* **Rich fleets** (generated city and regional fleets with every constraint
  family; [city](../docs/results/0.5.0/rich-city/summary.md),
  [regional](../docs/results/0.5.0/rich-regional/summary.md)): every RouteForge
  route is executable; the other solvers, given what they can express, plan
  routes of which 30–50% of the jobs can run in the city fleets. With multi-trip
  vans, per-vehicle prices and EU driving rules RouteForge serves every job of
  the regional fleets; PyVRP, which models reloads and prices, serves as many at
  250–500 jobs, and RouteForge's plans cost 4–10% less under the declared prices.
* **Live fleet requests** (5k–100k jobs with fuel, passengers, cargo, drivers,
  transfers and live state, 20 s on one core): every job at 5k, all but two at
  10k, 99.4% at 25k with the road matrix, 78–90% at 100k
  ([fleet runs](../docs/results/0.5.0/fleet-serial.csv)); level with 0.4.0,
  since local search does not apply to these routes yet.
* **Scale:** parallel spatial partitions serve 82%, 68% and 51% of synthetic
  requests with 250k, 500k and 1M stops with 16 workers in 60 s
  ([runs](../docs/results/0.5.0/scale-partitions.csv)), as 0.4.0 did. This is
  partial coverage, not a solved instance.

The combination is what we believe is distinctive: every attribute in section 4 in
one model, live replanning with custody and accepted prefixes, and a verifier that
replays every published plan independently of the search.

## 8. Open problems for RouteForge

* Gehring and Homberger VRPTW at 400–1,000 customers (R2, RC1): population-based
  diversity, or penalised infeasible search, on top of the local search.
* Local search for pickup-and-delivery pairs and for rich routes (fuel, rest
  rules, drivers), which needs pair moves and concatenation-based timing for
  those attributes.
* Driver rules: duty-time (working-time directive) limits, weekly rests,
  multi-manning and driver relocation between vehicles.
* Reloads: returns of picked-up goods to the depot and depot opening hours.
* Full coverage at 25k–100k within 20 s on one core, and at 1M with many cores.

## References

- Accorsi, L., and Vigo, D. (2021). A fast and scalable heuristic for the solution of large-scale capacitated vehicle routing problems. *Transportation Science*, 55(4), 832–856. doi:10.1287/trsc.2021.1059
- Accorsi, L., and Vigo, D. (2024). Routing one million customers in a handful of minutes. *Computers & Operations Research*, 164, 106562.
- Arnold, F., Gendreau, M., and Sörensen, K. (2019). Efficiently solving very large-scale routing problems. *Computers & Operations Research*, 107, 32–42. doi:10.1016/j.cor.2019.03.006
- Arnold, F., and Sörensen, K. (2019). Knowledge-guided local search for the vehicle routing problem. *Computers & Operations Research*, 105, 32–46.
- Christiaens, J., and Vanden Berghe, G. (2020). Slack induction by string removals for vehicle routing problems. *Transportation Science*, 54(2), 417–433. doi:10.1287/trsc.2019.0914
- Cordeau, J.-F., and Laporte, G. (2007). The dial-a-ride problem: models and algorithms. *Annals of Operations Research*, 153(1), 29–46.
- Drexl, M. (2012). Synchronization in vehicle routing—a survey of VRPs with multiple synchronization constraints. *Transportation Science*, 46(3), 297–316.
- Erdoğan, S., and Miller-Hooks, E. (2012). A green vehicle routing problem. *Transportation Research Part E*, 48(1), 100–114.
- European Parliament and Council (2006). Regulation (EC) No 561/2006 on the harmonisation of certain social legislation relating to road transport.
- Gehring, H., and Homberger, J. (1999). A parallel hybrid evolutionary metaheuristic for the vehicle routing problem with time windows. *Proceedings of EUROGEN99*.
- Goel, A. (2009). Vehicle scheduling and routing with drivers' working hours. *Transportation Science*, 43(1), 17–26. doi:10.1287/trsc.1070.0226
- Helsgaun, K. (2017). An extension of the Lin-Kernighan-Helsgaun TSP solver for constrained traveling salesman and vehicle routing problems. Technical report, Roskilde University.
- Hsu, C.-I., Hung, S.-F., and Li, H.-C. (2007). Vehicle routing problem with time-windows for perishable food delivery. *Journal of Food Engineering*, 80(2), 465–475. doi:10.1016/j.jfoodeng.2006.05.029
- Ichoua, S., Gendreau, M., and Potvin, J.-Y. (2003). Vehicle dispatching with time-dependent travel times. *European Journal of Operational Research*, 144(2), 379–396.
- Kok, A. L., Meyer, C. M., Kopfer, H., and Schutten, J. M. J. (2010). A dynamic programming heuristic for the vehicle routing problem with time windows and European Community social legislation. *Transportation Science*, 44(4), 442–454. doi:10.1287/trsc.1100.0331
- Kool, W., et al. (2023). The EURO Meets NeurIPS 2022 vehicle routing competition. *Proceedings of Machine Learning Research*, 220, 35–49.
- Li, H., and Lim, A. (2003). A metaheuristic for the pickup and delivery problem with time windows. *International Journal on Artificial Intelligence Tools*, 12(2), 173–186.
- Masson, R., Lehuédé, F., and Péton, O. (2013). An adaptive large neighborhood search for the pickup and delivery problem with transfers. *Transportation Science*, 47(3), 344–355.
- Nagata, Y., Bräysy, O., and Dullaert, W. (2010). A penalty-based edge assembly memetic algorithm for the vehicle routing problem with time windows. *Computers & Operations Research*, 37(4), 724–737.
- Pessoa, A., Sadykov, R., Uchoa, E., and Vanderbeck, F. (2020). A generic exact solver for vehicle routing and related problems. *Mathematical Programming*, 183, 483–523.
- Pillac, V., Gendreau, M., Guéret, C., and Medaglia, A. L. (2013). A review of dynamic vehicle routing problems. *European Journal of Operational Research*, 225(1), 1–11.
- Pisinger, D., and Ropke, S. (2007). A general heuristic for vehicle routing problems. *Computers & Operations Research*, 34(8), 2403–2435.
- Ropke, S., and Pisinger, D. (2006). An adaptive large neighborhood search heuristic for the pickup and delivery problem with time windows. *Transportation Science*, 40(4), 455–472.
- Savelsbergh, M. W. P. (1992). The vehicle routing problem with time windows: minimizing route duration. *ORSA Journal on Computing*, 4(2), 146–154.
- Savelsbergh, M. W. P., and Sol, M. (1995). The general pickup and delivery problem. *Transportation Science*, 29(1), 17–29.
- Schrimpf, G., Schneider, J., Stamm-Wilbrandt, H., and Dueck, G. (2000). Record breaking optimization results using the ruin and recreate principle. *Journal of Computational Physics*, 159(2), 139–171.
- Shaw, P. (1998). Using constraint programming and local search methods to solve vehicle routing problems. *Principles and Practice of Constraint Programming (CP-98)*, LNCS 1520, 417–431.
- Solomon, M. M. (1987). Algorithms for the vehicle routing and scheduling problems with time window constraints. *Operations Research*, 35(2), 254–265.
- Toth, P., and Vigo, D. (2003). The granular tabu search and its application to the vehicle-routing problem. *INFORMS Journal on Computing*, 15(4), 333–346.
- Uchoa, E., Pecin, D., Pessoa, A., Poggi, M., Vidal, T., and Subramanian, A. (2017). New benchmark instances for the capacitated vehicle routing problem. *European Journal of Operational Research*, 257(3), 845–858.
- Vidal, T. (2022). Hybrid genetic search for the CVRP: open-source implementation and SWAP\* neighborhood. *Computers & Operations Research*, 140, 105643. doi:10.1016/j.cor.2021.105643
- Vidal, T., Crainic, T. G., Gendreau, M., Lahrichi, N., and Rei, W. (2012). A hybrid genetic algorithm for multidepot and periodic vehicle routing problems. *Operations Research*, 60(3), 611–624.
- Vidal, T., Crainic, T. G., Gendreau, M., and Prins, C. (2013a). Heuristics for multi-attribute vehicle routing problems: a survey and synthesis. *European Journal of Operational Research*, 231(1), 1–21.
- Vidal, T., Crainic, T. G., Gendreau, M., and Prins, C. (2013b). A hybrid genetic algorithm with adaptive diversity management for a large class of vehicle routing problems with time-windows. *Computers & Operations Research*, 40(1), 475–489.
- Vidal, T., Crainic, T. G., Gendreau, M., and Prins, C. (2014). A unified solution framework for multi-attribute vehicle routing problems. *European Journal of Operational Research*, 234(3), 658–673.
- Wouda, N. A., Lan, L., and Kool, W. (2024). PyVRP: a high-performance VRP solver package. *INFORMS Journal on Computing*, 36(4), 943–955. doi:10.1287/ijoc.2023.0055
