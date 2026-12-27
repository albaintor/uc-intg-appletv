# Design

## Context

Current State Analysis, measured at commit `637570e`. See proposal.md - Why for the motivation.

The driver:

- `src/device/commands.rs:150` plans `Action::MuteToggle` as `Call::Mute(self.muted != Some(true))`
  and `:151` plans `Action::Mute(m)` as `Call::Mute(m)`. `Planner::muted` (`:85-87`) is the last
  set value until the device reports one; `:222` gives it to later actions of the same command.
- `Sender::exec` (`:541`) runs `Call::Mute` as `set_muted` of ratv and `Call::Press` (`:515`) as
  `press`.
- `Call::Mute` is in `Call::one_message` (`:413-434`). A `Call::Press` is not, but
  `Call::unsent_when_closed` (`:442-444`) is true for both: after `Closed` nothing of the call
  was sent, so a first call can be sent again.
- `src/device/actor/run.rs:28-36`: `plan` builds the `Planner` with
  `expected_mute.or(self.s.muted)`. `Expect::from_calls` (`:1351-1368`) reads the planned calls,
  and the end of `run_command` (`:1487-1490`) sets `expected_mute` when a `Call::Mute` ran.
- `expected_mute` (`src/device/actor/mod.rs:382-383`) is cleared at a close (`:597`), at each
  volume report (`:789`) and when MRP closes (`src/device/actor/connect.rs:517`).
- `Snapshot::muted` (`src/device/state.rs:287`) is copied from the volume report of ratv in
  `Snapshot::update_volume` (`:812-816`). The volume capabilities are not copied: no plan state
  has them.
- `src/entities/media_player.rs:216-223`: `change` sends `muted` from `Snapshot::muted`, at a
  volume change and at a connection change.
- The remote entity maps `MUTE_TOGGLE` with the media player mapping, so it gives the same
  `Action::MuteToggle` (`map_command`, `src/entities/remote.rs:367`, calls `named`,
  `src/entities/media_player.rs:549`).
- The driver presses `Key::Mute` nowhere: 0 uses in `src/`.
- A close keeps the snapshot: `close_for` (`src/device/actor/mod.rs:575-613`) does not clear the
  volume fields. `clear_protocol_state` for MRP (`src/device/actor/connect.rs:510-523`) clears
  them with an empty volume report.
- After a connect, the volume channel is read when it has changed, and at the latest after
  `FIRST_STATE_WAIT` (`on_connected` and `first_state_wait`, `src/device/actor/connect.rs`). Until
  then the snapshot has the volume fields of the connection before.
- `run_command` logs the planned calls at debug level: `[<name>] <command> -> [<calls>]`
  (`src/device/actor/run.rs:1437`).

ratv at `22809b4` (source read for this change):

- `Volume::capabilities` (`crates/ratv-mrp/src/volume.rs:27`) is `None` until the device sends
  the flags. `VolumeCapabilities::MUTE` is `0x8` (`:62`).
- `AppleTv::set_muted` (`crates/ratv/src/apple_tv.rs:1759-1762`) fails with
  `VolumeNotAvailable` only when the volume state says `available` false (`check_volume`,
  `:1767-1785`). Else it queues the MRP message and does not wait for an answer. With HDMI-CEC
  `available` is true, so `set_muted` is sent and nothing is logged as an error.
- `Key::Mute` (`:198-204`) is Companion code 18, or the MRP button `Mute`. `key_route`
  (`:778-787`) takes Companion first.

Device evidence: a run of the sim step `mute_key` on 2026-12-27, tvOS 27.3, ratv `22809b4`,
audio over HDMI-CEC:

- The volume state was the same the whole run: `available` true, `capabilities` 1 (the relative
  flag only, no mute flag `0x8`), `level` none, `muted` false.
- `mute` of the media player through the driver: answer code 200, the sound kept playing.
  `unmute`: code 200, no change.
- `Key::Mute`, press 1: the sound stopped. Press 2: the sound came back.
- The Apple TV reported `muted` false after every command, also while the sound was off.
- Not checked: whether ratv sent or refused `set_muted` in that run, and which protocol carried
  the key. By the ratv source above, `set_muted` is sent when `available` is true, and no error
  is logged.

## Goals / Non-Goals

Goals: with volume capabilities that lack the mute flag, the mute toggle of both entities
changes the sound, also as the first command of a new connection, and the Remote gets no mute
state that the Apple TV cannot report.

Non-Goals: a change of `mute` and `unmute`; a change with the mute flag, or with capabilities
that stay unknown; a mute state that the driver keeps itself; a way to read the real mute state of the TV or
receiver; a change of the volume features or of the volume control sensor.

## Decisions

### 1. Only the mute toggle presses the Mute key

`Planner::plan` gives `Call::Press(Key::Mute)` for `Action::MuteToggle` while
`Snapshot::mute_key` is true, else `Call::Mute` as before. `Action::Mute` is not changed. The
maintainer chose this on 2026-12-27. Alternative: `mute` and `unmute` press the key by a
guessed state. Rejected: the key is a toggle, so a wrong guess turns `mute` into an unmute.

Two toggles in one command are two presses. The plan needs no state for them: the key is a
toggle.

### 2. The capabilities reach the plan as one flag of the snapshot

`Snapshot::mute_key` is true while the last volume report has capabilities and they lack
`VolumeCapabilities::MUTE`. `Snapshot::update_volume` sets it from each report, and marks the
volume group when it changes. The rule does not read `available`: the maintainer's rule names
only the capabilities. Alternative: a field of `Planner` that the actor fills from the volume
channel. Rejected: `change` of the media player (decision 3) needs the same fact, and a
snapshot flag is tested without an actor.

The flag at a close:

- A connection close keeps it, as it keeps `Snapshot::muted` and the other volume fields:
  `close_for` has no code for it. The first volume report of the next connection sets it
  again. If a close cleared it, the attributes that the driver sends at the next connect would
  have the old `muted` of the Apple TV, which is false also while the sound is off.
- An MRP close ends it: `clear_protocol_state` copies an empty volume report, which has no
  capabilities. It also clears `Snapshot::muted`, so no `muted` is sent.

### 3. No `muted` attribute while the rule holds

`change` of the media player leaves `muted` out while `Snapshot::mute_key` is true, as it does
for an unknown value: the Remote keeps what it has. `Snapshot::muted` stays the value of the
Apple TV. The driver keeps no mute state of its own. The maintainer chose this on 2026-12-27:
neither HDMI-CEC nor the Apple TV gives a mute state, and the Mute key toggles without one.

When the flag goes off with a report that has the mute flag, `update_volume` marks the volume
group, so `muted` of the Apple TV is sent also when its value is the same.

Alternatives:

- Show `Snapshot::muted`. Rejected: the Apple TV reports false also while the sound is off.
- A guess that changes with each Mute key press of the driver. Rejected by the maintainer: it
  is wrong after a mute by another remote or by the receiver, and it ends at each close of the
  connection, which happens each time the Remote sleeps (ADR 0007).

### 4. Resend rules

`Call::Press(Key::Mute)` follows the rules of every press: it is not in `one_message`, and
`unsent_when_closed` is true, so a toggle that is the first call and fails with `Closed` is sent
again after the reconnect. The run is planned again then, with the flag that the snapshot has
at that time.

### 5. The sim step `mute_key` also sends `mute_toggle`

The step sends `mute_toggle` two times through the driver. Then it checks the first toggle on a
new connection (Risks, the first risk): it sends `enter_standby`, so the driver closes its
connection, then `exit_standby` and `mute_toggle` with no wait for the connect, and one more
`mute_toggle`. For both it logs the planned calls from the driver log line
`] mute_toggle -> ` and asks whether the sound changed.

The state check of the sim compares `muted` of the media player with the Apple TV. It leaves
this out while the capabilities of the second connection are known and lack the mute flag: the
driver sends no `muted` then.

### 6. The first mute toggle of a connection waits for the volume capabilities

The device run showed a `mute_toggle` that was planned before the capabilities were known
(Device runs, task 3.2). The maintainer chose on 2026-12-27: such a toggle waits for the first
capabilities, at most 1 s, and then decides. Capabilities without the mute flag: one press of
the Mute key. Else: set mute, as before. If a device shows that the wait takes about 1 s or
more, the maintainer chooses another fix. So the wait writes one debug log line with its time
and its choice: `mute_toggle: waited <n> ms for the volume capabilities, got <capabilities>:
press the Mute key`, or `: set mute` at the end. The line has no device name: the code that
runs a call does not know it. It follows the line with the planned calls.

Where the wait runs:

- The plan is made in the actor, which must not wait. The calls run in `Sender::exec`, in a
  spawned future that has the ratv handle. So the wait is in a call of its own,
  `Call::MuteToggle(bool)`, with the value for set mute. `Sender::exec` runs it with
  `mute_key_after_wait`: it reads the volume channel of the open MRP client, waits at most
  `CAPABILITIES_WAIT` (1 s) until the channel has capabilities, and then presses `Key::Mute`
  or calls `set_muted`. ratv waits for the volume state in the same way
  (`check_volume`, `crates/ratv/src/apple_tv.rs`).
- The call reads the channel, not the snapshot. So capabilities that the channel has, but that
  the actor has not copied yet, count. With known capabilities the call decides at once.

When the plan uses the call:

- `Planner::plan` gives `Call::MuteToggle` for `Action::MuteToggle` when `Snapshot::mute_key`
  is false and `Planner::volume_due` is true. The order of the rules is: the Mute key rule
  (press, no wait), then `volume_due` (the call that waits), then set mute.
- The actor sets `volume_due` (`AppleTvActor::volume_due`): the handle has a volume channel,
  and got it less than `FIRST_STATE_WAIT` (1 s) ago (`volume_at`, set in `on_connected`). The
  actor has a volume channel only while MRP is open.
- Without MRP there is no volume channel, so the plan is `Call::Mute` and nothing waits, as
  before. When MRP closes between the plan and the run, the call does not wait and sets mute,
  which fails as before.
- The time limit of `volume_due` is there for an Apple TV that never reports capabilities:
  without it, each toggle would wait 1 s. Not checked: whether such an Apple TV exists. After
  that time the actor uses the volume state as it is also for the attributes
  (`first_state_wait`).
- A flag that is kept from the connection before (decision 2) still gives a press at once.

What stays the same:

- The value for set mute is `self.muted != Some(true)`, as for `Call::Mute`, and a later toggle
  of the same command sees it. `Expect::from_calls` reads the value of both calls, so
  `expected_mute` is set as before when the call sets mute. After a press of the Mute key the
  value is not read: the Mute key rule is on then, and each volume report, each close and an
  MRP close clear it.
- `Call::one_message` is false for the call: it can be a press. `Call::unsent_when_closed` is
  true: the wait sends nothing, set mute is one message, and a press is unsent after `Closed`
  (decision 4). So a first call that fails with `Closed` is sent again, and planned again.
- A held `mute_toggle` runs once (`HoldKind::Once`), so no repeat sends the call again. In a
  sequence or with a repeat count, each toggle is its own call. `Sender` lets only the first
  one wait, so a command waits at most 1 s.
- The wait holds the command lock like every running command, and the actor is not blocked.
  1 s is less than the 5 s that ratv waits for an answer, than `DISCONNECT_WAIT` (2 s) and
  than `COMMAND_MAX_WAIT` (10 s). `set_muted` of ratv waits for the volume state until 1 s
  after the MRP connect. After a full wait of the driver, that time is over.

Alternatives:

- The actor waits before it plans. Rejected: the actor would need a new waiting state for a
  command, next to the wait for the connect and for the MRP join.
- The snapshot keeps "capabilities not known" as a third state. Rejected: the plan would still
  need to know whether MRP is open, and the snapshot can be older than the channel.
- Every mute toggle is the new call. Rejected: the plan and its log line would change for
  every Apple TV, also where nothing is wrong.

### Bounds

One flag of the snapshot. A command waits at most 1 s (`CAPABILITIES_WAIT`) for the volume
capabilities, and only when it is planned in the first second (`FIRST_STATE_WAIT`) after the
handle got its volume channel.

## Risks / Trade-offs

- [The first `mute_toggle` on a new connection is planned before the volume capabilities are
  read, so it sets mute and the sound does not change. Example: the mute button pressed on a
  sleeping Remote] → Seen on a device (Device runs, task 3.2). Handled by decision 6: the
  toggle waits for the capabilities. Not checked on a device: the fix, and how long the wait
  takes (task 4.7). The first connect after a driver start and an MRP close use the same code
  and stay not checked on a device.
- [The capabilities come later than 1 s after the toggle, or later than 1 s after the handle
  got its volume channel] → The toggle sets mute, and the sound does not change with HDMI-CEC.
  The debug log line shows the wait. The maintainer then chooses another fix. Not checked: the
  time on a device (task 4.7).
- [An Apple TV that can set mute gets a `mute_toggle` in the first second of a connection] →
  The toggle waits until the capabilities come, at most 1 s, and then sets mute. Not checked:
  how long that takes on a device.
- [The Apple TV reports `muted` before it reports the capabilities] → The driver sends that
  `muted` to the Remote, and the Remote keeps it. The same can happen at each new connection:
  a volume report without capabilities ends the rule until the capabilities come. Not checked:
  the order of these reports on a device.
- [The rule starts while the Remote shows `muted` true, for example after a change of the audio
  output] → The Remote keeps `true`, because the driver sends no `muted` then. Accepted; not
  seen on a device.
- [The mute control of the Remote sends `mute` or `unmute`, not `mute_toggle`] → Nothing
  happens with HDMI-CEC. Not checked: which command the media player widget and a mapped
  button of the Remote send. Task 3.3 checks it.
- [After a connection close, the kept flag is old until the first volume report: the audio
  setup can have changed] → A toggle in that time presses the Mute key. Not checked: what the
  Mute key does on an Apple TV that can set mute.
- [An Apple TV without volume control reports capabilities without the mute flag] → The toggle
  presses the Mute key and no error is logged. No device has shown what the capabilities are
  without volume control; not checked.
- [The Remote shows no mute state with HDMI-CEC] → Accepted by the maintainer. README.md lists
  the limit. Not checked: what the Remote shows for a media player that never got `muted`.
- [Over MRP a press is only queued, so `Ok` does not prove that the Apple TV got it] → Keys go
  over Companion when it is open, where the press is answered.

Failure Mode Analysis (the connection to the Apple TV and its reconnect):

- [The connection closes while the rule holds] → The flag stays in the snapshot. No `muted` is
  sent at the next connect. A toggle at the next connect presses the Mute key until the first
  volume report sets the flag again.
- [MRP closes and Companion stays] → The empty volume report ends the rule. The toggle sets
  mute, which fails without MRP, as before.
- [MRP opens again] → The flag is off until the first volume report with capabilities.
- [Companion connects while MRP stays] → No change: the volume state is from MRP.

## Migration Plan

Verification target: unit tests (default features) for the plan with and without the mute flag
and with unknown capabilities, for `mute` and `unmute`, for the flag (volume reports, a close
and an MRP close) and for the attribute (left out while the rule holds, sent when it does
not), and for the wait (the plan with and without `volume_due`, known capabilities, capabilities
that come in the wait, none in the wait, a closed channel). Then one run of the sim step `mute_key` against an Apple TV with audio over HDMI-CEC,
with the approval of the maintainer: the first `mute_toggle` stops the sound and the second
brings it back; the same for the first `mute_toggle` after a wake of the Remote, where the log
shows which call was planned. No stored data changes. A rollback reverts the commit.

## Open Questions

- Does the first `mute_toggle` after a connect need a fix (Risks, the first risk)? Answered by
  task 3.2: yes. Decision 6 is the fix.
- Is the wait of decision 6 short enough on a device? Task 4.7 gives the time. It blocks no
  other task.

## Device runs

Run of 2026-12-27, remote-sim `--only mute_key`, tvOS 27.3, audio over HDMI-CEC. The volume
state was the same after each command: `available` true, `capabilities` 1, `muted` false.

- Task 3.1: `mute_toggle` through the driver stopped the sound, and the second `mute_toggle`
  brought it back. `mute` and `unmute` did nothing, as in the probe.
- Task 3.2: the risk is real. `mute_toggle` was sent 4 ms after `exit_standby`; the full
  connect came 212 ms after `exit_standby`. The driver planned `[Mute(true)]`, and the sound
  kept playing. The driver log of the run has the plan 65 microseconds after its line
  `MRP connected`. The second `mute_toggle`, 7 s later, was planned as `[Press(Mute)]`. So the
  rule was off when the first command after the connect was planned, although the flag is kept
  at a connection close. Not checked: which volume report turned the flag off, and how long
  after the connect the capabilities came.

Second run of 2026-12-27 with the wait (task 4.7), same setup, dev build of the driver:

- `mute` and `unmute` did nothing. `mute_toggle` two times and the Mute key two times turned
  the sound off and on.
- The first `mute_toggle` after the standby and the wake was planned as `[MuteToggle(true)]`,
  0.2 ms after the line `MRP connected`. The driver waited 19 ms for the volume capabilities,
  got capabilities 1 and pressed the Mute key. The sound went off. The second toggle was
  planned as `[Press(Mute)]` and the sound came back.
- The log line of the wait has the device name from the log span.

Real Remote, 2026-12-27 (task 3.3): Remote 3, driver `0.0.4-pre05g96192d5` installed on the
Remote, tvOS 27.3, audio over HDMI-CEC.

- The maintainer pressed mute two times; the sound went off and came back.
- Both presses came as `mute_toggle`. The first one, right after a wake of the Remote, was
  planned as `[MuteToggle(true)]`, waited 36 ms for the volume capabilities, got capabilities 1
  and pressed the Mute key. The second one was planned as `[Press(Mute)]`.
- Not noted: which control of the Remote sent each press. No `mute` or `unmute` command came.
