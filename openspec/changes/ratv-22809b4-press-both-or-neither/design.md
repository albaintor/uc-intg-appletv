# Design

## Context

Current State Analysis, measured at commit `5378040` (branch `companion-press-resend`, the commit
of the change `companion-press-resend`). See proposal.md - Why for the motivation.

The driver:

- `Cargo.toml:22` and `:52` pin `ratv` and `ratv-hap` at `26a3ee7`; `tools/remote-sim/Cargo.toml:13`
  pins `ratv` at the same commit (3 lines).
- `src/device/commands.rs:436-446` `Call::unsent_when_closed` is true for a call of one message
  and for a press. `exec_all` (`:461-473`) and `not_sent` (`:478-484`) use it: a first call that
  fails with `Closed` counts as not sent.
- `src/device/commands.rs:529-540`, the press arm of `Sender::exec`, reads
  `AppleTv::is_open(Protocol::Mrp)` before the press and after a `Closed` error. With
  `press_half_sent` (`:486-495`) it turns `Closed` into `Disconnected` when MRP was open before
  the press and is closed after it, because an MRP press could then have sent its key down. The
  test `a_press_is_half_sent_only_when_mrp_closed_during_it` (`:723-730`) covers the table.

ratv at `22809b4` (source read for this change; 12 commits after `26a3ee7`):

- `mrp::Client::press` (`crates/ratv/src/mrp.rs:1341-1377`) writes the button down and the button
  up into the outbox under one lock. It checks the connection and the outbox size before the
  first event and fails with `Closed` or `QueueFull` with nothing queued. An event that is too
  large removes what the call wrote. Its rustdoc says: "Both events are queued together, so both
  are sent or neither: when it fails, no event of the button was queued."
- The rustdoc of `AppleTv::press` (`crates/ratv/src/apple_tv.rs:881-902`) says "The two events
  are queued together, so both are sent or neither", for both protocols. The rustdoc of
  `Error::is_not_sent` (`crates/ratv/src/error.rs:589-591`) no longer names `press` as a call
  that can be sent in part.
- `hold`, `key_down` and `double_tap` are not changed.
- The other 11 commits change no source: they change comments, docs, examples, tests, CI and
  tool files. In `crates/ratv/src` the diff from `26a3ee7` touches 4 files: `mrp.rs` (the
  press), `apple_tv.rs` (rustdoc of the press), `error.rs` (rustdoc of the press and of
  `SendTimeout`) and `companion/client.rs` (one comment).

The ratv session reports no device run for the MRP press. The messages on the wire are the same
two messages in the same order.

## Goals / Non-Goals

Goals: build on ratv `22809b4`; remove the MRP rule of the driver, so that a press that fails
with `Closed` is always sent once more as the first call of a command.

Non-Goals: a second try for `hold`, the double tap, Control Center, the power calls or the
playback calls; a change of the rules of the second try.

## Decisions

### 1. The press arm calls `AppleTv::press` alone

`press_half_sent`, the two reads of the MRP state and the change of the error are removed. A
press that fails with `Closed` was not sent, over both protocols, so `not_sent` gets the error
of ratv as it is.

`Call::unsent_when_closed` stays, with `Call::one_message` `false` for a press: a press is two
messages, and the list of `one_message` names the calls that send one. The rustdoc of
`unsent_when_closed` says what to check on a ratv update: both `press` calls queue their two
events together, and `AppleTv::press` uses one protocol for a call.

Alternative, not taken: add `Call::Press` to `one_message` and remove `unsent_when_closed`. The
name and the test helper `sends_one_message` would then be wrong for a press.

### 2. `Call::ControlCenter` stays as it is

It is a press of the Power key in ratv. The owner chose on 2026-12-27 that it gets no second
try (`companion-press-resend`, design.md, Open Questions, 2).

### Bounds

None new. The second try is the one that exists: at most one per command, after 200 ms and a
new connect, and only when less than 10 s passed since the command came.

## Risks / Trade-offs

- [ratv changes how a press is queued] → The rustdoc of `Call::unsent_when_closed` says "check on
  each ratv update" and names what must hold.
- [The MRP press of ratv has a fault that no device run has shown] → The wire messages are the
  same as before; only the queue step changed. The next full sim run uses this pin.

Failure Mode Analysis (the reconnect of the connection to the Apple TV):

- [The connection closes before the press is queued, over Companion or over MRP] → `Closed`,
  nothing sent: sent once more after the reconnect.
- [The connection closes after the two events were written] → Over Companion `Disconnected`:
  not sent once more. Over MRP the call has returned `Ok`, because the Apple TV does not answer
  button events: the press may be lost, as before this change.
- [The reconnect fails, or takes longer than 10 s] → the rules that exist: the press is dropped
  with the log line of a command that is not sent once more.
- [The press is the second or a later call of a command] → `exec_all` counts only the first
  call as not sent: the command is not sent once more.

## Migration Plan

Verification target: the unit tests in `src/device/commands.rs` that stay (a press as the first
and as the second call, `Closed` and `Disconnected`, the list of `unsent_when_closed`); the full
check set of README.md, Development, with the default features, and the license, audit and deny
checks for both lock files. No remote-sim step and no step on the Remote: the case needs a
connection that closes in the same moment as a key press. The next full sim run (task 4.5 of
`ratv-26a3ee7-captions-and-app-check`) runs on this pin. No stored data changes.

## Open Questions

None.
