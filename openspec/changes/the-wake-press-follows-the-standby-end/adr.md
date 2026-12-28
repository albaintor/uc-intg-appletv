# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: the-wake-press-follows-the-standby-end

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the gate uses `Wanted`
  of the library; no library change is needed.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the gate relies on the one
  thread: it is not held over an `.await`. The actor does not change. The lock of the gate is
  outside the state of the actor, as the channel of `DeviceAddr` is.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - no ratv work.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - a
  `StandbyEnded` of a handler is sent only while the device is wanted, and does what `Connect`
  does.
- docs/adr/0008-a-panic-restarts-only-its-device.md - a restart keeps the entities and their
  handlers, so the gate stays; the new link forgets the releases of the gate at its start.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - not changed: the handler
  does not wait for the link.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - does not apply:
  the order is between two tasks of the driver, and a unit test shows it.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - the look of a command at the gate gets
  an allocation test.
- docs/adr/0023-tests-wait-with-one-limit.md - the new tests wait with `WAIT_LIMIT`.
- docs/adr/0030-press-and-hold-of-the-media-player-uses-the-same-switch.md - the hold and the
  release of both entities go through the same handler path, so they take the gate too.

## Repository-Level ADRs Created

- docs/adr/0034-the-command-that-finds-the-end-of-a-standby-first-sends-standbyended-before-itself.md -
  the first that finds the end of the standby, the link or a command handler, sends
  `StandbyEnded`, and a handler sends it before its command. Written in task 2.3.

## Notes

No ADR is superseded: no ADR of this repository covers `StandbyEnded`.
