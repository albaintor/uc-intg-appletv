# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The pin

- [x] 1.1 Move `ratv` and `ratv-hap` in `Cargo.toml` and `ratv` in `tools/remote-sim/Cargo.toml` to `26a3ee779a87617105e3f22a1b901dc03cbcc432`, and update both lock files (new crate `unicode-segmentation` 1.14.0, MIT OR Apache-2.0)
- [x] 1.2 `src/entities/media_player.rs`: `channel_up` and `channel_down` press `Key::PageUp` and `Key::PageDown`
- [x] 1.3 `src/device/commands.rs`: the comments at `one_message` and at the test helper `sends_one_message` say why `launch_app` stays in the list (design.md, Decision 4); check each other entry of the list against the ratv calls
- [x] 1.4 Run `tools/third-party-licenses.sh --check`, `cargo audit` and `cargo deny --locked check` for the driver and for `tools/remote-sim`; update the license list when the check asks for it

## 2. Captions toggle

Phase 2 depends on phase 1 (the ratv call).

- [x] 2.1 `src/entities/media_player.rs`: `SimpleCommand::CaptionsToggle` last in the list, `Action::ToggleCaptions`, and its arm in `simple_command`
- [x] 2.2 `src/device/commands.rs`: `Call::ToggleCaptions`, the plan arm, the `exec` arm (`toggle_captions`), and the entry in `one_message`
- [x] 2.3 `src/errors.rs`: `Error::CaptionsUnknown` is `NotSupported` with the text `The Apple TV reports no caption state`
- [x] 2.4 Unit tests: `named("CAPTIONS_TOGGLE")` gives the action (`media_player.rs`); `one_message_list` has the call, 39 kinds (`commands.rs`); the error mapping (`errors.rs`, `refusals_are_not_supported`)
- [x] 2.5 `tools/remote-sim/src/checks.rs`: `SIMPLE_COMMANDS` has `CAPTIONS_TOGGLE`
- [x] 2.6 `README.md`: name the captions command where the features are listed

## 3. App check

Phase 3 shares `src/device/commands.rs` with phase 2.

- [x] 3.1 `src/device/commands.rs`, `play_media`: with an app list, a bundle id that is not in it is `NotFound` with `App not installed: "<bundle id>"`; one sentence in `docs/ARCHITECTURE.md` (browse and play media)
- [x] 3.2 Unit test `play_media_ids`: the refusal with its text, and the launch with an empty app list; it fails without the check

## 4. Sim steps, changelog and checks

- [x] 4.1 `tools/remote-sim`: opt-in steps `captions_toggle`, `app_icons` and `launch_unlisted` (with the option `--launch-ids`) with their README entries
- [x] 4.2 `CHANGELOG.md` under `## [Unreleased]`: the captions command under `### Added`; the log line for an app that is not installed under `### Changed`
- [x] 4.3 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 4.4 Run the full check set of README.md, Development, once, also for `tools/remote-sim`
- [x] 4.8 Find the cause of the failed steps `quick_wake` and `home_playing` of the full run (design.md, Device runs): behavior of tvOS 27.3, not of the pin
- [x] 4.5 remote-sim on the Apple TV, each run after the owner's yes: the full run (pin), `--only conn_lost`, `--only hold`, `--only captions_toggle`, `--only launch_unlisted`, `--only app_icons` (its log names the bundle ids that only the walk or only the app list of the driver has); write the results into design.md
- [x] 4.6 The owner looks at the icons in `test-results/app-icons/` and decides on their use (design.md, Open Questions)
- [x] 4.7 The owner decides on the app check of phase 3 after the `launch_unlisted` run: keep it, only warn, or remove it; the commit of this change waits for that

## Workflow follow-up

- Archive after tasks 4.5 and 4.6 are done, in its own commit right after the last work commit,
  and after the open changes that were made before this one.
