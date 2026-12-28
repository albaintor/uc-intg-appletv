# Design

## Context

Current State Analysis, measured at commit `43dd0cf` (`main`). See proposal.md - Why for the
motivation.

The driver:

- `src/driver/voice.rs:39`, `relay`: the voice handler. It sends `VoiceStart` to the actor, waits
  for `SiriEvent::Ready` (`:65-68`), calls `ready()` of the library (`:69`) and then puts each
  chunk in the audio queue that came with `Ready` (`:72-98`). An end event of the actor ends
  the handler at each of these points. The handler does not read the time limit of the session.
- `src/device/mod.rs:207`, `VoiceStart`: the token, the session id and the event sender (3
  fields).
- `src/device/actor/siri.rs:319-345`, the session future: waits for the connect and for the
  session before, calls `start_awake` (`:336`), then makes the audio queue of `SIRI_QUEUE`
  chunks (256, `:26`, `:342`), sends `Ready` with it (`:343`) and runs `relay_audio` (`:344`).
- `src/device/actor/siri.rs:573`, `start_awake`: the first Siri start; on `SiriAsleep` the wake
  and the wait for the awake state in a `select!` (`:605-610`) with the let go of the session
  and `SIRI_WAKE_WAIT`, 25 s (`:37`), counted from the failed start; then the second start.
  A wait that passes ends the session with `SIRI_NOT_AWAKE` (`:40`, `:625`).
- `src/device/actor/siri.rs:411`, `relay_audio`: sends the chunks of the queue to Siri until the
  sender is dropped, an abort, a let go of the session, 10 s with no audio
  (`SIRI_AUDIO_TIMEOUT`, `:23`), a Menu key press that ended Siri, or the end of listening on
  the Apple TV, which counts only after the first chunk was sent (`:435-441`).
- A session that sent no chunk ends with `No audio from the Remote` (`:678-684`).
- So the audio queue does not exist during the wake, and the Remote gets `ready` only after
  the second start.

The library at the pinned commit `ae9b67e` (source read for this change):

- `voice/session.rs:150`, `VoiceSession::timeout`: the time limit of the session, the
  `timeout` of `voice_start` or 30 s. It counts from the start of the task of the session
  (`:325`, `:351`). At the limit the library drops the handler and reports `TIMEOUT` with
  `the voice command took too long` (`:351-353`). After a standby of the Remote the code of the
  handler starts later than that task: it waits for the next report of the device connection
  (`:318-324`).
- `voice/session.rs:21`: 64 chunks wait for the handler. A chunk that finds this queue full
  ends the session (`engine/mod.rs:788-790`). The end of the audio is an item of the same
  queue (`engine/core.rs:1708-1710`).
- `ready()` sends the assistant event `ready` (`voice/session.rs:186`). Audio that the Remote
  sends before it waits in the queue of 64.

ratv at the pinned commit `895b22a` (source read for this change):

- `crates/ratv/src/companion/siri.rs:142`, `start_siri`: when the last power state is asleep, it
  clicks the Siri key, sends no `_siriStart` and fails with `SiriAsleep` (`:187`).
- `crates/ratv/src/companion/siri.rs:508-558`, `send_events`: Siri audio over Companion goes
  out as one event of 5 packets of 20 ms (`:14`, `:16`) every 100 ms. An event that is late does
  not make the next ones faster. So audio that waited reaches Siri at the pace of speech, not
  faster.

The real Remote, run of 2026-12-27 (Remote 3, driver `0.0.4-pre05g96192d5`, tvOS 27.3; design.md
of the archived change `2026-12-27-ratv-siri-asleep-and-endpoint`, and the log of that run):

- `voice_start` has `timeout: Some(15)`.
- Apple TV awake: `ready` 6 ms after `voice_start`; sessions of 4 and 11 chunks, 12800 and
  35200 bytes. So a chunk of the Remote is 3200 bytes, 100 ms.
- Apple TV asleep, two tries: `ready` 5.44 s and 8.80 s after `voice_start`. The Remote sent no
  audio and no end after `ready`. Both sessions ended at 15 s with `TIMEOUT`.

The sim: `tools/remote-sim/src/checks.rs:7125` `siri_asleep` and `:7210` `siri_remote_wake` wait for
`ready` (up to 30 s, `:7116`; try 2 of `siri_remote_wake` does not wait) and then send the speech in
chunks of 64 ms (`:6698`). `voice_start_params` (`:7508`) sends no `timeout`, so the time limit is
30 s. `siri_remote_wake` starts 5 s after the driver closed its connection, when tvOS can ignore the
first wake key; in the 4 tries of 2026-12-27 the Apple TV was awake after about 15.5 s.

The reason for the rule "The Remote records only after the Siri start" is in design.md of the
archived change `2026-12-19-siri-voice`: audio that comes before the handler reads it "would
only fill the library queue of 64 chunks while Siri starts, and the session would end with an
error". That reason does not hold when the handler reads the audio into the queue of 256 during
the wake.

## Goals / Non-Goals

Goals: speech during the wake of a sleeping Apple TV reaches Siri; the driver's own error text
shows on the Remote when the Apple TV does not wake in time.

Non-Goals:

- `ready` before the connect has ended. Speech in the wait for the connect is still lost. In
  the run on the real Remote the connect and the first start took about 30 ms together.
- `ready` before the first Siri start of an Apple TV that is awake.
- Audio that reaches Siri faster than the pace of speech. That needs a change of ratv.
- A change of `SIRI_AUDIO_TIMEOUT`, of the end of listening or of the session over MRP.

## Decisions

### 1. `Ready` is sent when the first start fails with `SiriAsleep`

The session future makes the audio queue before `start_awake`. `start_awake` calls a hook once,
after the first start failed with `SiriAsleep` and the session may still start, before the wake
key: the hook sends `Ready` with the sender of the queue. When the first start works, the
future sends `Ready` after it, as today. `relay_audio` then reads the same queue.

The handler needs no new state: it calls `ready()` and moves the chunks into the queue. An end
event during the wake ends it, as today.

Alternatives, not taken:

- `Ready` at once for each session. The maintainer chose the asleep case only on 2026-12-27.
  It would also show `ready` before errors such as "Siri is off".
- `Ready` when the last power state reads asleep, before the first start. The first start
  clicks the Siri key, as the iPhone remote does, and it is the check that ratv offers.
- A second store for the audio of the wake. The queue of 256 is already bounded and owned by
  the session future.
- The audio wait of Siri over MRP. ratv keeps that audio inside its MRP Siri, after an MRP
  start. The asleep error comes from Companion, and ratv does not try MRP then.

### 2. The kept audio is the audio queue; no new bound

On the Remote the time limit is 15 s, so a session has at most 150 chunks of 3200 bytes
(480 kB). 256 chunks of the Remote are 25.6 s. The chunks are the buffers of the library; the
driver copies nothing.

### 3. The kept audio goes to Siri at the pace of speech

The maintainer chose on 2026-12-28 to build on ratv as it is. Siri hears the question late by
the time of the wake. A question of length L that was spoken from the start has reached Siri at
about the awake time plus L. With the wakes seen (5.4 s to 8.9 s) and the 15 s of the Remote,
a question of up to about 6 s fits when the button is let go after it. A user who holds the
button: Siri gets the question, then the silence, and the end of listening ends the session,
about 1 s to 2 s after the question.

Alternative, not taken now: a faster send of audio that waited. It needs a change of ratv and
device evidence that Siri takes it (ratv ADR 0039). The maintainer asks ratv only if the
device runs show `TIMEOUT` in real use.

### 4. An end of the audio during the wake does not end the wake

The handler drops the sender at the end of the audio. The future does not look at the queue
during the wake. After the second start `relay_audio` sends the kept chunks and then ends Siri,
with no wait.

When the Apple TV is awake, the sender is dropped and the queue is empty, the future does not
start Siri. The check is in the wake path only, after the last check that the session may
start and before the second start. The session ends as a session with no audio
(`No audio from the Remote`, and no error when it was replaced or aborted), with a result of
its own, not `SiriRun::Sent`. Today Siri opens and closes on the TV in this case.

Alternative, not taken: end the wake at once when the audio ends with no chunk. It needs a read
of the queue during the wake, and the wake key is sent by then.

### 5. The wake ends 2 s before the time limit of the session

`VoiceStart` carries the time at which the session ends: the start of the handler plus
`VoiceSession::timeout`. The wait in `start_awake` ends at the earlier of `SIRI_WAKE_WAIT` after
the failed start and `SIRI_WAKE_MARGIN` (2 s) before the end of the session. Both end the
session with `SIRI_NOT_AWAKE`.

On the Remote: 13 s after `voice_start`. With no `timeout` (30 s): 25 s after the failed start,
as today. The second wake key of ratv comes 10 s after the first, so on the Remote it helps
only when the Apple TV is then awake in under 3 s. The wakes seen took 5.4 s or more: a first
wake that tvOS ignores ends the session on the Remote with `SIRI_NOT_AWAKE`. The Apple TV still
wakes, and the next press starts Siri at once.

When ratv knows the sleep start, it waits until 6 s after it before the wake key
(`WAKE_AFTER_SLEEP`). A voice start in the first seconds of a sleep on the same connection can
so be awake up to 14.9 s after the failed start: over the 13 s. The result is the same.

A session whose end is less than 2 s away at the failed start (a long wait for the connect or
for the session before): the Remote gets `ready`, no wake key is sent, and the session ends at
once with `SIRI_NOT_AWAKE`.

2 s: the time for the end event to reach the Remote before the library ends the session. It is
not enough for a question; a later awake state would only open Siri and end with `TIMEOUT`.

Alternatives, not taken: a fixed 12 s (a session with a longer limit, as in the sim, loses the
second wake key); 25 s as today (the Remote shows the `TIMEOUT` text).

### Bounds

- Kept audio: the 256 chunks of `SIRI_QUEUE`, no new bound. When they are full the handler
  waits, the 64 chunks of the library fill, and the library ends the session with an error, as
  today.
- `SIRI_WAKE_MARGIN`, 2 s: new. The wait for the awake state ends this long before the time
  limit of the session. When it passes, the session ends with `SIRI_NOT_AWAKE`.
- `SIRI_WAKE_WAIT`, 25 s, and `SIRI_AUDIO_TIMEOUT`, 10 s: no change. The 10 s count only while
  `relay_audio` runs, so not during the wake.

## Risks / Trade-offs

- [The Remote does not record when `ready` comes while it leaves standby, or sends nothing for
  a button that is let go early] → Not known: only the real Remote shows it (task 4.3). With
  the Apple TV awake, `ready` came 6 ms after `voice_start` and the audio came.
- [Siri does not take a question that it gets 5 s to 9 s after the start of the session, or
  cuts its start] → Not known; the sim steps of tasks 4.1 and 4.2 show it, with the answer of
  the maintainer whether Siri answered the question.
- [The user holds the button and speaks late, for example when Siri shows on the TV. The kept
  audio then starts with silence, and Siri can stop listening before the question] → Not
  known. Today this use works. Task 4.3 has one press for it; when it fails, the maintainer
  decides before the archive.
- [A button that is held until after the Apple TV is awake is not run on the device by the
  sim] → The unit tests cover the order of the audio. Task 4.3 has one held press on the real
  Remote.
- [A long question and a slow wake pass the 15 s] → The library ends the session with
  `TIMEOUT`, as today. See decision 3 for the ask to ratv.
- [The Remote shows that it listens while the Apple TV is still asleep, and the wake fails] →
  The user speaks and then gets `Apple TV did not wake up in time for Siri`. Today the user
  waits and gets `TIMEOUT`.

Failure Mode Analysis (standby and wake, voice audio streaming):

- [The session is aborted or replaced during the wake, with kept audio] → The wait ends at
  once, Siri is not started, the future ends and drops the queue with the audio, as the spec
  asks.
- [The connection closes during the wake] → The session ends with `SIRI_CLOSED`, after its
  `ready`. The handler sees the end event or the closed queue and returns.
- [The library drops the handler at the time limit during the wake] → Its guard sends
  `VoiceAbort`, as today.
- [The Remote sends audio and no end during a wake that fails] → The handler waits for a place
  only when 256 chunks are kept; the end event ends that wait (`queue_chunk`).
- [The end of listening of the session before comes during the wake] → Ignored before the
  first chunk, as today.
- [The Apple TV tells the end of listening while the kept audio is sent] → Siri ends and the
  rest of the audio is dropped, as today for audio that still waits.
- [The Remote sends nothing after `ready`, also no end] → Siri starts after the wake and ends
  after 10 s with no audio, or at the time limit, as today.
- [The second start fails after `ready`] → The session ends with the error of the start, as
  for a start that the Apple TV refuses after `ready` today.
- [The end time of the driver is later than the limit of the library] → The driver reads the
  end time when the code of the handler starts. After a standby of the Remote that is later
  than the start of the limit, by the wait for the device connection. The connect and the first
  start took about 30 ms in the run on the real Remote. When the wait is over 2 s, the library
  ends the session first, with `TIMEOUT`, as today.

## Migration Plan

Verification target:

- Unit tests in `src/device/actor/siri.rs` and `src/driver/voice.rs` (tasks.md, phase 1). The
  Siri of the fake Apple TV becomes a fake Siri that takes audio and records its chunks.
  Default features.
- The full check set of README.md, Development, also in tools/remote-sim.
- remote-sim against the real Apple TV, dev profile, after the maintainer's yes for each run:
  `--only siri_asleep` and `--only siri_remote_wake`. The sim sends the speech right after
  `ready`, which now comes before the wake, and the end after it: the normal use of the
  maintainer. The sim sends no `timeout` (30 s), so `siri_remote_wake` still covers the second
  wake key. The 15 s of the Remote are covered by a unit test and by the step on the Remote.
- One step on the physical Remote, with a build that the maintainer installs: the voice button
  on a sleeping Apple TV, speak at once, let go. Only the Remote shows whether it records
  after an early `ready`.

No stored data changes. A rollback reverts the commit.

## Results of the device runs

remote-sim against the real Apple TV (tvOS 27.3), dev profile, 2026-12-28, Auto mode. Each run
put the Apple TV to sleep right before the session. The sim sends no `timeout` (30 s).

| Run                         | `ready` after | Awake after | Audio               | End of the session                         |
|-----------------------------|---------------|-------------|---------------------|--------------------------------------------|
| `siri_asleep`               | 7 ms          | 14396 ms    | 17 chunks, 33280 B  | No error. Siri answered the question.      |
| `siri_remote_wake`, try 1   | 93 ms         | 15457 ms    | 17 chunks, 33280 B  | No error. Siri answered the question.      |
| `siri_remote_wake`, try 2   | not recorded  | 15426 ms    | none, end at 1.5 s  | `No audio from the Remote`. Siri not open. |

- `ready` came before the wake in each run, and Siri heard audio that was sent 13 s before the
  Apple TV was awake.
- Each wake took 14 s to 15 s. With the 15 s of the Remote the wait ends after 13 s (decision
  5), so such a wake ends with `Apple TV did not wake up in time for Siri`. The sim starts the
  session right after the Apple TV went to sleep, when tvOS can ignore the first wake key
  (Context). In the run on the real Remote the Apple TV was awake after 5.44 s and 8.80 s
  (Context). The step on the physical Remote shows which case is normal use.

The physical Remote with a build of this change, 2026-12-28, Auto mode. The Apple TV slept and
the Remote was in standby. Two presses: the voice button was held and the question was spoken
at once. Values from the exported log of the Remote:

| Press | `ready` after | Awake after | Audio                     | End of the session                     |
|-------|---------------|-------------|---------------------------|----------------------------------------|
| 1     | about 10 ms   | 5651 ms     | 16 chunks, 51200 B, 1.6 s | No error. Siri answered the question.  |
| 2     | about 12 ms   | 5526 ms     | 15 chunks, 48000 B, 1.5 s | No error. Siri answered the question.  |

- The Remote records after an early `ready`: the audio came 1.6 s after `voice_start`, about 4 s
  before the Apple TV was awake, and Siri heard the first word.
- Each wake took about 5.6 s, inside the 13 s of the wait. No `TIMEOUT` and no
  `Apple TV did not wake up in time for Siri`.
- Siri sent its endpoint about 1.4 s after the second start and the session ended. Siri did not
  stay open.
- Not pressed, by the maintainer's decision: an early let go (covered by the unit tests and by
  try 2 of `siri_remote_wake`), a question that is spoken only when Siri shows on the TV (the
  risk of a question after silence stays open), and a press with the Apple TV awake (that path
  has no change).

## Open Questions

None. What is not known is listed under Risks and is answered by the device runs.
