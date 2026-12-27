# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The plan and the attribute

- [x] 1.1 `src/device/state.rs`: `Snapshot::mute_key`; `update_volume` sets the flag from the capabilities and marks the volume group when it changes
- [x] 1.2 `src/device/commands.rs`: `Planner::plan` gives `Call::Press(Key::Mute)` for `Action::MuteToggle` while `Snapshot::mute_key` is true
- [x] 1.3 `src/entities/media_player.rs`: `change` leaves `muted` out while `Snapshot::mute_key` is true
- [x] 1.4 Unit tests: `mute_toggle_presses_the_mute_key` and `mute_toggle_follows_the_volume_capabilities` (`commands.rs`: toggle with and without the mute flag and with unknown capabilities, two toggles, `mute` and `unmute`), `mute_key_follows_the_volume_capabilities` (`state.rs`), `mute_key_rule_stays_at_a_close_and_ends_with_mrp` (`connect.rs`), `unknown_volume_is_left_out` (`media_player.rs`: `muted` is left out while the rule holds and sent when it does not)
- [x] 1.5 Check `Call::one_message` and `Call::unsent_when_closed` for the new plan: no change needed (design.md, Decisions, 4)

## 2. Sim, docs and checks

Phase 2 depends on phase 1.

- [x] 2.1 `tools/remote-sim`: the step `mute_key` also sends `mute_toggle` two times through the driver, then `mute_toggle` as the first command after a standby and a wake, with the planned calls from the driver log; the state check leaves `muted` out while the capabilities lack the mute flag; `tools/remote-sim/README.md`
- [x] 2.2 `docs/adr/0032-mute-toggle-presses-the-mute-key-when-the-apple-tv-cannot-set-mute.md` and the index in `docs/adr/README.md`
- [x] 2.3 `README.md` (Known limits) and `docs/ARCHITECTURE.md`
- [x] 2.4 `CHANGELOG.md`: one line under `## [Unreleased]`, `### Fixed`
- [x] 2.5 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.6 Run `cargo clippy --locked --all-targets -- -D warnings` and the touched tests, for the driver and for `tools/remote-sim`
- [x] 2.7 Run the full check set of README.md, Development, once

## 3. Device run

Phase 3 depends on phase 2 and needs the approval of the maintainer for the run.

- [x] 3.1 remote-sim with `--only mute_key` against an Apple TV with audio over HDMI-CEC: the first `mute_toggle` stops the sound and the second brings it back. Write the result into design.md
- [x] 3.2 In the same run, the first `mute_toggle` after a standby and a wake (this shows only the case of a first volume report without capabilities, not a driver start or an MRP close): note which call the driver planned (a press of the Mute key or set mute) and whether the sound stopped; then the second toggle. Write the result into design.md (Risks, the first risk). A fix for a toggle that set mute is a new decision of the maintainer (ADR 0019)
- [x] 3.3 On a real Remote with audio over HDMI-CEC: press mute on the media player widget and on a mapped button, and read the command name in the driver log (`mute_toggle`, `mute` or `unmute`). Write the result into design.md

## 4. The first toggle of a connection waits for the capabilities

Phase 4 is the fix for the result of task 3.2 (design.md, Decisions, 6).

- [x] 4.1 `src/device/commands.rs`: `Call::MuteToggle`, `Planner::volume_due`, `mute_key_after_wait` with the debug log line, `Sender::exec`, `Call::unsent_when_closed`
- [x] 4.2 `src/device/actor/`: `volume_at` (`mod.rs`, `connect.rs`), `volume_due` and `Expect::from_calls` (`run.rs`)
- [x] 4.3 Unit tests: `mute_toggle_waits_while_the_capabilities_are_due`, `known_capabilities_need_no_wait`, `capabilities_in_the_wait_give_the_choice`, `no_capabilities_in_the_wait_set_mute`, `one_message_list`, `a_press_is_unsent_when_closed` (`commands.rs`), `mute_toggle_waits_only_on_a_new_volume_channel` (`run.rs`)
- [x] 4.4 `tools/remote-sim`: the step `mute_key` asks after each command whether the sound plays, and logs the wait of the driver after the wake; `tools/remote-sim/README.md`; `docs/ARCHITECTURE.md`; the spec delta
- [x] 4.5 Run `openspec validate`, `cargo clippy --locked --all-targets -- -D warnings` and the touched tests, for the driver and for `tools/remote-sim`
- [x] 4.6 Run the full check set of README.md, Development, once
- [x] 4.7 remote-sim with `--only mute_key` against an Apple TV with audio over HDMI-CEC, with the approval of the maintainer for the run: the first `mute_toggle` after the wake must stop the sound. Write the result and the waited time of the driver log line `mute_toggle: waited` into design.md. A wait of about 1 s or more is a new decision of the maintainer

## Workflow follow-up

- Archive in its own commit after tasks 3.3, 4.6 and 4.7.
- `openspec/changes/ratv-siri-asleep-and-endpoint/adr.md` names ADR 0014 in its list of ADRs; ADR 0032 supersedes it.
