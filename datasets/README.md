# Dataset inventory

All files are under this laboratory; originals are unchanged. Hashes are in
`manifest.json`, case paths/counts are in `catalog.json`. These are inputs, not
proof that the engine wins, serves all work, or is ready for live dispatch.

| Family | Size / meaning | Provenance and limits |
|---|---|---|
| Solomon C101/R101 |100 jobs| Academic CVRPTW. Abstract distance units mapped to1000m and original time units to60s. Not real road observations. |
| Homberger C1/R1 |1000 jobs,250 available vehicles| Academic larger CVRPTW with the same declared unit mapping. |
| Li-Lim |100/1000 customers as paired requests| Academic pickup-delivery time-window inputs. Static delivery-only competitor adapters reject them. |
| Loggi |400/1000 deliveries| Public DIMACS/CVRPLIB real symmetrized roadway distances in original10m units, converted to metres. Travel durations synthetic12m/s, broad windows and an additional common route-duration bound. |
| Ghent1 / first5000-node prefix |10000/5000 deliveries,500/250 available vehicles| Public EUC_2D benchmark drawn from Belgian delivery-density geography. Nearest-integer original edge units, whose physical metre mapping is unverified. Canonical1unit=1m is an explicit convenience; not10k-stop real road routing. Prefix is a derived instance, not the published full benchmark. |
| v1 synthetic stress |10000 deliveries,10000 available vehicles| Invented geometric scalability test. Available fleet is not the number of vehicles actually used. |
| Synthetic city delivery/bus |5000/10000 stop activities;160/500/1000/10000 available vehicles| Invented20-zone, wave-based demand. Multiple windows/alternative places, multidimensional loads, fuel, passenger policies, eligibility, ride limits and traffic/rain bands. Known complete feasible witnesses are retained but never injected as solver starts. |

Public acquisition provenance and URLs remain in
`originals/public/manifest.json`.

The six city witnesses are useful coverage upper bounds: when the solver leaves
requests out, it has not proved infeasibility because a complete witness exists.
Fuel tanks and condition factors deliberately stress constraints; they have
not been calibrated as a physical bus model or a measured weather/traffic model.

Rebuild city scenarios with `benchmarks/generate_city.py`. This writes new files
to `datasets/generated` and leaves retained originals/canonical comparisons
unchanged. Register a new case in `catalog.json` explicitly before scoring it.
