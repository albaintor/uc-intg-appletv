# Proposal

## Why

A comparison of the driver with another driver found two texts that do not match the code:

- A `shuffle`, `repeat` or playback speed command that the driver refuses because it has no
  command list logs `Nothing is playing`. The list is also empty for a short time after the item
  changed, for an app that sends no list, and while MRP has sent no list. A person who reads the
  log while an item plays then gets a wrong reason.
- The spec `media-artwork` says that the driver reads the app icons again when the app list
  changed during a read. The driver does that only after a read that ended without an error.
  After a failed read it waits for the next app list read.

## What Changes

- The error text of the refused command is `No command list from the Apple TV: <name> is not
  available`. When the driver refuses does not change.
- The requirement for the app icons says that the read at once follows only a read without an
  error. The code does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-player`: RENAMED and MODIFIED "Repeat and shuffle need something that plays", now
  "Repeat and shuffle need a command list".
- `selects-and-sensors`: MODIFIED "Errors of a select command" (the error text in one scenario).
- `media-artwork`: MODIFIED "App icons are read from the Apple TV".

## Impact

- Integration API messages: `shuffle` and `repeat` of the media player, `select_option` of the
  repeat and shuffle selects (`entity_command`). None is new, and no answer changes.
- Apple TV protocol messages: none.
- tvOS versions: none known.
- No work in `ucr-integration` or `ratv`. No new dependency.
- Code: `src/device/commands.rs` (`check_support` and its test). No `CHANGELOG.md` entry: the
  text is only in the log.
