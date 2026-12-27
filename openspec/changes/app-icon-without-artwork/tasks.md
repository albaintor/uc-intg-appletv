# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. Decisions and source checks

- [x] 1.1 The maintainer answers the open questions of design.md; update design.md, the spec delta and adr.md
- [x] 1.2 Write ADR 0031 and its line in `docs/adr/README.md`
- [x] 1.3 Read in the library source at `ae9b67e` what `keep` does when the scope is cleared while it runs; note it in design.md

## 2. The fallback

- [x] 2.1 `src/device/state.rs`: `Snapshot::app_icon` and the method that gives the image for the Remote (design.md, Decision 1); a setter that returns `Dirty::ARTWORK` when the image for the Remote changes
- [x] 2.2 `src/entities/media_player.rs`: send the image of 2.1
- [x] 2.3 Unit tests: icon with a playback state and no image; no icon without a playback state; an image of the item or a held image wins; the icon is not in `ItemArtwork`; `alloc_show_artwork` passes

## 3. The icons

Phase 3 depends on phase 2 (the setter of 2.1).

- [x] 3.1 New module `src/device/actor/app_icons.rs`: the walk (design.md, Decision 4) with its bounds, the lookup of the icon of the current app (Decision 3), the removal of icons of apps that left the list (Decision 5)
- [x] 3.2 `src/device/actor/playing.rs`, `apply_apps`: start the walk and the removal; `src/device/actor/mod.rs`: the actor fields; `apply_now_playing` in `playing.rs`: the lookup when the app of the item changes
- [x] 3.3 Unit tests: the walk decision as a sequence (list changed, app without icon, walk runs, 3 failures); a walk with a fake request keeps the icons of listed apps; a kept icon is looked up and shows for the item; a closed connection counts as a failure; the removal of an app removes its icon

## 4. Sim step, docs and checks

Phase 4 depends on phase 3 (the log texts).

- [x] 4.1 `tools/remote-sim/src/checks.rs`: a step that checks that the media player shows a driver URL for an item without an image, that the driver log names the app icon, and that a GET of the URL returns an image; opt-in. The steps `artwork` and `wake_artwork` fail when the Apple TV has artwork and the driver shows the icon
- [x] 4.2 `docs/ARCHITECTURE.md`: the icons next to the artwork store; `README.md` where it names the disk use of the images
- [x] 4.3 `CHANGELOG.md` under `## [Unreleased]`, `### Added`: one line in user words
- [x] 4.4 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 4.5 Run the full check set of README.md, Development, once, also for `tools/remote-sim`
- [x] 4.6 remote-sim on the Apple TV, each run after the maintainer's yes: the step of 4.1 with an app without images; the results go to design.md, Device runs

## Workflow follow-up

- Archive in its own commit, after the open changes that were made before this one.
