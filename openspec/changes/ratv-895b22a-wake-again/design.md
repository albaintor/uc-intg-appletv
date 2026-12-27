# Design

## Context

Current State Analysis, measured at commit `96192d5` (`main`). See proposal.md - Why for the
motivation.

The driver:

- `Cargo.toml:22` and `:52` pin `ratv` and `ratv-hap` at `22809b4`; `tools/remote-sim/Cargo.toml:13`
  pins `ratv` at the same commit (3 lines).
- The driver calls `turn_on` of ratv in 2 places:
  - `src/device/commands.rs:536`, `Call::TurnOn` in `Sender::exec`: for `on`, `toggle` and as the
    first call of a command for a sleeping Apple TV. `exec_run` (`src/device/actor/run.rs:1279`)
    runs the calls under `until_stopped` (`:1294`). A single command has no stop. A stop of a
    sequence or of a held button can drop the call while it waits before its Wake. There is no
    time limit around the call.
  - `src/device/actor/siri.rs:591`, in `start_awake` (`:572`): after a Siri start that failed
    with `SiriAsleep`. The call and the wait for the awake state run in a `select!` (`:604-609`)
    with the let go of the session and the limit `SIRI_WAKE_WAIT`, 15 s (`:36`), counted from
    the failed start.
- The driver sends no Sleep key by itself: `off` is `turn_off` (`src/device/commands.rs:537`).
- The library answers `voice_start` at once (`docs/ARCHITECTURE.md:742`). The Remote ends its
  connection when a command gets no answer in 10 s (said by the maintainer). The wake of a
  voice session runs after that answer, so this limit does not apply to it. The driver answers
  each other command when the actor has checked and queued it, before the run (ADR 0011), so
  the limit does not apply to `turn_on` either. A command waits at most 10 s for a connect
  (`COMMAND_MAX_WAIT`, `src/device/actor/mod.rs:70`).
- The library ends a voice session with `TIMEOUT` at the time limit of `voice_start`, 30 s when
  the Remote gives none (living spec `siri-voice`, "When Siri ends"). The value that the real
  Remote gives is not known yet (task 7.6 of `ratv-siri-asleep-and-endpoint`).
- `tools/remote-sim/src/checks.rs:7169-7184`, `sleep_in_standby`: waits 20 s after the driver
  closed its connection (`:7182`), because tvOS ignores an early wake. `siri_remote_wake` and its
  second try use it. The sim waits up to 30 s for `ready` on a sleeping Apple TV
  (`ASLEEP_READY_SECS`, `:7102`).
- `tools/remote-sim/src/checks.rs:1716`, `:1735` and `:1742`: `driver_on` and the `power` step
  wait 30 s for an on state of the media player. The `power` step sends `toggle` (off) right
  after the Apple TV is on and then `toggle` (on): the case in which tvOS ignored the first
  Wake. The media player shows `OFF` until the Apple TV reports another power state.
- `tools/remote-sim/src/checks.rs:3591` (`remote_toggle`, after its second `toggle`) and `:6397`
  (`sleep_clear_steps`, after its `on`) wait 15 s for an on state, each after a sleep.

ratv at `895b22a` (the diff from `22809b4` read on GitHub for this change; 3 commits):

- `c3f5bac` changes `crates/ratv/src/companion/client.rs`: after its Wake press, `turn_on`
  starts a task (`wake_again`) when the last power state is `Asleep`. The task waits 10 s
  (`WAKE_AGAIN_AFTER`) and presses Wake again when the state still reads `Asleep`, at most 3
  times (`WAKE_AGAIN_MAX`). It stops at an awake, screensaver or idle event, at a Sleep press or
  click that worked, at the next `turn_on`, when one of its presses fails, when the connection
  closes and when all clones are dropped. `turn_on` returns as before: after a wait of at most
  6 s and one press.
- A `turn_on` that fails at its Wake press, or whose future is dropped there, ends the presses
  of an older `turn_on` and starts none (ratv design.md of `turn-on-presses-wake-again`).
- `375ec88` changes an example. `895b22a` archives the ratv change. No other source changes.

Device results, tvOS 27.3:

- Driver, sim, ratv `22809b4`, 2026-12-27: the `power` step failed one time in a full run (a
  sleep 17 ms after an awake event, then a wake, no awake event for 35 s). `siri_remote_wake`
  with the voice start 5 s after the sleep: the Apple TV did not wake, and the session ended
  after 15 s
  with `Apple TV did not wake up in time for Siri` (design.md of
  `ratv-siri-asleep-and-endpoint`).
- ratv, reported by the ratv change and not checked here: a Wake that worked showed the awake
  state after 5.4 s to 8.9 s. With the change, 4 tries of "sleep right after an awake event,
  then `turn_on`": the first Wake was ignored in all 4; in 3 the first extra Wake woke the
  Apple TV (awake 15.5 s after the Wake of `turn_on`), in one the second (26.6 s). Without the
  change, one slow wake: awake 19.3 s after a Wake, with no second Wake.

## Goals / Non-Goals

Goals: build on ratv `895b22a`; a voice session waits long enough for one extra Wake.

Non-Goals: a wake retry in the driver; an error for an `on` that does not wake the Apple TV; a
change of the wait of ratv before a Wake; a wait that covers the second and third extra Wake.

## Decisions

### 1. `SIRI_WAKE_WAIT` is 25 s

The maintainer chose 25 s on 2026-12-27. The time from the failed Siri start to the awake state with
one extra Wake:

- The sleep start is not known (new connection): Wake at once, extra Wake after 10 s, awake
  5.4 s to 8.9 s after it: 15.4 s to 18.9 s.
- The sleep start is known: up to 6 s before the Wake, so up to 24.9 s. The full 6 s apply
  only to a voice start in the moment of the sleep, and the answers to the key presses add a
  little, so this worst case has no margin. A voice start 1 s or more after the sleep has it.

Alternatives, not taken:

- 15 s: the session fails each time the first Wake is ignored, 0.4 s or more before the Apple
  TV is awake.
- 20 s: does not cover a known sleep start with a voice start in the first 5 s of the sleep.
- 45 s: covers all 3 extra Wakes (6 s, 30 s and 8.9 s), but the user holds the button longer
  than the session time limit of the library (30 s).

### 2. No time limit around `turn_on`

Both call sites stay as they are. The answer to `on` does not wait for `turn_on` (ADR 0011), so
the 10 s of the Remote do not apply. `turn_on` returns after at most 6 s and one press, so the
next command runs as fast as today. The limit of `start_awake` (25 s) ends after `turn_on` has
returned, so it does not end the extra presses.

### 3. The sim step `siri_remote_wake` sends the voice start 5 s after the sleep

`sleep_in_standby` waits 5 s after the driver closed its connection. This is the case that
failed, so a run of the step can check the
extra Wake. tvOS can also take the first Wake at 5 s; the time to the awake state shows which
one woke the Apple TV (about 5.5 s: the first Wake; 15 s or more: an extra Wake). The wait for
`ready` (30 s) covers 25 s.

### 4. The sim waits 50 s for an on state after `on`

`driver_on`, the two waits of the `power` step, and the wait after the second `toggle` of
`remote_toggle` and after the `on` of `sleep_clear_steps` (15 s today) wait 50 s. With a known
sleep start the third extra Wake gives the awake state up to 44.9 s after the command (6 s,
30 s and 8.9 s).

### Bounds

- `SIRI_WAKE_WAIT`, 25 s: from the `SiriAsleep` error to the awake state, `turn_on` included.
  When it passes, the session ends with `SIRI_NOT_AWAKE`.
- Worst case for one voice session: the first start (10 s), the wake (25 s) and the second
  start (5 s), 40 s. The library ends the session with `TIMEOUT` at its time limit (30 s when
  the Remote gives none) before that; the abort that follows ends the wait.
- Extra Wake presses of ratv: at most 3 for each `turn_on`, the last one 30 s after its Wake.
  A new `turn_on` ends the presses of the `turn_on` before: its task sends nothing more and
  ends at its next check.

## Risks / Trade-offs

- [The user holds the voice button up to 25 s before the Remote listens] → Only when the first
  Wake is ignored. A normal wake takes about 5.5 s to 15 s.
- [The session time limit is under 25 s plus the time of the connect and the first start] →
  The library ends the session with `TIMEOUT` first. With the 30 s of the library this needs a
  connect and a first start of more than 5 s. The real Remote run reads the value that the
  Remote gives; a lower `SIRI_WAKE_WAIT` is a one-line change then.
- [A slow wake with a known sleep start, 6 s and 19.3 s, or the worst case of one extra Wake] →
  The session ends at 25 s with `SIRI_NOT_AWAKE`, a little before the Apple TV is awake. The
  next press of the voice button starts Siri at once.

Failure Mode Analysis (standby and wake, voice):

- [The Apple TV wakes only at the second or third extra Wake] → The session ends at 25 s with
  `SIRI_NOT_AWAKE`. ratv goes on, the Apple TV wakes after the error, and the next press of the
  voice button starts Siri at once.
- [The Apple TV never wakes] → 4 Wake keys in 30 s, then nothing more. `on` has answered OK and
  the media player stays `OFF`, as today.
- [The session is aborted or replaced while `turn_on` waits before its Wake] → The call is
  dropped: no Wake and no extra presses, as today.
- [The session is aborted or replaced, or a stop comes, during the Wake press of `turn_on`] →
  ratv still sends the Wake, and starts no extra presses.
- [An extra press gets an error answer] → ratv ends the extra presses.
- [The device is removed, the driver stops or the actor restarts during the extra presses] →
  The actor drops its handle, and the task of ratv holds none while it waits. So the
  connection closes, at once or after the press that runs, and the presses end.
- [The wake delays a try for a missing protocol] → The try is skipped while a Siri session
  runs, as today. A session can take up to 40 s before `Ready` (the first start, the wake and
  the second start) (30 s today, with the wait of 15 s). The session time limit of the library
  ends it before that.
- [The power state is not `Asleep` at the Wake, for example `Unknown`] → ratv starts no extra
  presses: one Wake, as today.
- [The Apple TV reads asleep while it is awake or wakes slowly] → Up to 3 extra Wake keys reach
  an Apple TV that is awake or waking. ratv reports that they had no effect (not checked
  here).
- [The session is aborted or replaced after `turn_on` returned] → The extra presses go on while
  the Apple TV reads asleep, so it can wake up to 30 s after the abort. Today it also wakes
  after such an abort when the first Wake works.
- [`off` during the extra presses] → `turn_off` presses Sleep, which ends them.
- [`toggle` during the extra presses] → After `on` or a command that woke the Apple TV first,
  the driver expects on and sends `turn_off`, as for `off`. After the wake of a voice session
  the media player still shows `OFF`, so `toggle` sends `turn_on`: a new Wake, and the extra
  presses start again.
- [Another remote puts the Apple TV to sleep after a Wake that worked, before the Apple TV
  reported awake] → It still reads asleep, so the next extra Wake wakes it again, at most 30 s
  after the `on`. Accepted: ratv cannot tell this sleep from a wake that was ignored. After an
  awake event the presses have ended, so a later sleep stays.
- [The connection closes during the extra presses] → ratv ends them. After the reconnect no
  Wake is sent until the next command.
- [The Remote goes to standby and the driver disconnects during the extra presses] → ratv ends
  them with the connection, so an Apple TV whose first Wake was ignored stays asleep, as today.
  Accepted: the driver disconnects in standby (ADR 0007), and a connection that stays open for
  the presses is not part of this change.
- [A stop drops a `turn_on` of a sequence before its Wake] → No Wake and no extra presses, as
  today.

## Migration Plan

Verification target:

- Unit tests: the tests of `start_awake` in `src/device/actor/siri.rs` read `SIRI_WAKE_WAIT`,
  so they hold for 25 s with no edit. No new unit test: the extra presses are in ratv, which
  tests them with 8 tests in `crates/ratv/tests/companion.rs`.
- The full check set of README.md, Development, with the default features, and the license,
  audit and deny checks for both lock files.
- remote-sim against the real Apple TV, dev profile, after the maintainer's yes: `--only power` 5
  times, and `--only siri_remote_wake` (voice start 5 s after the sleep). A try of
  `siri_remote_wake` in which the first Wake woke the Apple TV does not show the extra Wake:
  run it again. A try that ends with `Apple TV did not wake up in time for Siri` while the
  Apple TV wakes later needed the second extra Wake, which 25 s does not cover: run it again.
- No step on the Remote of its own. The real Remote run of `ratv-siri-asleep-and-endpoint`
  (task 7.6) runs on this pin and reads the session time limit.

No stored data changes.

## Device runs

Sim, Apple TV 4K (AppleTV18,1), tvOS 27.3, dev profile, commit `1eb9aa6`, 2026-12-27.

`--only power`, 5 runs (task 4.1): all 5 passed, each with 0 checks failed and 0 skipped. The
time from the second `toggle` (on), sent right after the asleep event, to the awake event in
the driver log:

- Runs 1, 2, 4 and 5: 14.3 s, 14.6 s, 14.9 s and 15.2 s. This is the wait of 6 s and a first
  Wake that worked.
- Run 3: 33.4 s. The first Wake was ignored. The time fits the second extra Wake (26 s after
  the command) and a wake of 7.4 s. The driver log has no line for an extra Wake at its log
  level, so which press woke the Apple TV is not shown. With one Wake and the sim wait of 30 s
  this run failed before.

`--only siri_remote_wake`, 2 runs (task 4.2), voice start 5 s after the driver closed its
connection. The first Wake was ignored in all 4 tries, and one extra Wake woke the Apple TV:

- Run 1, with no terminal: try 1 has `Apple TV is awake after 15531 ms`, `ready` after
  15674 ms and all 1040 ms of audio sent. Try 2 has `Apple TV is awake after 15511 ms`, and the
  session ended with `No audio from the Remote`.
- Run 2, with the maintainer at the terminal: passed, 0 checks failed, 0 skipped. Try 1:
  `ready` after 15621 ms, all audio sent, and Siri answered and showed the time. Try 2:
  `Apple TV is awake after 15693 ms`, the session ended with `No audio from the Remote`, and
  Siri was not open on the TV.

All awake times are about 0.5 s over 15 s, the wait before this change.

## Open Questions

None.
