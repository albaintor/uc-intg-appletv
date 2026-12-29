# Proposal

## Why

A button press that wakes the Remote can lose its steps after the first: a `send_cmd` with a
repeat, a `send_cmd_sequence` or a held button (press-and-hold on). This happens when the Apple TV
is still connected and the driver was suspended with the Remote. The living spec
`command-execution` already says that such a press is sent in full ("A press with repeat wakes the
Remote").

The cause is an order that nothing sets. The driver then finds `enter_standby`, `exit_standby` and
the command at once. The command handler and the link of the device are two tasks, and both send
to the device actor. When the command comes first, its run starts, and the `StandbyEnded` of the
link then ends it as a run from before the standby.

Proof: the test `standby_ended_comes_before_the_command_of_the_wake` in `src/driver/link.rs` fails
at commit `b9f958b`: the actor gets `Command` and then `StandbyEnded`. The existing test
`standby_end_ends_a_long_run_that_sends` shows that the actor ends a run that sends at a
`StandbyEnded`. Not seen on an Apple TV: in the one run of the remote-sim step `suspended_wake` on
2026-12-28 the `StandbyEnded` came first. The same code shape lost the steps on a Denon receiver
in the first run of that step (driver uc-intg-denonmarantz, commit `e555aa3`).

## What Changes

- The link and the command handlers of an Apple TV share a release gate. The one that looks
  first after a standby with its end sends `StandbyEnded`. A handler sends it before its command,
  and the link then sends none.
- The device actor does not change.
- New ADR 0034 records the rule.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-execution`: a command that wakes the Remote is sent in full in each order in which the
  driver handles the standby and the command, and the runs from before the standby end one time.

## Impact

- Integration API messages: the events `enter_standby` and `exit_standby`, and the request
  `entity_command` for the media player, the remote and the selects. Not `voice_start`: a
  `StandbyEnded` does not end a voice session. Not a browse: it has no order with the commands.
- Apple TV protocols: none change. No Companion or MRP message is added.
- tvOS: the behavior does not depend on a version.
- Code: new `src/driver/release_gate.rs`; `src/driver/handlers.rs`, `src/driver/link.rs`,
  `src/driver/manager.rs`, `src/driver/mod.rs`; `src/device/actor/run.rs` (a test only).
- Docs: `docs/ARCHITECTURE.md`, `CHANGELOG.md`, the new ADR 0034 and `docs/adr/README.md`.
- Library: no work in ratv. No work in ucr-integration: the driver can order the two messages
  with what the library gives at `e04c7f8`. No new dependencies.
