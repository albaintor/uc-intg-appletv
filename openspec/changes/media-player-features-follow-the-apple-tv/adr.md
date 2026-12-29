# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-29
- Reviewer: uc-intg-appletv maintainers
- Change: media-player-features-follow-the-apple-tv

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the new definition goes
  through `EntityHandle::redefine`; no library change is needed.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the shared cell of the
  features relies on the one thread.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - no ratv work: `Volume::available`,
  `Volume::capabilities` and the command list exist.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - the Apple TV
  is often not connected; the features keep their last value then.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - a feature changes only on a value
  that the Apple TV reports, not on an unknown one.
- docs/adr/0008-a-panic-restarts-only-its-device.md - a restart keeps the entities; the new actor
  reads the features that the entity has.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - not changed: commands for
  features that are gone are answered as before.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the volume and
  command list cases were seen on a device (2026-12-27, 2026-12-28); no hold against quick
  changes until a device run shows them.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - the feature check of each update gets
  an allocation test.
- docs/adr/0023-tests-wait-with-one-limit.md - new tests that wait use `WAIT_LIMIT`.
- docs/adr/0028-a-command-without-an-apple-tv-command-answers-ok.md - not changed.
- docs/adr/0030-press-and-hold-of-the-media-player-uses-the-same-switch.md - the press-and-hold
  feature stays last and follows the switch.
- docs/adr/0032-mute-toggle-presses-the-mute-key-when-the-apple-tv-cannot-set-mute.md - partly
  superseded: the fixed list of volume features, "only" in the sensor decision, the consequence
  that the controls stay the same, and the costs on shown controls and on `mute` and `unmute`. The
  Mute key rule, the hidden mute state and the volume control sensor stay.
- docs/adr/0033-shuffle-and-repeat-that-the-app-does-not-list-answer-ok.md - partly superseded:
  the fixed `shuffle` and `repeat` features. The answer OK and the log line stay.

## Repository-Level ADRs Created

- docs/adr/0035-the-media-player-features-follow-what-the-apple-tv-reports.md - the volume,
  mute, shuffle and repeat features follow what the Apple TV reports, and keep their last value
  while it is not known.

## Notes

ADR 0034 is the ADR of change `the-wake-press-follows-the-standby-end`, which went to `main`
first (commit `3830b34`) and is archived (`5e437d6`).
