# Proposal

## Why

A key press that the Remote sends at the moment the connection to the Apple TV closes is dropped.
The user pressed a button and nothing happens, also after the reconnect.

The driver sends a command once more when nothing of it was sent. It does not do this for a key
press, because a press was two messages: the key down could be sent when the key up failed. ratv
now queues the two events of a Companion press together, so the Apple TV gets both or neither.
Most presses go over Companion, so the driver can send such a press once more.

Over MRP a press is still two messages. The driver must keep a press that may be half sent out of
the second try.

## What Changes

- A single key press, or a key press that is the first call of a command, that fails because the
  connection has closed counts as not sent, and is sent once more after the reconnect, under the
  rules that exist (one time, device in use, less than 10 s since the command came).
- The exception: MRP was open before the press and is closed after it. The key down may then be
  sent, and the press is not sent once more, as today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-execution`: ADDED "A key press on a closed connection is sent once more".

## Impact

- Integration API messages: none new. The answer to the command is not changed.
- Apple TV protocol messages: the Companion key events (`_hidC`, down and up) that
  `AppleTv::press` of ratv queues together, and the MRP button events (`SendButtonEvent`, down
  and up) that it sends one after the other.
- tvOS versions: none. The rule rests on how ratv queues the events, not on the Apple TV.
- No work in ratv or in `ucr-integration`. No new dependency. ratv is used at the pinned
  revision `26a3ee7`.
- Code: `src/device/commands.rs`. Docs: `CHANGELOG.md`, `docs/ARCHITECTURE.md`.
- Not covered: `hold`, the double tap of the app switcher, Control Center, and the playback
  calls that try another way after an error. They stay as today.
