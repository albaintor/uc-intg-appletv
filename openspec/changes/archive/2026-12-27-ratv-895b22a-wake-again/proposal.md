# Proposal

## Why

tvOS 27.3 sometimes ignores the Wake key: in the first seconds of a sleep, and also a later
Wake when the sleep started right after a wake. ratv `22809b4` presses Wake one time. So the
`power` step of the sim did not turn the Apple TV on in one run, and the voice button did not
start Siri when it came 5 s after the sleep on a new connection (design.md, Context).

ratv `895b22a` presses Wake again while the Apple TV still reads asleep. With one extra Wake the
Apple TV is awake about 15 s to 25 s after the Siri start failed, which is later than the 15 s
that a voice session waits today.

## What Changes

- The ratv pin moves from `22809b4` to `895b22a`, in the driver and in `tools/remote-sim`.
- `on`, `toggle` and each command that wakes the Apple TV first: when the Apple TV stays asleep,
  the Wake key is pressed again every 10 s, at most 3 times. ratv does this; the answer to the
  Remote does not wait for it.
- A voice session waits up to 25 s for a sleeping Apple TV to be awake (15 s today).
- The sim step `siri_remote_wake` sends the voice start 5 s after the sleep (20 s today), so it
  runs the case that failed. The sim waits 50 s for an on state after a
  command that wakes the Apple TV (15 s or 30 s today).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-execution`: ADDED "The wake is sent again while the Apple TV stays asleep".
- `siri-voice`: MODIFIED "Siri wakes a sleeping Apple TV" (added by the open change
  `ratv-siri-asleep-and-endpoint`, which is archived first): the wait is 25 s.

## Impact

- Integration API messages: none new. `entity_command` (`on`, `toggle`, `voice_start`) and the
  assistant events `ready` and `error` are used as today.
- Apple TV protocol messages: the Companion HID command for the Wake key (`_hidC`), sent up to 3
  more times, and the `SystemStatus` events with the power state.
- tvOS versions: 27.3 ignores a Wake as described. Other versions get an extra Wake only while
  they read asleep 10 s after a Wake.
- ratv: done in ratv commit `c3f5bac` ("Press Wake again when the device stays asleep"), which
  `895b22a` contains. It has no issue and no pull request: it was pushed to `main` of
  <https://github.com/henrikwidlund/ratv>. No work in `ucr-integration`.
- No new dependency. The 3 ratv commits after `22809b4` change one source file that the driver
  uses, `crates/ratv/src/companion/client.rs`; the rest are an example, tests and docs.
- Code: `Cargo.toml`, `Cargo.lock`, `tools/remote-sim/Cargo.toml`, `tools/remote-sim/Cargo.lock`,
  `src/device/actor/siri.rs`, `tools/remote-sim/src/checks.rs`. Docs: `docs/ARCHITECTURE.md`,
  `tools/remote-sim/README.md`, `CHANGELOG.md`.
- The open change `ratv-siri-asleep-and-endpoint` names 15 s in its artifacts. They stay as
  they are: they record that change. This change modifies its requirement after its archive.
