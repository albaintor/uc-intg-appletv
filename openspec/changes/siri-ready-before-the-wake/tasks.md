# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The driver

- [x] 1.1 `src/device/mod.rs`: `VoiceStart` carries the time at which the voice session ends; `VoiceStart::new` takes the time limit of the session
- [x] 1.2 `src/driver/voice.rs`: `relay` passes `VoiceSession::timeout` to `VoiceStart::new`; the module doc and the comment before the wait for `Ready` say that `Ready` comes before the wake of a sleeping Apple TV
- [x] 1.3 `src/device/actor/siri.rs`: the part of the session future from the Siri start to the end of the audio is a function over `SiriDevice`, so that tests run it with the fakes; it makes the audio queue before `start_awake`
- [x] 1.4 `start_awake` calls a hook once when the first start failed with `SiriAsleep` and the session may still start, before the wake key; the hook sends `SiriEvent::Ready`; when the first start works, `Ready` is sent after it
- [x] 1.5 The wait of `start_awake` ends at the earlier of `SIRI_WAKE_WAIT` and `SIRI_WAKE_MARGIN` (2 s) before the end of the session; both end with `SIRI_NOT_AWAKE`
- [x] 1.6 When the Apple TV is awake, the sender of the audio queue is dropped and the queue is empty, Siri is not started and the session ends as one with no audio
- [x] 1.7 Rustdoc of `SIRI_QUEUE`, `SIRI_WAKE_WAIT`, `SIRI_NOT_AWAKE`, `Wake::Late`, `SiriEvent::Ready`, `VoiceStart`, `start_awake` and `SiriRun` describes the code as it is
- [x] 1.8 Unit tests, `siri.rs`: the hook runs once and before `turn_on` for `SiriAsleep`; it does not run when the first start works, fails with another error, or the session was aborted in the first start
- [x] 1.9 Unit tests, `siri.rs`, with the paused clock: with a session end 15 s after the start the wait ends after 13 s with `SIRI_NOT_AWAKE` (fails without task 1.5); with a session end 30 s after the start it ends at `SIRI_WAKE_WAIT`; a session end less than 2 s away ends the wait at once, after the hook ran and with no `turn_on` call
- [x] 1.10 Unit tests, `siri.rs`, of the function of task 1.3, with a Siri of `FakeTv` that implements `SiriAudio` and records its chunks: chunks that are queued during the wake reach the fake Siri in their order after the second start, and chunks that come after it follow (fails without task 1.4); a dropped sender with kept chunks still starts Siri and ends it once; a dropped sender with no chunk starts no Siri and gives the result of a session with no audio; an abort during the wake starts no Siri and the chunks reach no Siri; `siri_result` gives `No audio from the Remote` for the result with no audio, and no error when the session was replaced or aborted
- [x] 1.11 Unit test, `voice.rs`: a `voice_start` with `timeout: 15` gives the actor a session end 15 s after the start of the handler
- [x] 1.12 Run clippy and the tests of `device::actor::siri` and `driver::voice` once

## 2. The sim

Phase 2 shares no file with phase 1. It reads no new driver log text.

- [x] 2.1 `tools/remote-sim/src/checks.rs`: `siri_asleep` and try 1 of `siri_remote_wake` fail when `ready` comes after the driver line `Apple TV is awake after`; the error names the time to `ready`; the times of `ready` and of the end of the audio are written to stdout, and the time to the awake state is in the driver line; the doc of `ASLEEP_READY_SECS` fits; the test of the driver log texts has `SIRI_AWAKE`
- [x] 2.2 `tools/remote-sim/README.md`: the texts of `siri_asleep` and `siri_remote_wake` say that `ready` must come before the Apple TV is awake and that the speech is sent while it wakes
- [x] 2.3 No unit test: the sim is a test tool

## 3. Docs and checks

Phase 3 depends on phases 1 and 2.

- [x] 3.1 `docs/ARCHITECTURE.md`, section "Siri voice": `Ready` before the wake of a sleeping Apple TV, the kept audio in the queue of 256, the end of the wake 2 s before the time limit of the session
- [x] 3.2 `CHANGELOG.md`, `## [Unreleased]`, `### Fixed`: one line, Siri hears what is said while a sleeping Apple TV wakes up
- [x] 3.3 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 3.4 Full review rounds until a round finds nothing new, then the full check set of README.md, Development, once, also for `tools/remote-sim`

## 4. Device runs

Phase 4 depends on phase 3. Each run needs the maintainer's approval.

- [x] 4.1 remote-sim on the Apple TV, dev profile: `--only siri_asleep`; record the time to `ready`, the time to the awake state, whether Siri answered the question and how the session ended in design.md
- [x] 4.2 remote-sim on the Apple TV, dev profile: `--only siri_remote_wake`, with the maintainer at the terminal; record the same values for try 1 and the result of try 2 (no audio: Siri must not open) in design.md
- [ ] 4.3 The physical Remote, with a build of this change that the maintainer installs: the Apple TV sleeps and the Remote is in standby; press the voice button, speak at once, let go. Then the same with the button held until Siri answers or the Remote stops. Then one held press where the question is spoken only when Siri shows on the TV. If Siri stays open after a press: Siri, then Back twice. Then one press with the Apple TV awake. Record from the exported log: the time to `ready`, the chunks and bytes of each session, whether Siri answered and heard the first word, and what the Remote sent for the early let go
- [ ] 4.4 When a run shows `TIMEOUT` in normal use, report it to the maintainer for the ask to ratv (design.md, decision 3); do not change the driver for it in this change

## Workflow follow-up

- Archive in its own commit after the work commit. Task 4.3 keeps the change open until it is
  done.
