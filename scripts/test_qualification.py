"""Offline regression checks, no display, native engine or FFmpeg required."""
import unittest
from array import array
from patterns import chart, WIDTH, HEIGHT
from timing import analyze, percentiles


class QualificationTests(unittest.TestCase):
    def test_limited_endpoints(self):
        _, _, pixels = chart("steps10", 10, False, False, 1)
        y = array("H", pixels[:WIDTH*HEIGHT*2])
        self.assertEqual((min(y), max(y)), (60, 944))
        gradient = y[WIDTH*HEIGHT//2:WIDTH*HEIGHT//2 + WIDTH]
        self.assertEqual(set(gradient), set(range(64, 941)))

    def test_missing_intervals_are_not_zero_latency(self):
        self.assertEqual(percentiles([0, -1, float("nan")]), [None]*3)
        self.assertEqual(percentiles(range(1, 101)), [50, 95, 99])

    def test_out_of_order_events_and_drops(self):
        rows = [dict(ProcessID="3", SwapChainAddress="chain", TimeInSeconds=i/10,
                     Dropped=str(int(i in (0, 10))), PresentMode="flip", msUntilDisplayed="5",
                     msBetweenDisplayChange="100", msUntilRenderComplete="2", msBetweenPresents="100")
                for i in range(31)]
        report = analyze("demo", rows[::-1], 10)
        self.assertEqual(report["all_dropped"], 2)
        self.assertEqual(report["middle_dropped"], 1)
        self.assertEqual(report["display_intervals"], report["middle"]-1)
        self.assertEqual(report["long_display_gaps"], 0)
        rows[1]["SwapChainAddress"] = "other"
        with self.assertRaises(ValueError):
            analyze("demo", rows, 10)


if __name__ == "__main__":
    unittest.main()
