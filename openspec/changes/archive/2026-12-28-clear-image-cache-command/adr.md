# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: clear-image-cache-command

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0007-a-device-connects-while-a-remote-uses-it-or-a-command-needs-it.md - the command needs no connection, so it starts no connect.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - the command is answered when the actor has run it; it has no later error.
- docs/adr/0012-press-and-hold-is-off-by-default.md and docs/adr/0030-press-and-hold-of-the-media-player-uses-the-same-switch.md - a held `CLEAR_IMAGE_CACHE` runs once; no new hold kind.
- docs/adr/0015-artwork-bytes-go-to-the-library-store-urls-pass-through.md - the artwork store of the library and the URLs of the Apple TV are not changed.
- docs/adr/0016-the-driver-shows-what-the-apple-tv-reports.md - the command drops only an image that the driver serves and asks the Apple TV for it again; see Notes.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - the check for the action in `AppleTvActor::command` is one scan of the action list without an allocation.
- docs/adr/0028-a-command-without-an-apple-tv-command-answers-ok.md - not changed. Its rule is for command ids that are not run; this command runs in the driver and answers OK.
- docs/adr/0031-an-item-without-an-image-shows-the-icon-of-its-app.md - the icon shows while the item has no image after the command; the icons are not changed.

## Repository-Level ADRs Created

- None: no major durable architectural decisions were introduced by this change.

## Notes

ADR 0016 says that the driver clears a value only on a signal of the Apple TV. This command
clears an image on a request of the user. The image that it drops is one that the driver keeps
or brings back by its own rules, and the driver then asks the Apple TV for the image again, so
the Remote shows what the Apple TV gives now. Decided: this needs no new ADR (design.md, Open
Questions).
