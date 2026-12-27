# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: uc-intg-appletv maintainers
- Change: ipv6-direct-query

## In-Force ADR Context Reviewed

No ADR in docs/adr/ is superseded as a whole. Some are superseded in parts: ADR 0005 by ADR 0018
(the longest wait), ADR 0011 by ADR 0024 and ADR 0028 (two answer codes), ADR 0024 by ADR 0028
(the 501 answer), ADR 0012 by ADR 0030 (which entity has the feature), ADR 0020 by ADR 0025 and
ADR 0029. The rest of each stays in force. None of the superseded parts touches this change.

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md and
  docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - the scan and its socket are in ratv;
  the driver only sets `ScanOptions::bind`.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - no device has
  shown that an Apple TV answers a direct query over IPv6. The maintainer chose on 2026-12-27
  to build the change and to prove it with one device run before it is archived. A failed
  query falls back to the multicast scan, so the result cannot get worse.

## Repository-Level ADRs Created

None. The change sets one option of a scan.
