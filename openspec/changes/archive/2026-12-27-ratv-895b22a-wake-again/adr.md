# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: uc-intg-appletv maintainers
- Change: ratv-895b22a-wake-again

## In-Force ADR Context Reviewed

ADR 0014 is superseded as a whole by ADR 0032. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md and
  docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - the extra Wake is generic and is in
  ratv; the driver adds no retry of its own.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md and
  docs/adr/0008-a-panic-restarts-only-its-device.md - the task that presses Wake again is a
  task of ratv, not of the actor; it ends when the actor drops its handle.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - the
  disconnect in standby ends the extra presses.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - the answer to `on` comes
  when the actor has queued the command, before the Wake; the extra presses do not change it.
- docs/adr/0013-siri-uses-companion-mrp-is-a-fallback.md - the wake of a voice session is the
  Companion `turn_on`.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - the media player stays `OFF`
  until the Apple TV reports another power state.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the case was
  seen on the device: two sim runs of the driver and the runs of ratv (design.md, Context).
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no hot path changes: one constant.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.
