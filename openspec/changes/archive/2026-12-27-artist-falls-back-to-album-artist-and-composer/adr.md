# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: uc-intg-appletv maintainers
- Change: artist-falls-back-to-album-artist-and-composer

## In-Force ADR Context Reviewed

No ADR in docs/adr/ is superseded as a whole. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - ratv gives the artist, the album
  artist and the composer as three fields. Which one the Remote shows, and for which item, is
  driver policy.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - the album artist and the composer
  are values that the Apple TV sent for the item. The driver adds no value of its own. One rule
  for every app; it depends on the media type and the series name that the Apple TV sent, not on
  the app.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - no test device
  showed the case. The fallback is a small fix that cannot make the result worse: it only fills
  an empty artist place (design.md, Decisions, 3).
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - the now playing update is a hot path.
  The fallback copies no extra value; `alloc_position_update` stays at 0 allocations.

## Repository-Level ADRs Created

None. The rule covers one attribute and is in design.md and in the spec delta.
