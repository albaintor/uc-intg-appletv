# Design

## Context

Current State Analysis, measured at commit `b9f958b` (`main`). See proposal.md - Why for the
motivation. The library lines are from `ucr-integration` at its pinned revision `e04c7f8`.

The library:

- The engine handles `enter_standby`, `exit_standby` and the command in order. It writes a change
  of the use of a device to a `watch` value at once (`engine/mod.rs:704`-`:722`, `Effect::Use`),
  before it gives the command to the lane task of the device (`engine/mod.rs:811`,
  `entity/worker.rs:247`). So the release and the wake are known before the handler runs.
- A request in standby ends the standby before the command is given to its handler
  (`engine/core.rs:2092`-`:2104`, `:1924`-`:1937`). This is the same order: release, wake, then
  the command.
- `Wanted` keeps what it has seen for each clone. `Wanted::released` (`device.rs:477`) returns at
  once when the device was released since the last call of that clone, also when the device is
  wanted again. `Wanted::woken` (`device.rs:455`) does the same for a wake.
- The library gives no order between the task that waits on `Wanted` and the handler.

The driver:

- All tasks run on one thread (`src/main.rs:44`-`:47`, `current_thread` in a `LocalSet`). The
  lane task of the library and the link are two tasks.
- All commands of the three handlers (media player, remote, select; `src/driver/handlers.rs:40`,
  `:97`, `:121`) go through `send_parsed` (`:163`), which queues the message with `actor.send`
  (`:169`) before its future runs. A hold and a release take the same path (`send_held`, `:151`).
  A refused command queues nothing. A browse (`:72`) and the voice handler
  (`src/driver/voice.rs:46`) send on their own paths.
- The link (`src/driver/link.rs`) has two clones of `Wanted` (`:141`-`:142`). Its loop is
  `biased` and handles the events of the actor first (`:150`). `release` (`:183`) sends
  `StandbyEnded` for a release with its wake after which the device is wanted (`:193`), else
  `Disconnect` (`:201`). `wake` (`:212`) sends `Connect`; without an open `Connect` it takes the
  releases so far as seen first (`:213`-`:215`). The start of the link is such a wake (`:146`).
- `Entities` (`src/driver/link.rs:50`) is the value that the manager gives to the link
  (`src/driver/manager.rs:700`-`:707`). `add_entities` (`src/driver/manager.rs:850`) makes the
  handlers. A restart after a panic makes a new actor and a new link; the entities and their
  handlers stay.
- The actor: `standby_ended` (`src/device/actor/mod.rs:870`) calls `stop_sends`
  (`src/device/actor/run.rs:169`), ends a kept hold whose run started, and then does what
  `Connect` does. `stop_sends` ends each long run that has started; a run that starts later
  reads the new count and is kept.

When the command reaches the actor before `StandbyEnded`: with both in one mailbox batch the run
has not started, and it is kept. When the actor polls the run before the `StandbyEnded` comes, the
run has started, and it ends after the steps that it has sent. The link is late for example when
events of the actor wait for it: it handles them first, and each update waits for the library.

Tests: `standby_end_ends_a_long_run_that_sends` (`src/device/actor/run.rs:4918`) and
`standby_end_ends_a_started_key_hold` (`:2598`) show that a started run and a started hold end at
a `StandbyEnded`. `standby_end_keeps_a_long_run_of_the_same_batch` (`:2474`) covers the command
and the `StandbyEnded` in one batch. No test had a link and a real command handler together with a
standby. The new test `standby_ended_comes_before_the_command_of_the_wake`
(`src/driver/link.rs`) has them, and fails: the actor gets `Command`, then `StandbyEnded`.

tools/remote-sim: the step `suspended_wake` stops the driver process, sends standby, wake and a
`send_cmd` with `repeat: 5`, and fails when the run of the wake is cut
(`tools/remote-sim/src/checks.rs:1667`, `RUN_CUT`).

## Goals / Non-Goals

**Goals:**

- The actor gets `StandbyEnded` before each command that a handler queues after the wake.
- The actor gets at most one `StandbyEnded` for a standby with its end, and exactly one while
  the link has an open `Connect`.
- A standby that goes on still gives `Disconnect`, and the rest of the link works as it does now.

**Non-Goals:**

- A change of the device actor or of its messages.
- A change of `ucr-integration` or of ratv.
- The voice handler and the browse: a `StandbyEnded` ends neither a voice session nor a browse,
  so their order with it does not matter. They take nothing from the gate.
- A command that the parse refuses: it queues nothing and takes nothing from the gate.
- A change of `tools/remote-sim`: the step `suspended_wake` has the case.

## Decisions

1. **A release gate that the link and the handlers share.** `ReleaseGate`
   (`src/driver/release_gate.rs`) holds one more `Wanted` of the device behind
   `Arc<std::sync::Mutex<..>>`; `CommandHandler` needs `Send + Sync`. `lock` locks it.
   `Locked::take_standby_end` reads `Wanted::get` first and polls `Wanted::released` only when the
   device is wanted. It is true when there is a release; the releases so far are then seen.
   `Locked::forget` takes the releases as seen without a result. This is the design of
   uc-intg-denonmarantz (commit `e555aa3`, its ADR 0073).
   - Alternative: the actor holds each command back for a short time after a wake. Rejected: a
     new time bound, and each press after a wake is late by it.
   - Alternative: the actor does not end a run that is younger than a short time. Rejected: a
     new bound, and the clock of the driver may not count the suspend.
   - Alternative: a standby number in the command and in `StandbyEnded`, so that the actor ends
     only older runs. Rejected: the handler still needs a shared value to know of a pending
     release, and the actor gets more code on the stop and hold paths.
   - Alternative: the link forwards the commands, so that one task orders both. Rejected: each
     command gets one more channel hop and waits while the link waits for the library.
   - Alternative: `ucr-integration` orders the release before the command. Rejected for this
     change: the driver can order the two with what the library gives.
2. **The handler holds the gate while it queues.** `send_parsed` holds the gate only for a
   command that it queues, sends `StandbyEnded` when `take_standby_end` is true, and then queues
   the command, all before its future runs. The lock is the order between the two tasks. A
   refused command does not touch the gate.
3. **The link asks the gate before it sends `StandbyEnded`.** `release` sends it only when
   `take_standby_end` is true. In both cases the link calls `forget_pair` and keeps its open
   `Connect`: `release` took the wake from its own clone, so the wake branch of the loop does not
   run for it.
4. **The log texts are fixed, because `tools/remote-sim` reads them.** The one that sends
   `StandbyEnded`, the link or a handler, writes the debug line
   `[<device id>] standby ended before it was seen, ending the runs that send`, which the link
   writes today. One function in `src/driver/link.rs` writes it for both, so the text stays one
   time in that file, where a test of the tool looks for it. The gate keeps the device id for
   the line. When a handler sent `StandbyEnded`, the link writes the debug line
   `[<device id>] the end of the standby was handled by a command`. The step `suspended_wake`
   fails on a line with ` not sent: `, `send_cmd stopped`, ` failed: `, ` not run: `, a closed
   connection, a connect, or the level WARN or ERROR; the second line has none of them.
5. **A handler takes no release while the device is not wanted.** While the standby goes on, the
   release stays in the gate. If the link looks first, it sends `Disconnect` from its own clones
   and forgets the releases of the gate (Decision 6). If a wake comes first, the first handler
   after it, or the link, finds the release in the gate.
6. **The link forgets the releases of the gate when it has handled them in another way:** when
   it sends `Disconnect`, and at a wake without an open `Connect`, which is also its start.
7. **The gate is a field of `Entities`.** `add_entities` makes it from `DeviceHandle::wanted`
   before the first entity is added and gives the handler of the media player, of the remote and
   of each select a clone. The link reads it from its entities, so `DeviceLink::new` keeps its
   signature. The three handler structs get a `gate` field, and `send`, `send_held` and
   `send_parsed` get the gate.
8. **The gate polls `Wanted::released` without the coop budget of the task**
   (`tokio::task::unconstrained`), with a helper `poll_once`. The four `now_or_never` calls of
   the link on `Wanted` (at `b9f958b`: `src/driver/link.rs:144`, `:184`, `:186`, `:214`) use it
   too. Reason: a Tokio future can answer `Pending` when the budget of the task is used up, also
   when its value is there; the handler runs in a lane task of the library that has done work
   before. `Wanted::released` waits on `watch::Receiver::wait_for`, which Tokio 1.55.1 wraps in
   `cooperative` (`tokio/src/sync/watch.rs:911`). The test
   `a_release_is_found_with_the_budget_used_up` fails with `now_or_never`.

The rule of Decisions 1 to 3, 5 and 6 is recorded in ADR 0034.

Points that were checked against the code:

- (i) A handler can send `StandbyEnded` while the link has no open `Connect`, for example before
  the start of a new link. The actor then ends the runs that send and each kept hold whose run
  started, and does what `Connect` does: it sets `want`, connects when
  it is disconnected, keeps a connection in the wait of a `Disconnect`
  (`standby_end_in_a_disconnect_wait_keeps_the_connection`) and keeps a running connect
  (`standby_end_keeps_a_running_connect`). The `Connect` of the link follows.
- (ii) A restart keeps the entities, so the new link gets the same gate, and its start forgets
  the releases of the gate.
- (iii) A command from before the standby whose handler runs after the wake gets `StandbyEnded`
  before it and is sent in full, as a command that waits in the actor is.
- (iv) `Wanted::get` and `Wanted::released` are two reads. All tasks run on one thread and the
  gate is not held over an `.await`, so the use cannot change between them.
- (v) A poisoned lock is used as it is: `Wanted` stores what it has seen in one step.

## Risks / Trade-offs

Bounds: none new. No queue, timeout, retry or poll interval is added.

Cost for each command: one lock that nothing else holds, one read of the `watch` value and one
poll of `Wanted::released`. Nothing is allocated (test `alloc_look_without_a_release`,
ADR 0022).

What the Remote user sees: a repeat, a sequence or a held button that wakes the Remote is sent in
full. The answers of the commands do not change.

Failure Mode Analysis (standby and wake, the actor and task lifecycle):

- [A run or a hold from before the standby goes on with nobody at the Remote] → the actor still
  gets one `StandbyEnded` for a standby with its end while the link has an open `Connect`, from
  the handler or from the link; test
  `standby_ended_comes_before_the_command_of_the_wake` and the actor tests of `StandbyEnded`,
  which pass as they are.
- [The actor gets two `StandbyEnded`, and the second one cuts the run of the wake] → the first
  one takes the release of the gate; tests `standby_ended_comes_before_the_command_of_the_wake`
  and `a_command_after_the_link_sends_no_standby_ended`.
- [A handler takes the release of a standby that goes on, and the Apple TV stays connected] → a
  handler takes nothing while the device is not wanted, and the link sends `Disconnect` from its
  own clones; test `a_command_in_a_standby_leaves_the_disconnect_to_the_link`.
- [Neither the handler nor the link sends `StandbyEnded`] → the gate keeps a release while the
  standby goes on and the link has not looked; test `a_release_without_a_wake_stays_in_the_gate`.
- [A normal wake after a long standby gets a `StandbyEnded`] → the `Disconnect` of the link
  forgot the release, which matters when the handler runs before the link sees the wake; test
  `a_command_after_a_standby_that_the_link_saw_sends_no_standby_ended`.
  It can still come while the link has no open `Connect` (point (i)): the actor then ends the
  runs that send and does what `Connect` does.
- [A kept hold repeats with nobody at the Remote] → the hold is the press that woke the Remote,
  and the release of the library ends it, as for each hold.
- [The lock blocks a command] → the gate is held for a few steps without an `.await`, and all
  tasks run on one thread.
- [A restart keeps a release in the gate, and the new actor gets a `StandbyEnded` that it does
  not need] → the start of the new link forgets the releases of the gate; test
  `the_start_of_the_link_takes_the_releases_of_the_gate_as_seen`. A new actor has no runs, so a
  `StandbyEnded` before that start ends nothing.
- [A refused command takes the release, and nobody sends `StandbyEnded`] → a refused command
  does not touch the gate (Decision 2); test `a_refused_command_leaves_the_release_to_the_link`.
- [The commands of several entities at one wake send several `StandbyEnded`] → all handlers of a
  device share one gate (Decision 7); test `the_commands_of_all_entities_send_one_standby_ended`.
- [A panic while the gate is held] → the next holder uses the lock as it is; test
  `a_poisoned_gate_is_used_as_it_is`.
- [A voice start that wakes the Remote takes no release] → the link sends `StandbyEnded` after
  it, as it does now; the voice session goes on (living spec `remote-presence`).

## Migration Plan

Nothing to migrate: no stored data changes. Verification target: the tests of the link with a
fake actor and the real command handlers behind a `TestDriver` (`src/driver/link.rs`), the unit
tests of the gate (`src/driver/release_gate.rs`), the actor test
`standby_end_then_long_runs_are_sent_in_full` (`src/device/actor/run.rs`), and then
`tools/remote-sim --only suspended_wake` with a real Apple TV. Built with the default features,
without them and with `sensitive-logs`. No test on the Remote: the sim step stops the driver
process as the Remote does.

ADR 0019: this is not a case of the Apple TV or of tvOS. The order is between two tasks of the
driver, and a unit test shows it.

## Device results

2026-12-29, tvOS 27.3, remote-sim `--only suspended_wake` with the driver of this change, four
runs (tasks.md 4.1).

- In each run the command of the wake found the end of the standby first: the log had
  `standby ended before it was seen, ending the runs that send` and then
  `the end of the standby was handled by a command`. The repeat of the wake ran, with no
  `send_cmd stopped` line for it. The one `send_cmd stopped` line of each run is the run from
  before the second standby of the step, which the step expects to stop.
- Runs 2, 3 and 4 passed with 0 warnings. Run 1 failed on two WARN lines that came before the
  command of the wake: the Home press at the start of the step and the fetch of the app icons got
  no answer from the Apple TV in standby, and both ended with a timeout when the stopped driver
  ran again. The gate did its part in run 1 as in the other runs. Not checked: why the Apple TV
  did not answer in time in run 1 only.

## Open Questions

None. The maintainer decided on the release gate (Decision 1) on 2026-12-28.
