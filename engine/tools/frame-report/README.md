# Compare frame timing windows

Run with Python 3.9 or newer. Give the log, a start (inclusive), an end
(exclusive) and a new output stem. Use the same scene and settings for each run.

    python frame_report.py run.log 2026-01-01T09:00:00-03:00 2026-01-01T12:02:00Z sample
    python -m unittest

This example selects two minutes starting at noon UTC. Both boundaries and
the presentation summary timestamps must include `Z` or a numeric offset
such as `+05:30`. Fractions of a second may contain up to six digits. The
tool compares instants in UTC and writes UTC timestamps ending in `Z`.
It rejects missing offsets, invalid timestamps and empty or reversed intervals.

The CSV keeps individual reports, selected by the timestamp of the presentation
summary. The JSON gives FPS from frame-weighted milliseconds, the median of
window P95 values and the largest reported interval. A full-run P95 cannot be
reconstructed from window percentiles. Boundaries select whole reports.

Optional GPU columns need SUSPECT_CARD_TIMES=1 and a matching frame count.
The logger lists only the heaviest zones. A missing zone stays unknown and
coverage counts reports containing each metric. Queue waits may overlap.

Add `--fg-state` to check whether frame generation used the multiplier you
selected. The JSON then includes `fg_states`, grouped by backend, requested
and effective multiplier, and status. Each group counts log samples and
gives the range of `presented_per_real` reported by the engine. For example,
a request for 6× can report 5× throughout a run.

Each sample uses its own timestamp in the same half-open interval. An empty
list means no matching telemetry. Sample counts do not measure time or frames.
Use a separate display capture for displayed FPS. The CSV stays unchanged.
