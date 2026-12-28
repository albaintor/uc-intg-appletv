# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: ratv-6eb7ed9-play-pause-key

## In-Force ADR Context Reviewed

Some ADRs are superseded in parts: ADR 0005 by ADR 0018, ADR 0011 by ADR 0024 and ADR 0028,
ADR 0024 by ADR 0028, ADR 0012 by ADR 0030, ADR 0020 by ADR 0025 and ADR 0029. ADR 0014 is
superseded by ADR 0032. None of these parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the option is a field
  of the device pages of the library setup flow and of the stored device. No library change.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - the rule is behavior of the Apple TV
  and is in ratv, as a generic option. Which default a Remote user gets is driver policy.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - a change of
  the option connects again only while a connection is wanted; otherwise the next connect uses
  it.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - not changed.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - the rule changes no media data.
  A paused item of another app stays now playing, and the media command still goes to it.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the case was
  seen on a device, in runs of the driver sim and of the ratv probe (design.md, Context).
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no change on a hot path: one boolean
  in the options of a connect.
- docs/adr/0030-press-and-hold-of-the-media-player-uses-the-same-switch.md - a held
  `play_pause` runs once, with the same call.

## Repository-Level ADRs Created

None. The rule is recorded in ratv (its ADR 0048); the driver choice is narrow and is in
design.md and in the specs.

## Notes

None.
