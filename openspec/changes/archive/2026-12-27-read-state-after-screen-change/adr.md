# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-26
- Reviewer: uc-intg-appletv maintainers
- Change: read-state-after-screen-change

## In-Force ADR Context Reviewed

No ADR in docs/adr/ is superseded as a whole. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the read is one spawned
  request of the actor, as the two reads that exist.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - `AppleTv::refresh` is a generic ratv
  call; when to ask is driver policy and stays in the driver.
- docs/adr/0005-the-actor-keeps-its-own-connect-loop.md and
  docs/adr/0018-the-reconnect-wait-is-at-most-5-s.md - a timeout of the read counts as a command
  timeout, as for the reads that exist.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - the driver asks the Apple TV and
  shows its answer, for every app. It adds no clear of its own.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the kept media
  controls and the result of the read were seen on tvOS 27.3 (design.md, Context).
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no hot path touched: one flag per
  command plan and one check per settle timer.

## Repository-Level ADRs Created

None. The change adds one more moment for a read that exists. It binds no future change beyond
the spec requirement.
