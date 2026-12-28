# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: sdk-bump-e04c7f8

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the change moves the
  pin of the library; no library work and no workaround in the driver.
- docs/adr/0028-a-command-without-an-apple-tv-command-answers-ok.md - not changed, and followed
  for the 10 new command ids: each is a known command id of the Integration API that the Apple
  TV has no command for, so it is answered OK and logged, as a media player command and as a
  name in `send_cmd` and `send_cmd_sequence`. The list of ids in the Context of the ADR is the
  list of its date; its Decision names no ids.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.
