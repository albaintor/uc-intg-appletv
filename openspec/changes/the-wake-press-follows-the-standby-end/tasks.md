# Tasks

Rules for all phases: run no cargo command while code is still edited. Make no new target folder.
Phase 1 is the code and its tests. Phase 2 (docs) shares no file with it and can run next to it.
Phase 3 depends on 1 and 2. Phase 4 needs an Apple TV and comes last.

## 1. Driver

- [x] 1.1 Test in `src/driver/link.rs` that fails without the fix: `standby_ended_comes_before_the_command_of_the_wake` (the link is late, the real `RemoteHandler` queues a `send_cmd` with a repeat; at `b9f958b` the actor gets `Command`, then `StandbyEnded`)
- [x] 1.2 `src/driver/release_gate.rs`: `ReleaseGate` (`new`, `lock`), `Locked` (`device_id` for the log, `take_standby_end`, `forget`), and `poll_once` only if the test `a_release_is_found_with_the_budget_used_up` of 1.7 fails with `now_or_never` (write that test first); `src/driver/mod.rs` lists the module
- [x] 1.3 `src/driver/link.rs`: `Entities::gate`; `release` sends `StandbyEnded` only when the gate still has the release, writes the two debug lines of Decision 4 of design.md (one function writes the first line for the link and the handlers), and forgets the releases of the gate at `Disconnect`; `wake` forgets them without an open `Connect`; the four `now_or_never` calls on `Wanted` use `poll_once` if 1.2 adds it; in both cases of `release` the link calls `forget_pair` and keeps its open `Connect`
- [x] 1.4 `src/driver/manager.rs`: `add_entities` makes the gate before the first entity and gives the handler of the media player, of the remote and of each select a clone
- [x] 1.5 `src/driver/handlers.rs`: each handler has the gate; `send_parsed` holds it, sends `StandbyEnded` when the gate has a release of a wanted device, and then queues the command; it writes the first debug line of Decision 4 with the function of the link; a refused command does not touch the gate
- [x] 1.6 Tests in `src/driver/link.rs`: `a_command_after_the_link_sends_no_standby_ended`, `a_wake_that_a_command_found_first_sends_the_next_pair`, `a_command_in_a_standby_leaves_the_disconnect_to_the_link` (a second Remote connection that has not subscribed sends the command while the first is in standby, so the device stays not wanted; the test shows that the library dispatches it), `a_command_without_a_release_is_sent_alone`, `a_command_after_a_standby_that_the_link_saw_sends_no_standby_ended` (the link is suspended after its `Disconnect`, before `exit_standby` and the command), `the_start_of_the_link_takes_the_releases_of_the_gate_as_seen`, `the_commands_of_all_entities_send_one_standby_ended`, `a_refused_command_leaves_the_release_to_the_link`, a hold in place of the command in the test of 1.1 (the remote entity has the press-and-hold feature, and `FakeActor::name` names `DeviceMsg::Hold`), and the gate checks in `a_wake_without_a_connect_takes_the_releases_as_seen`
- [x] 1.7 Tests in `src/driver/release_gate.rs`: `a_release_with_its_wake_is_given_out_once`, `a_release_without_a_wake_stays_in_the_gate` (it calls `take_standby_end` while the device is not wanted, and gets true after the wake), `a_poisoned_gate_is_used_as_it_is`, `alloc_look_without_a_release`, `a_release_is_found_with_the_budget_used_up` (if it passes with `now_or_never` too, drop `poll_once` and Decision 8 of design.md)
- [x] 1.8 Test in `src/device/actor/run.rs`: `standby_end_then_long_runs_are_sent_in_full`, a long run (the case of a `send_cmd` with a repeat and of a `send_cmd_sequence`) and the repeat of a hold that start after a standby end are sent in full; it checks the stop counts only (the order that the handler gives)
- [x] 1.9 Update the tests and test helpers of `src/driver/handlers.rs`, `src/driver/link.rs` and `src/driver/manager.rs` that build handlers or `Entities`; the test of 1.1 uses one gate for its handler and its `Entities`

## 2. Docs

- [x] 2.1 `docs/ARCHITECTURE.md`: the diagram, the link items, the handler items, the long run item and the hold item
- [x] 2.2 `CHANGELOG.md`, `## [Unreleased]`, `### Fixed`: a repeat, a sequence or a held button that wakes the Remote is sent in full
- [x] 2.3 ADR 0034 `the-command-that-finds-the-end-of-a-standby-first-sends-standbyended-before-itself` and its row in `docs/adr/README.md`

## 3. Checks (depends on 1 and 2)

- [x] 3.1 Break checks in one run, each as its own break: a break that does not fail means that the setup of its test is wrong: fix the test, not the break; without the gate in `send_parsed` (`standby_ended_comes_before_the_command_of_the_wake` fails); with a link that sends `StandbyEnded` without the gate (`standby_ended_comes_before_the_command_of_the_wake` fails); without the forget at `Disconnect` (`a_command_after_a_standby_that_the_link_saw_sends_no_standby_ended` fails); without the forget in `wake` (`the_start_of_the_link_takes_the_releases_of_the_gate_as_seen` and the gate checks in `a_wake_without_a_connect_takes_the_releases_as_seen` fail); with a take that returns true while the device is not wanted (`a_command_in_a_standby_leaves_the_disconnect_to_the_link` fails); with a poll of `released` before the read of `get` (`a_release_without_a_wake_stays_in_the_gate` fails)
- [x] 3.2 `tools/fmt-comments.sh --check` and `OPENSPEC_TELEMETRY=0 npx --yes --ignore-scripts @fission-ai/openspec@2.4.1 validate --changes --strict --no-interactive`
- [x] 3.3 Run the full check set of README.md, Development, once, with the checks of tools/remote-sim

## 4. Device test (depends on 3)

- [ ] 4.1 remote-sim `--only suspended_wake` with a real Apple TV, three runs: the step passes each time, and the driver log has no `send_cmd stopped` line for the run of the wake; note for each run whether the log has the line `the end of the standby was handled by a command`, which shows that the command came first (needs the maintainer's approval)
