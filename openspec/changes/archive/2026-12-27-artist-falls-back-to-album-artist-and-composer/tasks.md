# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The rule

- [x] 1.1 `src/device/state.rs`: `copy_now_playing` uses `item_artist`: the first of `artist`, `album_artist` and `composer` that is set and not empty, for an item that is not a video and has no series name; in every other case `artist`. The value is used for the new item check and for the copy
- [x] 1.2 Unit test: an artist stays for every media type, with and without a series name
- [x] 1.3 Unit test: audio with no artist or an empty artist shows the album artist; only a composer shows the composer; none of the three shows no artist
- [x] 1.4 Unit test: a TV show (series name or episode) and a movie with a composer have no artist, and the series name stays
- [x] 1.5 Unit test: audio and an unknown media type (`None` and `UnknownMediaType`) have no artist with a series name, and the album artist or the composer without one
- [x] 1.6 Unit test: the same update again is no new item and changes nothing
- [x] 1.7 `alloc_position_update` passes
- [x] 1.8 Unit test of the media player: `media_artist` is the series name for a TV episode with a composer and for audio with a series name and an album artist, empty for a movie with a composer, and the album artist for audio without a series name

## 2. Docs and checks

Phase 2 depends on phase 1.

- [x] 2.1 `CHANGELOG.md`: one line under `## [Unreleased]`
- [x] 2.2 `tools/remote-sim`: the texts of the step `now_playing_fields` say that the driver shows the album artist and the composer for some items
- [x] 2.3 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.4 Run the full check set of README.md, Development, once
- [x] 2.5 remote-sim on the Apple TV: no step; no app with such an item is known, and no step compares `media_artist` with the Apple TV

## Workflow follow-up

- Archive in its own commit after the work commit.
