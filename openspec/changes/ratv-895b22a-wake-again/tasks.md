# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The pin and the wait

- [x] 1.1 Move `ratv` and `ratv-hap` in `Cargo.toml` and `ratv` in `tools/remote-sim/Cargo.toml` to `895b22a3608a8674d01dbf5a2fdb205296d6fd18`, and update both lock files (no new crate)
- [x] 1.2 `src/device/actor/siri.rs`: `SIRI_WAKE_WAIT` is 25 s; its rustdoc says that ratv can press Wake again in this time
- [x] 1.3 Check both `turn_on` call sites (`src/device/commands.rs`, `src/device/actor/siri.rs`) against the ratv rustdoc of `turn_on` at `895b22a`: no time limit that can end before `turn_on` returns
- [x] 1.4 Unit tests: no new test (design.md, Migration Plan); the tests of `start_awake` in `src/device/actor/siri.rs` pass with the new value and with no edit; the test that fails without the fix is the sim step of task 4.2 (it failed at pin `22809b4`)

## 2. The sim step

Phase 2 shares no file with phase 1 besides the pin of task 1.1.

- [x] 2.1 `tools/remote-sim/src/checks.rs`: `sleep_in_standby` waits 5 s after the driver closed its connection; the comment says that the voice start then comes while tvOS can ignore a wake
- [x] 2.2 `driver_on`, the two waits for an on state in the `power` step, the wait after the second `toggle` in `remote_toggle` and the wait after `on` in `sleep_clear_steps` wait 50 s
- [x] 2.3 `tools/remote-sim/README.md`: the text of `siri_remote_wake` names the 5 s, and that a try that ends with `Apple TV did not wake up in time for Siri` while the Apple TV wakes later is run again
- [x] 2.4 No unit test: the sim is a test tool

## 3. Docs and checks

Phase 3 depends on phases 1 and 2.

- [x] 3.1 `docs/ARCHITECTURE.md`, section "Siri voice": 25 s, and that ratv presses Wake again while the Apple TV reads asleep, so no time limit goes around `turn_on`
- [x] 3.2 `CHANGELOG.md`, `## [Unreleased]`, `### Fixed`: one line, an Apple TV that was just turned off turns on again, also for the voice button
- [x] 3.3 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 3.4 Run the full check set of README.md, Development, once, also for `tools/remote-sim`, with `tools/third-party-licenses.sh --check`, `cargo audit` and `cargo deny --locked check` for both lock files

## 4. Device runs

Phase 4 depends on phase 3.

- [x] 4.1 remote-sim on the Apple TV, dev profile: `--only power` 5 times; each run must pass; record each result in design.md (needs the maintainer's approval)
- [x] 4.2 remote-sim on the Apple TV, dev profile: `--only siri_remote_wake`, with the maintainer at the terminal for the question of try 2; record the time to the awake state, whether the first Wake was ignored (awake after 15 s or more), the time to `ready`, whether Siri answered and the result of try 2 in design.md; run again when the first Wake woke the Apple TV or when the second extra Wake was needed (design.md, Migration Plan); try 2 watches the wake for 30 s, so "not awake" there can mean a late extra Wake (needs the maintainer's approval)

## Workflow follow-up

- Archive in its own commit, after `ratv-siri-asleep-and-endpoint`: the MODIFIED requirement is
  in the living specs only after that archive.
