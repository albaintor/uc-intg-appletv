# Tasks

Rules for all phases: run no cargo command while files are still edited. Make no new target
folder. The phases run in order, on one branch. No device run.

## 1. Pin move

- [x] 1.1 In `Cargo.toml`, move the three library pins to `2bc94049f4853166fbf059e7f90e504ee112868a`; update with `cargo update -p ucr-integration -p ucr-integration-testing`; only these two entries of `Cargo.lock` change

## 2. Comments

Phase 2 shares no file with phase 1.

- [x] 2.1 The test docs of `press_and_hold_commands_go_to_the_actor` and `media_player_holds_go_to_the_actor` in `src/driver/handlers.rs` name 500 ms
- [x] 2.2 The comment in `standby_ended_comes_before_the_hold_of_the_wake` in `src/driver/link.rs` names the hold timeout of the library; the check for one queued release stays
- [x] 2.3 The comment in `held_key` and the doc of `HOLD_EVERY_MS` in `tools/remote-sim/src/checks.rs` name 500 ms
- [x] 2.4 No new unit test: no Rust code of the driver changes, and the library tests its hold timeout and its log levels. The press-and-hold tests of `src/driver/handlers.rs` and `src/driver/link.rs` pass at the new pin (phase 4)
- [x] 2.5 No remote-sim test: the sim sends a held button every 150 ms, so the timeout does not end a hold in it

## 3. Docs

Phase 3 shares no file with phases 1 and 2.

- [x] 3.1 `README.md`: the trace paragraph of "Debug log", the sentence on the backup data in "Backup and restore" and the sentence on the mDNS lines follow the log levels of the WebSocket crates
- [x] 3.2 `CHANGELOG.md` under `## [Unreleased]`: "Changed" gets the hold timeout, "Fixed" gets the trace log without the WebSocket messages
- [x] 3.3 Run `openspec validate --changes --strict`; the archive merges the `press-and-hold` and `logging-and-diagnostics` deltas into `openspec/specs/`

## 4. Checks

Phase 4 depends on phases 1 to 3.

- [x] 4.1 Run the full check set of README.md, Development, once, with the checks of tools/remote-sim
- [x] 4.2 Run `tools/third-party-licenses.sh --check`, `cargo audit` and `cargo deny check`, because the lock file changed
