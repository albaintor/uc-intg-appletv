# Proposal

## Why

The change `companion-press-resend` sends a key press once more when it failed because the
connection had closed. It has one exception: over MRP a press was two messages, so a press was
not sent once more when MRP closed while the press was sent. The driver needed a rule of its own
to find that case.

ratv `22809b4` queues the two events of an MRP press together, as it does for Companion. A press
that fails with `Closed` was not sent, over both protocols. The driver rule is not needed any
more, and the exception goes away.

## What Changes

- The ratv pin moves from `26a3ee7` to `22809b4`, in the driver and in `tools/remote-sim`.
- A key press that is the first call of a command and fails because the connection has closed is
  sent once more, also when MRP closed while the press was sent.
- The driver no longer reads the MRP state before and after a press.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-execution`: MODIFIED "A key press on a closed connection is sent once more" (added by
  the change `companion-press-resend`, which is archived first): the MRP exception is removed.

## Impact

- Integration API messages: none new.
- Apple TV protocol messages: the MRP button events (`SendButtonEvent`, down and up). ratv sends
  the same two messages in the same order; it queues them under one lock.
- tvOS versions: none.
- ratv: done in ratv commit `db15418` ("Queue both events of an MRP press together"), which
  `22809b4` contains. No work in `ucr-integration`.
- No new dependency. The 12 ratv commits after `26a3ee7` change no other source that the driver
  uses: besides the MRP press they change comments, the README, examples, tests and CI.
- Code: `Cargo.toml`, `Cargo.lock`, `tools/remote-sim/Cargo.toml`, `tools/remote-sim/Cargo.lock`,
  `src/device/commands.rs`. Docs: `docs/ARCHITECTURE.md`. No new `CHANGELOG.md` line: the line of
  `companion-press-resend` covers what users notice.
- Not tested on a device: ratv made no device run for the MRP press, and the driver makes none
  (design.md, Migration Plan).
