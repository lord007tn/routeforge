import importlib.util
import json
from pathlib import Path
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread

spec = importlib.util.spec_from_file_location("capture", Path(__file__).with_name("capture.py"))
capture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(capture)


class CaptureTests(unittest.TestCase):
    def registry(self, n):
        return {"location_ids": [f"node-{i}" for i in range(n)], "coordinates": [[24 + i / 10000, 46] for i in range(n)]}

    def test_batching_covers_every_directed_pair_once_within_provider_limits(self):
        for preference, limit in [("TRAFFIC_AWARE_OPTIMAL", 100), ("TRAFFIC_AWARE", 625)]:
            plan = capture.request_plan(self.registry(31), preference, 2000, 64)
            pairs = [(a, b) for batch in plan["batches"] for a in batch["origins"] for b in batch["destinations"]]
            self.assertEqual(len(pairs), 31 * 31)
            self.assertEqual(len(set(pairs)), len(pairs))
            self.assertTrue(all(len(b["origins"]) * len(b["destinations"]) <= limit for b in plan["batches"]))
            self.assertIn("status", plan["field_mask"])
            self.assertIn("fallbackInfo", plan["field_mask"])

    def test_admission_rejects_bad_coordinates_and_unbounded_request_count(self):
        for registry in [self.registry(0), self.registry(1001), {"location_ids": ["a"], "coordinates": [[91, 0]]}]:
            with self.assertRaises(ValueError):
                capture.request_plan(registry, "TRAFFIC_AWARE", 2000, 64)
        with self.assertRaises(ValueError):
            capture.request_plan(self.registry(31), "TRAFFIC_AWARE_OPTIMAL", 2000, 1)

    def test_capture_preserves_raw_bytes_maps_and_metadata_without_persisting_key(self):
        raw = b'[ {"originIndex":0,"destinationIndex":0,"status":{},"condition":"ROUTE_EXISTS","distanceMeters":0,"duration":"0s"} ]'
        calls = []

        def get(url, body, headers):
            calls.append((url, body, headers))
            return raw

        plan = capture.request_plan(self.registry(1), "TRAFFIC_AWARE_OPTIMAL", 2000, 1)
        saved = capture.capture_google(plan, "TRAFFIC_AWARE_OPTIMAL", 3000, "test-secret", get, lambda: 1000)
        self.assertEqual(saved["batches"][0]["raw_response"].encode(), raw)
        self.assertEqual(saved["batches"][0]["raw_sha256"], capture.sha(raw))
        self.assertEqual(saved["metadata"]["semantics"], "traffic_inclusive")
        self.assertNotIn("test-secret", json.dumps(saved))
        self.assertEqual(calls[0][2]["X-Goog-Api-Key"], "test-secret")

    def test_expired_departure_and_transport_errors_do_not_become_zero_travel(self):
        plan = capture.request_plan(self.registry(1), "TRAFFIC_AWARE_OPTIMAL", 2000, 1)
        with self.assertRaises(ValueError):
            capture.capture_google(plan, "TRAFFIC_AWARE_OPTIMAL", 3000, "test", clock=lambda: 2001)

        def failed(*args):
            raise OSError("provider unavailable")

        with self.assertRaises(OSError):
            capture.capture_google(plan, "TRAFFIC_AWARE_OPTIMAL", 3000, "test", failed, lambda: 1000)

    def test_partial_capture_retains_completed_transport_bytes_before_failure(self):
        plan = capture.request_plan(self.registry(11), "TRAFFIC_AWARE_OPTIMAL", 2000, 4)
        retained = []

        def get(*args):
            if retained:
                raise OSError("second batch unavailable")
            return b"[]"

        with self.assertRaises(OSError):
            capture.capture_google(plan, "TRAFFIC_AWARE_OPTIMAL", 3000, "test", get,
                                   lambda: 1000, lambda i, raw: retained.append((i, raw)))
        self.assertEqual(retained, [(0, b"[]")])

    def test_final_batch_crossing_departure_rejects_after_retaining_raw_response(self):
        plan = capture.request_plan(self.registry(1), "TRAFFIC_AWARE_OPTIMAL", 2000, 1)
        instants = iter([1000, 1000, 2001])
        retained = []
        with self.assertRaises(ValueError):
            capture.capture_google(plan, "TRAFFIC_AWARE_OPTIMAL", 3000, "test",
                lambda *args: b"[]", lambda: next(instants), lambda i, raw: retained.append(raw))
        self.assertEqual(retained, [b"[]"])

    def test_http_redirect_does_not_forward_api_key_or_fetch_another_resource(self):
        seen = []

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                seen.append(self.path)
                self.send_response(302)
                self.send_header("Location", "/other-resource")
                self.end_headers()

            def log_message(self, *args):
                pass

        with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
            thread = Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                with self.assertRaises(ValueError):
                    capture.fetch(f"http://127.0.0.1:{server.server_port}/original", headers={"X-Goog-Api-Key": "test-secret"})
            finally:
                server.shutdown()
                thread.join()
        self.assertEqual(seen, ["/original"])


if __name__ == "__main__":
    unittest.main()
