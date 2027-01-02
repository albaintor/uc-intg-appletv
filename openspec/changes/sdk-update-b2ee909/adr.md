# ADR Review Manifest

## ADR Review Completed

- Date: 2027-01-02
- Reviewer: uc-intg-appletv maintainers
- Change: sdk-update-b2ee909

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the change moves the
  pin of the library and takes the names of the Integration API from it. The driver and the
  library still use one `uc_api` version: the one of the library. Not changed.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change. The use of
  the typed names over the re-export is a decision of this change (design.md, Decision 1).
