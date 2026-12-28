# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The option

- [x] 1.1 `Cargo.toml` and `tools/remote-sim/Cargo.toml`: ratv `6eb7ed9`; both lock files
- [x] 1.2 `src/config_store.rs`: `DeviceConfig::play_pause_key`, on when the field is missing or cannot be used
- [x] 1.3 `src/setup/pages.rs` and `src/setup/mod.rs`: the checkbox `play_pause_key` in the advanced setup; `apply_options` reads it
- [x] 1.4 `src/device/actor/connect.rs`: `client_options` sets `play_pause_key_when_nothing_plays`; `src/device/actor/mod.rs`: `update_config` connects again when the option changed
- [x] 1.5 Unit tests: the lenient field and its default (`config_store.rs`), the page fields and the kept value (`setup/tests.rs`), `play_pause_option_goes_to_ratv_and_connects_again` (`connect.rs`; fails without 1.4)

## 2. Sim, docs and checks

Phase 2 depends on phase 1.

- [x] 2.1 `tools/remote-sim`: the steps `play_pause_ways` and `wake_image` send `PLAY` and `PAUSE`; new opt-in steps `play_pause_home` and `play_pause_reconnect`; option `--play-pause-app`; `tools/remote-sim/README.md`
- [x] 2.2 `README.md` (Setup options, Known limits) and `docs/ARCHITECTURE.md`
- [x] 2.3 `CHANGELOG.md`: one line under `## [Unreleased]`, `### Changed`
- [x] 2.4 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.5 Run the full check set of README.md, Development, once, also for `tools/remote-sim`

## 3. Device runs

Phase 3 depends on phase 2. Each run needs the approval of the maintainer.

- [x] 3.1 remote-sim with `--only play_pause_ways`, with the Music app closed in the app switcher and another app playing before the run: the line `play_pause: Music opened` shows that nothing plays, and Music plays after one press of `play_pause`. Write the result into design.md
- [x] 3.2 remote-sim with `--only play_pause_reconnect`, with a third-party app playing before the run: note what the new connection reports and whether `play_pause` resumes the item. Write the result into design.md. An item that is not resumed is a new decision of the maintainer (ADR 0019)
- [x] 3.3 On a real Remote: the checkbox is on the options page of the advanced setup, and the play/pause button starts an app that was just opened with one press. Write the result into design.md

## Workflow follow-up

- Archive in its own commit after phase 3.
