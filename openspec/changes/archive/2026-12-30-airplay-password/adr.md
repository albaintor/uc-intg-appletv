# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-30
- Reviewer: uc-intg-appletv maintainers
- Change: airplay-password

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the password page uses
  `Field::password` of the library; no library change is needed.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the new arms run in the actor;
  the setup tells the actor through the manager, with a message, that the same password was
  stored again.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - ratv reads the mDNS flag, answers the
  challenge and ends a pairing with a password; the driver decides what to ask, what to store
  and when to send a password again.
- docs/adr/0005-the-actor-keeps-its-own-connect-loop.md - the stop of the tries is a new arm of
  that loop.
- docs/adr/0006-companion-connects-first-and-mrp-joins-after.md - a password error is an error of
  an MRP connect; Companion stays. While the Apple TV refused the password, the MRP join and the
  MRP connect alone are left out. ADR 0036 supersedes this part of ADR 0006; the rest stays in
  force.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - a stored
  password starts no connect of a device that is not wanted.
- docs/adr/0008-a-panic-restarts-only-its-device.md - a panic clears the mark, as it clears the
  pairing mark.
- docs/adr/0009-setup-runs-on-the-library-device-setup-flow.md - the password page is part of
  `pair` and of the own actions; the mark uses `attention`.
- docs/adr/0013-siri-uses-companion-mrp-is-a-fallback.md - a device with the Siri mode `MRP only`
  has no Siri while the password is missing, as with each failed MRP join.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - without MRP the media info stays
  empty; nothing is invented.
- docs/adr/0018-the-reconnect-wait-is-at-most-5-s.md - the waits do not change; after a password
  error the connects after a failed connect leave out MRP.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the connect, the
  need at every connect, the mDNS flag, the pairing with the password and the lock after wrong
  passwords were seen on a device (2026-12-29, 2026-12-30; tasks 1.1 and 1.2). A wrong password
  in a pairing was not seen on a device; task 7.1 checks it.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no hot path changes: connects and setup
  pages only.
- docs/adr/0023-tests-wait-with-one-limit.md - new tests that wait use `WAIT_LIMIT`.
- docs/adr/0034-the-command-that-finds-the-end-of-a-standby-first-sends-standbyended-before-itself.md -
  that command runs the same path as a Remote that asks, so it also starts the MRP tries of a
  device without a stored password again. The specs say so.
- docs/adr/0035-the-media-player-features-follow-what-the-apple-tv-reports.md - without MRP the
  media player keeps the features it has; a new device without the password shows volume, shuffle
  and repeat controls that do nothing until MRP connects once.

The other in-force ADRs (0010 to 0012, 0015, 0017, 0020, 0021, 0024, 0025, 0028 to 0033) were
read; they do not bear on this change. ADR 0014 (superseded by 0032) and ADR 0026 and 0027
(proposed) were read as history.

## Repository-Level ADRs Created

- docs/adr/0036-the-airplay-password-is-stored-with-the-device.md - the password is stored with
  the device and is part of the backup, the setup asks for it in place of the PIN when the Apple
  TV announces the setting, a missing password is not an error state, and a stored password that
  the Apple TV did not accept is not sent again on the driver's own. It supersedes part of ADR
  0006: the MRP join and the MRP connect alone while the password is refused.

## Notes

The device checks of tasks 1.1 and 1.2 are done, and they changed the design and ADR 0036. ADR
0036 keeps the status `Proposed` until the change is implemented: task 6.3 still checks its
texts against the code, and an accepted ADR cannot be edited. Task 6.4 sets it to `Accepted`.
`docs/workflow.md` does not say when a proposed ADR becomes accepted.
