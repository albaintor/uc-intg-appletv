# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The read after a screen change

- [x] 1.1 `src/device/actor/playing.rs`, `screen_changed`: when the timer does not clear and an item shows that does not play, call `refresh` (design.md, Decision 1); update the rustdoc of `screen_changed`
- [x] 1.2 `src/device/actor/run.rs`: `Expect` flag for a press of `Key::Home`; a run that ended well calls `screen_changed` (design.md, Decision 3)
- [x] 1.3 Unit tests: the timer decision as a table (clear, read, nothing) that fails without 1.1; `Expect::from_calls` sets the flag for `Press` and `KeyDown` of Home, and not for `Hold` of Home or another key

## 2. Sim step, docs and checks

Phase 2 depends on phase 1 (the log text of the read).

- [x] 2.1 `tools/remote-sim/src/checks.rs`, `home_playing`: an item that stays after HOME passes when the driver log has the read and the driver shows what a new second connection shows
- [x] 2.2 `docs/ARCHITECTURE.md`: the read after a screen change, next to the other reads of the state
- [x] 2.3 `CHANGELOG.md` under `## [Unreleased]`, `### Fixed`: one line in user words
- [x] 2.4 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.5 Run the full check set of README.md, Development, once, also for `tools/remote-sim`
- [x] 2.6 remote-sim on the Apple TV, each run after the owner's yes: `--only home_playing` with a third-party app and with Music; the results are in design.md, Device runs. The owner skipped the run with a paused item that the Apple TV keeps (TV app)

## Workflow follow-up

- Archive in its own commit, after the open changes that were made before this one.
