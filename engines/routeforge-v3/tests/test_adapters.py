"""Adapter contract tests. Run: python3 -m unittest discover -s tests -p 'test_*.py'."""
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from import_weather import convert as convert_weather


def forecast():
    return {
        "utc_offset_seconds": 0,
        "hourly_units": {"precipitation": "mm", "wind_speed_10m": "km/h"},
        "hourly": {
            "time": ["2026-10-15T00:00", "2026-10-15T01:00", "2026-10-15T02:00"],
            "precipitation": [999.0, 2.0, 0.0],
            "wind_speed_10m": [0.0, 36.0, 72.0],
        },
    }


ORIGIN = 1792022400.0  # 2026-10-15 00:00:00 UTC


def weather(snapshot=None, **kwargs):
    return convert_weather(
        forecast() if snapshot is None else snapshot,
        kwargs.pop("origin_epoch_s", ORIGIN),
        kwargs.pop("rain_slowdown_per_mm", 0.1),
        kwargs.pop("wind_limit_mps", 15.0),
        kwargs.pop("fuel_multiplier", 1.05),
        **kwargs,
    )


class WeatherAdapter(unittest.TestCase):
    def test_precipitation_uses_the_end_timestamp_and_wind_converts_units(self):
        result = weather()
        first, second = result["conditions"]
        self.assertEqual((first["start_s"], first["end_s"]), (0.0, 3600.0))
        self.assertAlmostEqual(first["duration_multiplier"], 1.2)
        self.assertFalse(first["closed"])
        self.assertEqual(second["duration_multiplier"], 1.0)
        self.assertTrue(second["closed"])
        self.assertEqual(result["provenance"]["valid_until_s"], 7200.0)

    def test_metres_per_second_and_numeric_timestamps(self):
        f = forecast()
        f["hourly_units"]["wind_speed_10m"] = "m/s"
        f["hourly"]["wind_speed_10m"] = [0.0, 10.0, 20.0]
        f["hourly"]["time"] = [ORIGIN, ORIGIN + 3600, ORIGIN + 7200]
        self.assertEqual(weather(f)["conditions"], weather()["conditions"])

    def test_missing_values_are_rejected(self):
        for field, index in [("precipitation", 1), ("wind_speed_10m", 0), ("wind_speed_10m", 2)]:
            with self.subTest(field=field, index=index):
                f = forecast()
                f["hourly"][field][index] = None
                with self.assertRaises(ValueError):
                    weather(f)

    def test_non_utc_and_unknown_units_are_rejected(self):
        for updates in [{"utc_offset_seconds": 3600}, {"hourly_units": {"precipitation": "inch", "wind_speed_10m": "km/h"}}]:
            f = forecast()
            f.update(updates)
            with self.assertRaises(ValueError):
                weather(f)

    def test_missing_or_out_of_order_hours_are_rejected(self):
        for times in [[ORIGIN, ORIGIN + 7200, ORIGIN + 10800], [ORIGIN, ORIGIN, ORIGIN + 3600]]:
            f = forecast()
            f["hourly"]["time"] = times
            with self.assertRaises(ValueError):
                weather(f)

    def test_invalid_values_are_rejected_even_if_the_other_endpoint_is_valid(self):
        for value in [-1.0, math.inf, math.nan]:
            f = forecast()
            f["hourly"]["wind_speed_10m"][0] = value
            with self.assertRaises(ValueError):
                weather(f)

    def test_policy_and_timestamp_must_be_finite(self):
        for kwargs in [{"origin_epoch_s": math.nan}, {"rain_slowdown_per_mm": -1.0}, {"wind_limit_mps": 0.0}, {"fuel_multiplier": 0.9}]:
            with self.assertRaises(ValueError):
                weather(**kwargs)
        f = forecast()
        f["hourly"]["time"][1] = math.inf
        with self.assertRaises(ValueError):
            weather(f)

    def test_arc_policy_and_clipping_before_origin(self):
        result = weather(arc=[2, 3], origin_epoch_s=ORIGIN + 1800)
        self.assertEqual(result["conditions"][0]["arc"], [2, 3])
        self.assertEqual(result["conditions"][0]["start_s"], 0.0)
        self.assertEqual(result["conditions"][0]["end_s"], 1800.0)
        with self.assertRaises(ValueError):
            weather(arc=[-1, 3])


if __name__ == "__main__":
    unittest.main()
