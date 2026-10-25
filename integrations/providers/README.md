# Provider acquisition

`capture.py` adds one-shot HTTP acquisition alongside the strict saved-snapshot
ingestion crate. It retains original bytes, hashes and capture times. It never
dispatches a route or starts a refresh service. Use a new output directory for
each capture; outputs must stay outside Git.

## Google Routes traffic

The ordered registry is `{"location_ids":["depot","stop"],
"coordinates":[[24.7,46.6],[24.71,46.61]]}`. Coordinates are latitude/longitude.
IDs and order must match the canonical problem. Planning requests is offline:

```sh
python integrations/providers/capture.py google registry.json /tmp/google-plan \
  --departure-ms FUTURE_UNIX_MILLISECONDS --validity-ms 300000
```

Execution requires `--execute --allow-billable --decoder /path/to/routeforge-live-ingest`
and an environment-supplied `GOOGLE_MAPS_API_KEY`. Do not put keys in command
arguments, registry files or receipts. No billable requests were made for this
release. The capture tool cannot establish an account's price or entitlement.

The tool batches the full directed matrix (including diagonals) into at most
100 elements for `TRAFFIC_AWARE_OPTIMAL`, 625 otherwise, with explicit request-count,
1,000-location and 64 MiB aggregate ceilings. It requests status, indices and
fallback evidence, retains raw responses unchanged, and runs `decode-google`
before producing `snapshot.json`. Missing fields, fallback calculations and
partial/error responses remain failures. No missing index is guessed to be zero.
The same departure instant is used across all batches; capture aborts if it
passes that instant. Use smaller registries when latency exceeds the horizon.

`--validity-ms` is the host's forecast validity assertion, not a Google guarantee.
A snapshot is frozen at one departure time. Reacquire and replan when conditions
change; do not overlay traffic multipliers on traffic-inclusive durations.
The existing [ingestion boundary](../live-ingest/README.md) checks freshness,
full-shift coverage and source/vehicle revision bindings before session use.
Traffic data does not by itself identify the legal status of individual roads.

Primary API contract: [matrix requests and limits](https://developers.google.com/maps/documentation/routes/compute_route_matrix),
[response/status/fallback fields](https://developers.google.com/maps/documentation/routes/reference/rest/v2/TopLevel/computeRouteMatrix).

## Dynamic weather

For non-commercial research, the Open-Meteo endpoint needs no API key:

```sh
python integrations/providers/capture.py weather /tmp/weather-capture \
  --latitude 24.7 --longitude 46.6 --origin-epoch-s UNIX_SECONDS \
  --rain-slowdown-per-mm 0.1 --wind-limit-mps 15 --arc 0 1
```

The response, capture receipt and converted conditions are retained. A specific
directed arc is mandatory: one station forecast cannot establish weather over
an entire fleet. The existing importer handles precipitation as the preceding
hour's total and rejects missing values. Coefficients and closure thresholds
are explicit host policy, not calibrated safety predictions. Check the output's
time/spatial coverage before adding it to a revised problem. A later capture
replaces the relevant earlier forecast; it must not stack the same effects twice.

[Open-Meteo](https://open-meteo.com/en/docs) documents variables and units.
Its [terms](https://open-meteo.com/en/terms) limit the free endpoint to
non-commercial use; production commercial use needs an appropriate service.
Weather attribution is retained in the receipt. This tool does not purchase one.

## Incidents and input updates

The host submits a complete revised `ReplanRequest`: updated directed conditions
for road closures/reopening, job places/windows, vehicle capacity/equipment and
observed `available`, plus driver calendars and actual onboard/completed facts.
An accident is an observation, not permission to teleport cargo to another truck.
An overloaded observation rejects; an unavailable owner carrying required work
leaves a diagnostic nondispatchable result. Recovery must be physically modeled.

Authenticate sources, enforce durable event ordering and compare-and-swap
publication in the host. Capture hashes establish byte identity only. The engine
must independently verify the exact current request and result before dispatch.
