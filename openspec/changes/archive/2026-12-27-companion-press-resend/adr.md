# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: uc-intg-appletv maintainers
- Change: companion-press-resend

## In-Force ADR Context Reviewed

No ADR in docs/adr/ is superseded as a whole. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the second try is the one
  that exists; no new task.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - the driver uses `AppleTv::press` and
  `AppleTv::is_open` as they are. When to send a command once more is driver policy and stays in
  the driver.
- docs/adr/0005-the-actor-keeps-its-own-connect-loop.md and
  docs/adr/0018-the-reconnect-wait-is-at-most-5-s.md - the second try waits for the connect of
  the loop that exists.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - the answer to the Remote
  is not changed; the second try comes after it.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - not a case of
  the Apple TV or of tvOS: the rule rests on how ratv queues the two events of a press (ratv
  rustdoc and source at `26a3ee7`).
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - a key press reads one flag before the
  call, and one more only after a `Closed` error. No allocation.

## Repository-Level ADRs Created

None. The change widens a rule that exists by one kind of call. It binds no future change beyond
the spec requirement.
