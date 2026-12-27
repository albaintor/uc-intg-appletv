# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: uc-intg-appletv maintainers
- Change: mute-toggle-presses-the-mute-key

## In-Force ADR Context Reviewed

ADR 0014 is superseded as a whole by ADR 0032 of this change. Some ADRs are superseded in
parts: ADR 0005 by ADR 0018 (the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer
codes), ADR 0024 by ADR 0028 (the 501 answer), ADR 0012 by ADR 0030 (which entity has the
feature), ADR 0020 by ADR 0025 and ADR 0029. The rest of each stays in force. None of these
parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md and
  docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - ratv has the Mute key and the volume
  capabilities; the rule when to press the key is driver policy and stays in the driver.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - the driver
  closes the connection while no Remote uses the device. The Mute key rule stays over such a
  close and is set again by the first volume report (design.md, Decisions, 2).
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - not changed: the toggle
  is answered as before.
- docs/adr/0014-the-media-player-keeps-its-volume-features.md - superseded by ADR 0032, which
  keeps its three decisions.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - it is about media data. In the
  same way, the driver invents no mute state: `muted` is left out while the Apple TV cannot
  report it. ADR 0032 records it.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the case was
  seen on a device (design.md, Context). No device has shown the capabilities of an Apple TV
  without volume control; the rule there follows the choice of the maintainer. A first toggle
  that is planned before the capabilities are read was seen on a device (design.md, Device
  runs), so it has a fix: the toggle waits for the capabilities (design.md, Decisions, 6).
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - `Snapshot::update_volume` gets one
  flag check and no allocation.
- docs/adr/0030-press-and-hold-of-the-media-player-uses-the-same-switch.md - a held
  `mute_toggle` runs once, with the same plan.
- docs/adr/0032-mute-toggle-presses-the-mute-key-when-the-apple-tv-cannot-set-mute.md - it
  says that `mute_toggle` sets mute while the capabilities are not known. With decision 6 of
  design.md, a toggle on a new connection first waits at most 1 s for them. The ADR does not
  name this wait.

## Repository-Level ADRs Created

- docs/adr/0032-mute-toggle-presses-the-mute-key-when-the-apple-tv-cannot-set-mute.md - keeps
  the decisions of ADR 0014; the mute toggle presses the Mute key when the volume capabilities
  lack the mute flag, and no mute state is shown then.

## Notes

None.
