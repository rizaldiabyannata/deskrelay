import unittest
from unittest.mock import patch

import load


def stat(user, idle, iowait=0):
    return f"cpu  {user} 0 0 {idle} {iowait} 0 0 0 0 0\ncpu0 1 2 3\n"


class Load(unittest.TestCase):
    def test_percent_counts_iowait_as_idle(self):
        a, b = load.cpu_times(stat(100, 100)), load.cpu_times(stat(150, 130, 20))
        self.assertEqual(load.percent(a, b), 50.0)
        self.assertEqual(load.percent(a, a), 0.0)

    def test_summary_median_and_nearest_rank_p95(self):
        self.assertEqual(load.summary([]), (None, None))
        self.assertEqual(load.summary([5]), (5, 5))
        self.assertEqual(load.summary([1, 2, 3, 4]), (2.5, 4))
        self.assertEqual(load.summary(list(range(1, 101))), (50.5, 95))

    @patch("load.gpu", return_value=None)
    def test_measure_reports_numbers_only(self, _):
        reads = iter([stat(0, 0), stat(25, 75), stat(100, 100)])
        out = load.measure("lokal", 2, read=lambda: next(reads), sleep=lambda s: None)
        self.assertEqual(out, {"label": "lokal", "n": 2, "interval_s": 1.0, "cpu_p50": 50.0,
                               "cpu_p95": 75.0, "gpu_p50": None, "gpu_p95": None})


if __name__ == "__main__":
    unittest.main()
