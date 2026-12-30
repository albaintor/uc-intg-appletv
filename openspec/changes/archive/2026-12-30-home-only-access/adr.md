# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-30
- Reviewer: uc-intg-appletv maintainers
- Change: home-only-access

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the text of the
  configure page uses `Field::label` and the mark uses `attention` of the library; no library
  change is needed.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the new arms run in the actor.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - ratv reads the mDNS values and names
  the error; the driver decides what to show and when to try again.
- docs/adr/0005-the-actor-keeps-its-own-connect-loop.md - the stop of the tries is a new arm of
  that loop.
- docs/adr/0006-companion-connects-first-and-mrp-joins-after.md - an access refusal is an error
  of an MRP connect; Companion stays. After it, the MRP join and the missing-protocol tries are
  left out until the next connect or until a Remote asks. ADR 0037 supersedes this part of ADR
  0006; the rest stays in force.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - a refusal
  starts no connect of a device that is not wanted.
- docs/adr/0008-a-panic-restarts-only-its-device.md - a panic clears the mark, as it clears the
  other two marks.
- docs/adr/0009-setup-runs-on-the-library-device-setup-flow.md - the check runs in `pair`, the
  mark uses `attention`.
- docs/adr/0013-siri-uses-companion-mrp-is-a-fallback.md - a device with the Siri mode
  `MRP only` has no Siri while MRP is refused, as with each failed MRP join.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - without MRP the media info stays
  empty; nothing is invented.
- docs/adr/0018-the-reconnect-wait-is-at-most-5-s.md - the waits do not change.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the refused
  pairing starts, the refused MRP connect, the Companion connect that still works and the mDNS
  values were seen on a device (ratv runs of 2026-12-30). Phase 6 checks the driver on a device.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no hot path changes: connects and
  setup pages only.
- docs/adr/0023-tests-wait-with-one-limit.md - new tests that wait use `WAIT_LIMIT`.
- docs/adr/0034-the-command-that-finds-the-end-of-a-standby-first-sends-standbyended-before-itself.md -
  that command runs the same path as a Remote that asks, so it also starts an MRP try after an
  access refusal. The spec says so.
- docs/adr/0035-the-media-player-features-follow-what-the-apple-tv-reports.md - without MRP the
  media player keeps the features it has.
- docs/adr/0036-the-airplay-password-is-stored-with-the-device.md - the pattern of this change:
  a refused MRP connect is not an error state, and the device has a mark. Its rules for the
  password do not change. A password error clears the mark of this change.

The other in-force ADRs (0010 to 0012, 0015, 0017, 0020, 0021, 0024, 0025, 0028 to 0033) were
read by their titles and status lines; they do not bear on this change.

## Repository-Level ADRs Created

- docs/adr/0037-home-only-access-is-not-an-error-state.md - the setting is not an error state,
  MRP is tried again at the next connect and when a Remote asks, and the setup does not start a
  pairing when the search value says that the setting is on. It supersedes part of ADR 0006: the
  MRP join and the missing-protocol tries after an access refusal.

## Notes

ADR 0037 keeps the status `Proposed` until the change is implemented: task 5.3 checks its texts
against the code, and an accepted ADR cannot be edited. Task 5.4 sets it to `Accepted`.
