# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-29
- Reviewer: Claude Code, for `@albaintor`
- Change: audio-output-list-keeps-speakers

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the count and the wait belong to the actor of the Apple TV.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - ratv gives the result of one scan; which speakers stay in the list is a rule of the driver.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - scans run only while connected, so a missed speaker is also looked for at the next connect.
- docs/adr/0023-tests-wait-with-one-limit.md - the new tests use paused time or no wait.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.

## Notes

The numbers (3 scans, 15 s, 5 s) are choices of this change only; see design.md.
