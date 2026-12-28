# Proposal

## Why

A user who presses the voice button while the Apple TV sleeps speaks at once and lets the button
go. The driver tells the Remote that it is ready only after the Apple TV is awake and Siri has
started, 5 s to 9 s later. The Remote records only after `ready`, so the question is lost: on
the real Remote, Siri was open on the TV with no question, and the session ended with `TIMEOUT`
after 15 s (design.md, Context).

## What Changes

- When the Siri start finds the Apple TV asleep, the driver sends `ready` at once, before the
  wake. The Remote then records while the Apple TV wakes.
- The driver keeps the audio that comes during the wake and sends it to Siri after the Siri
  start, in its order. The 256 chunks that wait for Siri today hold it; there is no new queue.
- A button that is let go during the wake does not end the wake: Siri starts, gets the kept
  audio and ends. When the audio ended with no chunk, Siri is not started.
- The wait for the Apple TV also ends 2 s before the time limit of the voice session (15 s on
  the Remote), so the user gets `Apple TV did not wake up in time for Siri` and not the
  `TIMEOUT` text of the library.
- The sim steps `siri_asleep` and `siri_remote_wake` check that `ready` comes before the Apple
  TV is awake. They send the speech right after `ready`, so now during the wake.
- An Apple TV that is awake at the Siri start: no change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `siri-voice`: MODIFIED "The Remote records only after the Siri start", "Siri wakes a
  sleeping Apple TV", "No audio is dropped" (kept audio of a session that ends before the Siri
  start is dropped) and "Siri failures are logged" (one scenario); ADDED "Audio that comes
  during the wake is kept" and "The wake ends before the time limit of the session".

## Impact

- Integration API messages: none new. `entity_command` (`voice_start` with its `timeout`), the
  binary voice messages (begin, data, end) and the assistant events `ready`, `finished` and
  `error` are used as today. The order changes for a sleeping Apple TV: `ready` comes before
  the wake, and an `error` can follow it.
- Apple TV protocol messages: none new. The Companion HID commands for the Siri key and the
  Wake key, `_siriStart`, the Siri audio events and `_siriStop`, as today.
- tvOS versions: seen on tvOS 27.3. The behavior does not depend on the version.
- No work in ratv and none in `ucr-integration`. ratv sends Siri audio over Companion at the
  pace of speech; the maintainer chose on 2026-12-28 to build on that and to ask ratv for a
  faster send only if the device runs show a need.
- No new dependency.
- Code: `src/device/mod.rs`, `src/device/actor/siri.rs`, `src/driver/voice.rs`,
  `tools/remote-sim/src/checks.rs`. Docs: `docs/ARCHITECTURE.md`, `tools/remote-sim/README.md`,
  `CHANGELOG.md`.
