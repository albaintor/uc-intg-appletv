# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-29
- Reviewer: uc-intg-appletv maintainers
- Change: compare-17-fixes

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the change
  keeps when the driver refuses shuffle, repeat and the playback speed. Only the text changes.
- docs/adr/0031-an-item-without-an-image-shows-the-icon-of-its-app.md - not changed: when the
  icons are read is a rule of the capability `media-artwork`.
- docs/adr/0033-shuffle-and-repeat-that-the-app-does-not-list-answer-ok.md - not changed: the
  answer stays `OK`.
- docs/adr/0035-the-media-player-features-follow-what-the-apple-tv-reports.md - its
  consequences quote the error text from before this change. The decision does not depend on the
  text, so no new ADR supersedes it.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.
