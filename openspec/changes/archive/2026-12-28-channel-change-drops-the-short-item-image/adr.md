# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: channel-change-drops-the-short-item-image

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0015-artwork-bytes-go-to-the-library-store-urls-pass-through.md - only images that the driver serves are remembered for an item.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - an image of an earlier item may stay or come back by the rules of `media-artwork`; this change narrows those rules.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - a Remote log of the two cases is the evidence for this change.
- docs/adr/0031-an-item-without-an-image-shows-the-icon-of-its-app.md - the icon shows where this change gives no image.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.

## Notes

The rules are choices of this change only; see design.md.
