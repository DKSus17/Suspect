import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import frame_report


class FrameTests(unittest.TestCase):
    def test_weight_time_by_frames_and_keep_missing_zones_unknown(self):
        lines = [
            "2026-01-01T00:00:00Z times between presents over 10 frames: median 90, 95th percentile 120, longest 150",
            "10 fps, 100 ms/frame, 10 draws/frame; dropped per frame: 0",
            "card's time by what ran, per frame over 10 frames: graphics queue 23 ms",
            "2026-01-01T00:00:01Z times between presents over 30 frames: median 48, 95th percentile 60, longest 80",
            "20 fps, 50 ms/frame, 12 draws/frame; dropped per frame: 0",
            "card's time by what ran, per frame over 29 frames: graphics queue 40 ms",
            "2026-01-01T00:00:02Z times between presents over 2 frames: median 1, 95th percentile 2, longest 2",
        ]
        result = frame_report.summarize(list(frame_report.windows(lines)))
        self.assertEqual(result["frames"], 40)
        self.assertEqual(result["fps"], 16)
        self.assertEqual(result["median_window_p95"], 90)
        self.assertEqual(result["worst"], 150)
        self.assertEqual(result["gpu"], 23)
        self.assertEqual(result["coverage"]["gpu"], 1)
        self.assertIsNone(result["bvh"])
        self.assertEqual(result["dropped"], 0)

    def test_color_missing_and_mismatched_windows(self):
        header = "times between presents over 3 frames: median 22, 95th percentile 23, longest 24"
        lines = [
            "\x1b[2m2026-01-01T00:00:01Z\x1b[0m " + header,
            "40 fps, 25 ms/frame, 100 draws/frame; dropped per frame: 1",
            "card's time by what ran, per frame over 2 frames: graphics queue 21 ms",
            "2026-01-01T00:00:02Z " + header,
            "2026-01-01T00:00:03Z times between presents over 0 frames:",
        ]
        rows = list(frame_report.windows(lines))
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0]["utc"], "2026-01-01T00:00:01Z")
        self.assertIsNone(frame_report.summarize(rows)["gpu"])
        with self.assertRaises(ValueError):
            frame_report.summarize([])

    def test_offsets_midnight_fraction_and_exclusive_end(self):
        lines = []
        for stamp in [
            "2025-12-31T23:59:59.999999Z",
            "2025-12-31T21:00:00-03:00",
            "2026-01-01T05:30:00.249999+05:30",
            "2026-01-01T00:00:00.250Z",
        ]:
            lines.extend([
                stamp + " times between presents over 2 frames: median 1, 95th percentile 2, longest 2",
                "20 fps, 50 ms/frame, 12 draws/frame; dropped per frame: 0",
            ])
        start = frame_report.timestamp("2026-01-01T01:00:00+01:00")
        end = frame_report.timestamp("2025-12-31T21:00:00.25-03:00")
        rows = list(frame_report.windows(lines, start, end))
        self.assertEqual([r["utc"] for r in rows], [
            "2026-01-01T00:00:00Z", "2026-01-01T00:00:00.249999Z",
        ])
        self.assertEqual(frame_report.summarize(rows)["end"], rows[-1]["utc"])

    def test_reject_bad_log_timestamp(self):
        for stamp in ["2026-01-01T00:00:00", "bad", "2026-01-01T00:00:00+03:60"]:
            line = stamp + " times between presents over 2 frames: median 1, 95th percentile 2, longest 2"
            with self.subTest(stamp=stamp), self.assertRaisesRegex(ValueError, "line 1"):
                list(frame_report.windows([line]))

    def test_fg_state_is_opt_in_and_uses_its_own_half_open_window(self):
        start = "2026-01-01T00:00:00Z"
        end = "2026-01-01T00:00:02Z"
        state = ("fg_state backend=streamline req_mult=6 eff_mult=5 presented_per_real=5.00 "
                 "status=ok vram_est_mib=222 tag_drops=1 watchdog_rearms=0")
        lines = [
            "2025-12-31T23:59:59Z " + state,
            "2025-12-31T21:00:00-03:00 INFO suspect_gpu::slfg: \x1b[32m" + state + "\x1b[0m",
            start + " times between presents over 10 frames: median 33, 95th percentile 37, longest 39",
            start + " " + state.replace("5.00", "4.95"),
            "30 fps, 33.3 ms/frame, 100 draws/frame; dropped per frame: 0",
            "2026-01-01T00:00:01Z " + state.replace("eff_mult=5", "eff_mult=4").replace("5.00", "4.00"),
            end + " " + state,
        ]
        with tempfile.TemporaryDirectory() as folder:
            log = Path(folder) / "run.log"
            log.write_text("\n".join(lines), encoding="utf-8")

            def run(name, *flags):
                out = Path(folder) / name
                result = subprocess.run(
                    [sys.executable, frame_report.__file__, log, start, end, out, *flags],
                    check=True, capture_output=True,
                )
                self.assertEqual(json.loads(result.stdout), json.loads(out.with_suffix(".json").read_bytes()))
                return json.loads(result.stdout), out.with_suffix(".csv").read_bytes()

            plain, csv = run("plain")
            report, with_fg = run("with-fg", "--fg-state")
            self.assertEqual(csv, with_fg)
            states = report.pop("fg_states")
            self.assertEqual(report, plain)
            self.assertNotIn("fg_states", plain)
            self.assertEqual(len(states), 2)
            self.assertEqual(states[0], dict(
                backend="streamline", req_mult=6, eff_mult=5, status="ok",
                samples=2, presented_per_real_min=4.95, presented_per_real_max=5.0,
            ))
            self.assertEqual((states[1]["eff_mult"], states[1]["samples"]), (4, 1))
            log.write_text("\n".join(line for line in lines if "fg_state" not in line), encoding="utf-8")
            self.assertEqual(run("absent", "--fg-state")[0]["fg_states"], [])

    def test_fg_state_keeps_status_and_backend_separate(self):
        row = ("2026-01-01T00:00:00Z fg_state backend=ngx req_mult=3 eff_mult=1 "
               "presented_per_real=1.00 status=off vram_est_mib=0 double_dispatches=0")
        states = {}
        list(frame_report.windows([
            row, row.replace("ngx", "fsr"), row.replace("off", "no_reflex_frame"),
            "2026-01-01T00:00:00Z fg_state backend=ngx req_mult=3",
        ], fg_states=states))
        self.assertEqual(len(states), 3)
        self.assertTrue(all(group["samples"] == 1 for group in states.values()))

    def test_fg_state_distinguishes_identical_output_with_different_requests(self):
        # At 160 Hz auto pacing can present 5x for either a 5x or a 6x request.
        row = ("2026-01-01T00:00:00Z fg_state backend=streamline req_mult=5 eff_mult=5 "
               "presented_per_real=5.00 status=ok")
        capped = row.replace("req_mult=5", "req_mult=6")
        states = {}
        list(frame_report.windows([row, capped, capped], fg_states=states))
        self.assertCountEqual(
            [(s["req_mult"], s["eff_mult"], s["samples"]) for s in states.values()],
            [(5, 5, 1), (6, 5, 2)],
        )

    def test_cli_rejects_invalid_intervals_before_writing(self):
        start = "2026-01-01T00:00:00Z"
        with tempfile.TemporaryDirectory() as folder:
            log = Path(folder) / "run.log"
            log.write_text("", encoding="utf-8")
            for end, message in [
                ("2026-01-01T01:00:00", "timestamp"),
                ("2026-02-30T01:00:00Z", "timestamp"),
                ("2026-01-01T01:00:00+01:00", "earlier"),
                ("2026-01-01T01:00:00+02:00", "earlier"),
            ]:
                with self.subTest(end=end):
                    result = subprocess.run(
                        [sys.executable, frame_report.__file__, log, start, end, Path(folder) / "out"],
                        capture_output=True, text=True,
                    )
                    self.assertEqual(result.returncode, 2)
                    self.assertIn(message, result.stderr)
            self.assertEqual(list(Path(folder).iterdir()), [log])


if __name__ == "__main__":
    unittest.main()
