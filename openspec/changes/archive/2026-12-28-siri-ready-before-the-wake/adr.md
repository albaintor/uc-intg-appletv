# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: siri-ready-before-the-wake

## In-Force ADR Context Reviewed

ADR 0014 is superseded as a whole by ADR 0032. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the voice session, its
  time limit and its audio queue are the library's; the driver reads the time limit from it.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md and
  docs/adr/0008-a-panic-restarts-only-its-device.md - the session future stays a future of the
  actor; the kept audio is in the queue that this future owns.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - the pace of the Siri audio is in
  ratv and stays there; this change asks ratv for nothing.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - the session
  starts Siri after the connect, as today.
- docs/adr/0013-siri-uses-companion-mrp-is-a-fallback.md - the asleep error and the wake are
  Companion only; a session over MRP does not change.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the lost speech
  was seen on the real Remote. What Siri does with speech that it gets late is not known; the
  device runs of phase 4 show it.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no hot path with an allocation test
  changes. The kept audio adds no copy: the queue holds the chunks of the library.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.
