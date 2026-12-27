# Design

## Context

Current State Analysis, measured at commit `ebf7682` (`main`). See proposal.md - Why for the
motivation.

The second try of a command:

- `src/device/commands.rs:447-459` `exec_all` runs the calls of a command in order. When the
  first call fails, `not_sent` (`:463-469`) decides whether nothing was sent: always for
  `NotConnected`, and for `Closed` only when the call sends one message (`Call::one_message`,
  `:412-433`).
- `Call::one_message` is `false` for `Call::Press`. Its test helper `sends_one_message`
  (`:671-723`) lists the press under "more than one message", and the test
  `only_surely_unsent_runs_are_sent_again` (`:637-666`) says "a press can have sent its key down".
- `src/device/actor/run.rs:1000-1002` `sends_again` sends a command once more when nothing was
  sent (`unsent`), a new connection can help, it is the first try and less than 10 s
  (`COMMAND_MAX_WAIT`) passed. `run.rs:1466` is its only caller outside tests.
- `src/device/commands.rs:503` `Sender::exec` sends a press with `AppleTv::press`. A press is
  planned at 4 places (`:110`, `:115`, `:148`, `:149`): the keys of the remote entity and of the
  media player, play/pause as a key, volume up and volume down.

So a press that fails with `Closed` as the first call is not sent once more.

ratv at `26a3ee7` (rustdoc and source, read for this change):

- `AppleTv::press` (`crates/ratv/src/apple_tv.rs:881-902`) picks the protocol at the call. A key
  goes over Companion, unless only MRP is open or the key has no Companion code (`route`,
  `:752-774`, and `key_route`, `:776-787`). When both are closed it takes Companion.
- Companion `press` (`crates/ratv/src/companion/client.rs:2431-2470`) queues the key down and the
  key up under one lock. The rustdoc says: "The device gets no event when the call fails with
  `Error::Closed`, `Error::QueueFull` or `Error::SendTimeout`". `Closed` comes when the
  connection is closed at the call, or closes while both events are still in the outbox
  (`wait_press`, `:2535-2566`). After the events left the outbox, a close gives `Disconnected`.
- MRP `press` (`crates/ratv/src/mrp.rs:1343-1347`) sends the key down and then the key up, each
  with its own queue call. Each fails with `Closed` exactly when the connection is closed at that
  moment (`queue_encoded`, `:1111-1144`), and then queues nothing. So `Closed` from an MRP press
  means: the key down was not queued, or the key down was queued and the key up was not.
- `Error::is_not_sent` (`crates/ratv/src/error.rs:588-590`) names the MRP press as a call that
  can fail after it sent a part.
- A client that closed does not open again: `is_connected` is "true until the connection closes".
  A reconnect gives a new handle (`connect_missing`), and a `Sender` keeps one handle for its run.

No device fact is needed: the rule rests on the queue of ratv, which the tests of ratv cover.

## Goals / Non-Goals

Goals: a key press that the Apple TV surely did not get is sent once more after the reconnect.

Non-Goals: a second try for `hold`, the double tap, Control Center, the power calls or the
playback calls; a change of the rules of the second try (one time, 200 ms, 10 s); a change in
ratv.

## Decisions

### 1. A press that fails with `Closed` counts as not sent, except when MRP closed during it

The driver reads `AppleTv::is_open(Protocol::Mrp)` before the press. When the press fails with
`Closed`:

- MRP was not open before the press: nothing was sent. Over Companion the Apple TV gets both
  events or neither. Over MRP the key down fails on a closed connection, and then no key up is
  sent.
- MRP was open before and is still open after the press: nothing was sent. MRP gives `Closed`
  only on a closed connection, and a closed connection does not open again, so the error came
  from Companion.
- MRP was open before and is closed after: the press may have gone over MRP, with the key down
  queued. It counts as maybe sent.

The rule needs no copy of the route rule of ratv and no list of the keys that have a Companion
code.

Alternatives, not taken:

- Check that Companion is open before the press. It misses the main case, a connection that is
  already closed: Companion is then not open, and ratv still takes Companion when MRP is closed
  too. It also has a gap: Companion can close between the check and the call, and the press then
  goes over MRP.
- Call the Companion client of the handle directly. The driver would skip what `AppleTv::press`
  does besides the send (it ends the chain of seeks while paused), and would need the Companion
  code of each key, which ratv does not expose.
- Only the first case (MRP not open before the press). Simpler by one read, but it drops a press
  when Companion closes with the press still in its outbox while MRP is open.
- Make the MRP press of ratv queue both events together. Then every press would be "both or
  neither" and the driver would need no rule. This is a change in ratv, and it is reported to
  ratv; see Open Questions, 3.

### 2. The maybe-sent press gets the error `Disconnected`

`Sender::exec` turns the `Closed` of a press in the third case into `ratv::Error::Disconnected`.
ratv uses that error for a connection that closed after the request may have been sent, so
`not_sent` needs no new input: it treats `Closed` of a press as not sent, and `Disconnected` as
maybe sent, as for every call. Both errors map to the same error for the log
(`ServiceError::NotConnected`), so the log text of the case stays as it is.

`Call::one_message` keeps its meaning and stays `false` for a press. A new
`Call::unsent_when_closed` is true for a call of one message and for a press; `exec_all` uses it.

Alternative, not taken: a second result value from `Sender::exec` that says "not sent". It
changes the signature of the send step, which the tests of `exec_all` and `exec_run` use, for
one call.

### 3. Only `Call::Press`

`Call::ControlCenter` is a press of `Key::Power` in ratv and would follow the same rule. It is
not in the request, so it stays as it is; see Open Questions, 2. `Call::Hold`, `Call::ContextMenu`
(a hold), `Call::AppSwitcher` (a double tap) and the calls that try another way after an
error can be sent in part and stay as today.

### Bounds

No new queue, timer, cache or retry. The second try is the one that exists: at most one per
command, after 200 ms and a new connect, and only when less than 10 s passed since the command
came. A press reads one flag before the call and one more after a `Closed` error.

## Risks / Trade-offs

- [A key press is sent up to 10 s after the button was pressed] → The limit that every command
  of one message has today, and that a press on a device that is not connected has today.
- [ratv changes how a press is queued, and `Closed` no longer means "nothing sent"] → The rustdoc
  of `Call::one_message` and of `Call::unsent_when_closed` say "check on each ratv update".
- [A press with Companion and MRP open, where both close while the press waits in the Companion
  outbox, was not sent and still counts as maybe sent] → It is dropped, as today. The driver
  cannot tell this case from a key down that MRP sent.
- [MRP closes between the read of the flag and the key down] → Nothing was sent, and the press
  counts as maybe sent. It is dropped, as today.

Failure Mode Analysis (the reconnect of the connection to the Apple TV):

- [The connection closes while the press waits in the Companion outbox] → `Closed`, nothing
  sent: sent once more after the reconnect. When MRP was open and closes in the same moment, it
  is the third case of Decision 1: the press is not sent once more, as today.
- [The connection closes after the two events were written] → `Disconnected` from ratv: not sent
  once more. The Apple TV may have the press.
- [Only MRP is connected and it closes between the key down and the key up] → the third case of
  Decision 1: not sent once more.
- [The reconnect fails, or takes longer than 10 s] → the rules that exist: the press is dropped
  with the log line of a command that is not sent once more.
- [The second try fails too] → it is not sent a third time (`Start::again`).
- [The press is the second or a later call of a command] → `exec_all` counts only the first
  call as not sent: the command is not sent once more.

## Migration Plan

Verification target: unit tests in `src/device/commands.rs` (the table of the MRP states, a
press as the first and as the second call, `Closed` and `Disconnected`); the full check set of
README.md, Development, with the default features. No test runs the press arm of `Sender::exec`
itself (the two reads of the MRP state and the change of the error): the driver tests have no
fake Apple TV handle. No remote-sim step and no step on the Remote:
the case needs a connection that closes in the same moment as a key press, which a test on a
real Apple TV cannot time. No stored data changes.

## Open Questions

1. The rule of Decision 1 (MRP state before and after the press), or the simpler "MRP not open
   before the press" alone: answered 2026-12-27. The full rule.
2. `Call::ControlCenter` (a press of the Power key, only over Companion): answered 2026-12-27.
   It gets no second try; it is not in the request.
3. A report to ratv that an MRP press could queue both events together, so that the driver rule
   is not needed: answered 2026-12-27. The owner wants the report. The driver rule stays until ratv
   changes.
4. A press that waits for its second try can come up to 10 s late (for example a cursor key).
   The limit that exists for the other commands is kept.
