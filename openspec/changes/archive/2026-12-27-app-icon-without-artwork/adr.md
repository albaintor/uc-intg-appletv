# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: uc-intg-appletv maintainers
- Change: app-icon-without-artwork

## In-Force ADR Context Reviewed

No ADR in docs/adr/ is superseded as a whole. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the icons use the kept
  images of the library store; the driver adds no image code of its own.
- docs/adr/0003-each-apple-tv-is-one-actor-task-on-one-thread.md - the walk is one spawned task
  of the actor.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - `AppleTv::app_details` is a generic
  ratv call; when to walk and what to keep is driver policy.
- docs/adr/0015-artwork-bytes-go-to-the-library-store-urls-pass-through.md - icon bytes go to the
  store of the device, as item image bytes do. The 16 MB limit of the item images stays.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - the icon comes from the Apple TV,
  for the app that the Apple TV names for the item. It is shown by one rule for every app.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the icon answer
  was seen on tvOS 27.3 (design.md, Context).
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - the fallback adds one branch where the
  image is read; `alloc_show_artwork` stays in its limits.

## Repository-Level ADRs Created

- docs/adr/0031-an-item-without-an-image-shows-the-icon-of-its-app.md - the fallback, and that
  the icon never counts as an image of the item.
