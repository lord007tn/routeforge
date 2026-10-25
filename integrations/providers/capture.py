"""Capture provider responses once; compilation, verification and dispatch stay separate.

Google defaults to an offline request plan. Execution additionally requires
--execute --allow-billable and GOOGLE_MAPS_API_KEY in the environment.
Weather acquisition uses Open-Meteo's non-commercial endpoint. No polling,
implicit retries, credential files or background services are started.
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import subprocess
import time
import urllib.parse
import urllib.request

MASK = ["originIndex", "destinationIndex", "status", "condition",
        "distanceMeters", "duration", "fallbackInfo"]
GOOGLE = "https://routes.googleapis.com/distanceMatrix/v2:computeRouteMatrix"
MAX_BYTES = 64 * 1024 * 1024


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        # A redirected response cannot establish the named provider's identity;
        # in particular, never forward a Google API-key header to another host.
        raise ValueError("provider redirects are not accepted")


def encoded(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def request_plan(registry, preference, departure_ms, max_requests):
    ids, coordinates = registry["location_ids"], registry["coordinates"]
    if not ids or len(ids) > 1000 or len(ids) != len(coordinates):
        raise ValueError("1..1000 ordered locations and matching coordinates required")
    if any(not isinstance(x, str) or not x for x in ids) or len(set(ids)) != len(ids):
        raise ValueError("location IDs must be nonempty unique strings")
    for point in coordinates:
        if len(point) != 2 or any(type(x) not in (int, float) or not math.isfinite(x) for x in point):
            raise ValueError("coordinates must be finite [latitude, longitude] pairs")
        if abs(point[0]) > 90 or abs(point[1]) > 180:
            raise ValueError("latitude/longitude outside range")
    if preference not in ("TRAFFIC_UNAWARE", "TRAFFIC_AWARE", "TRAFFIC_AWARE_OPTIMAL"):
        raise ValueError("unsupported routing preference")
    width = 10 if preference == "TRAFFIC_AWARE_OPTIMAL" else 25
    chunks = [list(range(i, min(i + width, len(ids)))) for i in range(0, len(ids), width)]
    if max_requests < 1 or len(chunks) ** 2 > max_requests:
        raise ValueError("request count exceeds explicit max_requests")
    departure = dt.datetime.fromtimestamp(departure_ms / 1000, dt.timezone.utc).isoformat().replace("+00:00", "Z")

    def waypoint(i):
        lat, lon = coordinates[i]
        return {"waypoint": {"location": {"latLng": {"latitude": lat, "longitude": lon}}}}

    batches = []
    for origins in chunks:
        for destinations in chunks:
            body = {"origins": [waypoint(i) for i in origins],
                    "destinations": [waypoint(i) for i in destinations],
                    "travelMode": "DRIVE", "routingPreference": preference}
            if preference != "TRAFFIC_UNAWARE":
                body["departureTime"] = departure
            batches.append({"origins": origins, "destinations": destinations, "body": body})
    return {"endpoint": GOOGLE, "field_mask": MASK, "location_count": len(ids),
            "location_registry_sha256": sha(encoded(ids)), "elements": len(ids) ** 2,
            "departure_time_unix_ms": departure_ms, "batches": batches}


def fetch(url, body=None, headers=None):
    req = urllib.request.Request(url, data=None if body is None else encoded(body), headers=headers or {})
    with urllib.request.build_opener(NoRedirect).open(req, timeout=30) as response:
        raw = response.read(MAX_BYTES + 1)
    if len(raw) > MAX_BYTES:
        raise ValueError("provider response exceeds 64 MiB")
    raw.decode("utf-8")  # Reject invalid transport encoding before retaining JSON.
    return raw


def capture_google(plan, preference, validity_ms, key, get=fetch, clock=lambda: int(time.time() * 1000), retain=None):
    captured = clock()
    departure = plan["departure_time_unix_ms"]
    if not 0 < validity_ms <= 3_600_000 or departure < captured:
        raise ValueError("future departure and explicit validity of 1..3600000 ms required")
    metadata = {"provider": "google_routes_v2_compute_route_matrix", "snapshot_id": "",
                "captured_at_unix_ms": captured, "valid_from_unix_ms": captured,
                "valid_until_unix_ms": departure + validity_ms,
                "location_registry_sha256": plan["location_registry_sha256"],
                "semantics": "baseline" if preference == "TRAFFIC_UNAWARE" else "traffic_inclusive",
                "units": "metres_seconds"}
    batches, total = [], 0
    for batch in plan["batches"]:
        if clock() > departure:
            raise ValueError("capture crossed departure instant; discard incomplete snapshot")
        raw = get(GOOGLE, batch["body"], {"Content-Type": "application/json",
                  "X-Goog-Api-Key": key, "X-Goog-FieldMask": ",".join(MASK)})
        if retain is not None:
            retain(len(batches), raw)
        if clock() > departure:
            raise ValueError("capture crossed departure instant; raw batch retained")
        total += len(raw)
        if total > MAX_BYTES:
            raise ValueError("aggregate provider responses exceed 64 MiB")
        batches.append({"origins": batch["origins"], "destinations": batch["destinations"],
                        "raw_response": raw.decode("utf-8"), "raw_sha256": sha(raw),
                        "routing_preference": preference, "travel_mode": "DRIVE",
                        "departure_time_unix_ms": departure, "field_mask": MASK})
    metadata["snapshot_id"] = sha(encoded([b["raw_sha256"] for b in batches]))
    for batch in batches:
        batch["metadata"] = metadata
    return {"location_count": plan["location_count"], "metadata": metadata, "batches": batches}


def save(path, data):
    # Exclusive output preserves earlier receipts, including a failed capture.
    with path.open("xb") as f:
        f.write(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    google = commands.add_parser("google")
    google.add_argument("registry", type=Path)
    google.add_argument("output", type=Path)
    google.add_argument("--departure-ms", type=int, required=True)
    google.add_argument("--validity-ms", type=int, required=True, help="Host-declared forecast validity, not provider assurance")
    google.add_argument("--preference", choices=["TRAFFIC_UNAWARE", "TRAFFIC_AWARE", "TRAFFIC_AWARE_OPTIMAL"], default="TRAFFIC_AWARE_OPTIMAL")
    google.add_argument("--max-requests", type=int, default=64)
    google.add_argument("--execute", action="store_true")
    google.add_argument("--allow-billable", action="store_true")
    google.add_argument("--decoder", type=Path, help="Built routeforge-live-ingest executable; required for execution")
    weather = commands.add_parser("weather")
    weather.add_argument("output", type=Path)
    weather.add_argument("--latitude", type=float, required=True)
    weather.add_argument("--longitude", type=float, required=True)
    weather.add_argument("--origin-epoch-s", type=float, required=True)
    weather.add_argument("--rain-slowdown-per-mm", type=float, required=True)
    weather.add_argument("--wind-limit-mps", type=float, required=True)
    weather.add_argument("--fuel-multiplier", type=float, default=1.)
    weather.add_argument("--arc", type=int, nargs=2, required=True, help="Directed corridor to which the host applies this station forecast")
    args = parser.parse_args()
    if args.command == "google":
        plan = request_plan(json.loads(args.registry.read_text(encoding="utf-8")), args.preference, args.departure_ms, args.max_requests)
        if args.execute and (not args.allow_billable or not args.decoder or not os.environ.get("GOOGLE_MAPS_API_KEY")):
            parser.error("execution requires --allow-billable, --decoder and GOOGLE_MAPS_API_KEY")
        args.output.mkdir(parents=True, exist_ok=False)
        save(args.output / "request-plan.json", encoded(plan))
        if not args.execute:
            return
        saved = capture_google(plan, args.preference, args.validity_ms, os.environ["GOOGLE_MAPS_API_KEY"],
            retain=lambda index, raw: save(args.output / f"batch-{index:04d}.json", raw))
        save(args.output / "saved-google.json", encoded(saved))
        limits = {"max_dense_pairs": 1_000_000, "max_snapshot_age_ms": 300_000, "max_observation_age_ms": 30_000}
        result = subprocess.run([str(args.decoder.resolve()), "decode-google"],
                                input=encoded({"saved": saved, "limits": limits}), capture_output=True, timeout=60)
        save(args.output / "decode-stderr.txt", result.stderr)
        if result.returncode:
            raise ValueError("saved capture rejected by decoder; raw evidence retained")
        save(args.output / "snapshot.json", result.stdout)
    else:
        if not math.isfinite(args.latitude) or not math.isfinite(args.longitude) or abs(args.latitude) > 90 or abs(args.longitude) > 180:
            parser.error("latitude/longitude outside range")
        args.output.mkdir(parents=True, exist_ok=False)
        query = urllib.parse.urlencode({"latitude": args.latitude, "longitude": args.longitude,
            "hourly": "precipitation,wind_speed_10m", "timezone": "GMT", "wind_speed_unit": "ms", "forecast_days": 2})
        captured = int(time.time() * 1000)
        raw = fetch("https://api.open-meteo.com/v1/forecast?" + query)
        save(args.output / "weather-response.json", raw)
        script = Path(__file__).resolve().parents[2] / "engines/routeforge-v3/tools/import_weather.py"
        spec = importlib.util.spec_from_file_location("import_weather", script)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        converted = module.convert(json.loads(raw), args.origin_epoch_s, args.rain_slowdown_per_mm,
                                   args.wind_limit_mps, args.fuel_multiplier, args.arc)
        save(args.output / "conditions.json", encoded(converted))
        save(args.output / "receipt.json", encoded({"provider": "open-meteo", "captured_at_unix_ms": captured,
            "raw_sha256": sha(raw), "latitude": args.latitude, "longitude": args.longitude,
            "arc": args.arc, "attribution": "Weather data by Open-Meteo (CC BY 4.0)"}))


if __name__ == "__main__":
    main()
