# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-26
- Reviewer: uc-intg-appletv maintainers
- Change: ratv-26a3ee7-captions-and-app-check

## In-Force ADR Context Reviewed

No ADR in docs/adr/ is superseded as a whole. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the simple command list
  and the command names go through the library as before.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - the toggle and the app details are
  generic ratv calls; the check of the app list is driver policy and stays in the driver.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - both new errors come after
  the answer and are only logged.
- docs/adr/0012-press-and-hold-is-off-by-default.md and
  docs/adr/0030-press-and-hold-of-the-media-player-uses-the-same-switch.md - a held
  `CAPTIONS_TOGGLE` runs once; no new hold kind.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - the driver keeps no caption state
  of its own (design.md, Decision 2).
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the launch
  answer for a missing app and the captions toggle were seen by ratv on tvOS 27.3; the driver has
  no code for the older captions form.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no hot path touched: one `Call` kind
  without data, and one scan of the app list in `play_media`.
- docs/adr/0028-a-command-without-an-apple-tv-command-answers-ok.md - not changed.

## Repository-Level ADRs Created

None. The change adds one command and one check next to an existing one. It binds no future
change beyond the spec requirements.
