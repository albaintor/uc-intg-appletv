# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: compare-16-fixes

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md and
  docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - the driver uses the calls of ratv
  that exist (`Error::is_closed`, `Error::is_too_large`, `companion::Client::closed`,
  `swipe_direction`); nothing new is asked of a library.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - not changed: the log line
  only names what is missing without MRP.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - no test
  device has shown an icon answer above the size limit. The rule for it keeps the stop after 3
  failed reads that existed before this change, so it cannot make the result worse. The stored
  IPv6 address gets a device run (tasks.md, phase 5).
- docs/adr/0031-an-item-without-an-image-shows-the-icon-of-its-app.md - not changed: when and
  how often the icons are read is a rule of the capability `media-artwork`.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.
