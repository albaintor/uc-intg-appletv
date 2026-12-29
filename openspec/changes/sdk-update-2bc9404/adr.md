# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-29
- Reviewer: uc-intg-appletv maintainers
- Change: sdk-update-2bc9404

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the change moves the
  pin of the library in its own commit. The hold timeout and the log levels of the WebSocket
  crates come from the library; the driver adds no code for them. Not changed.
- docs/adr/0012-press-and-hold-is-off-by-default.md - the switch and what a held button does
  stay. The time after which the library ends a hold whose release got lost is not part of this
  ADR. Not changed.
- docs/adr/0023-tests-wait-with-one-limit.md - no test wait changes; the tests that wait for
  the release of a hold use `WAIT_LIMIT`. Not changed.
- docs/adr/0030-press-and-hold-of-the-media-player-uses-the-same-switch.md - the remote entity
  and the media player get the same hold timeout from the library. Not changed.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change. The value of
  the hold timeout is a decision of this change (design.md, Decision 1).
