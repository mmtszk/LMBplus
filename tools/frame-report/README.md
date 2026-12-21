# Compare frame timing windows

## Check display state before a Windows benchmark

Use the optional guard with a benchmark command that waits for the measured
process to finish. For example, from this directory run

    python guard_display.py display.json -- python benchmark.py

Replace `python benchmark.py` with your own command. Use a new report path
for each run. The guard waits up to 15 seconds for both the Windows session
and console display states to stay on for three seconds. If either state is
unknown, off or dimmed at the deadline, the command does not start. This is
intended for a local desktop with an active screen.

The JSON records UTC timestamps, the performance counter in seconds, and
display states (0 off, 1 on, 2 dimmed). A change during the command sets
`display_changed` and prints a warning. The tool preserves the command's
exit code and every measured frame. Keep flagged results separate and
check window focus from the frame trace as well. The guard leaves focus
and power settings alone.

## Read a frame log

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

Optional GPU columns need LARP_CARD_TIMES=1 and a matching frame count.
The logger lists only the heaviest zones. A missing zone stays unknown and
coverage counts reports containing each metric. Queue waits may overlap.
