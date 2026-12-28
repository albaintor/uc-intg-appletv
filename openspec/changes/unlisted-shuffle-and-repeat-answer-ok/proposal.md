# Proposal

## Why

A press of shuffle or repeat on the Remote shows an error while an Apple Music station plays. The
Music app then lists neither command (read of its command list on tvOS 27.3.1, 2026-12-28). The
driver checks the list before the answer and refuses such a command with code 501. The Remote
shows each answer that is not OK as an error that the user must close, and the user can do nothing
about this one: the item has no shuffle and no repeat.

## What Changes

- Shuffle and repeat that the app does not list are answered with code 200. They are not sent to
  the Apple TV, and the log has an info line with the reason. This holds for the media player
  commands and for the shuffle and repeat selects.
- The check of the command list before the answer is removed. ratv refuses the command when it
  runs (`Error::NotListed`), as it does today when the check cannot run.
- The media player keeps its `shuffle` and `repeat` features.
- tools/remote-sim: the step `unlisted` expects code 200 and the log line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-execution`: shuffle and repeat that the app does not list are accepted and logged, not
  refused.
- `media-player` and `selects-and-sensors`: the sentence on shuffle and repeat says that they are
  not sent, not that they can be refused.

## Impact

- Integration API messages: the answer to `entity_command` for `shuffle` and `repeat` of the media
  player, and `select_option` and the other commands of the shuffle and repeat selects. Not
  `send_cmd` or `send_cmd_sequence`: both commands need a parameter, and a name has none.
- Apple TV protocols: none change. The MRP command list of the app (`ChangeShuffleMode`,
  `ChangeRepeatMode`) decides, as before; ratv reads it when the command runs.
- tvOS: the list of the Music app was read on tvOS 27.3.1. The rule does not depend on a version.
- Code: `src/device/commands.rs` and `src/device/actor/run.rs` (the check and its tests are
  removed), `tools/remote-sim/src/checks.rs`.
- Docs: `docs/ARCHITECTURE.md`, `tools/remote-sim/README.md`, `CHANGELOG.md`, the new ADR 0033
  and `docs/adr/README.md`.
- Library: no work in ratv or in ucr-integration. No new dependencies.
