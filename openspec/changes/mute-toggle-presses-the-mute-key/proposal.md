# Proposal

## Why

When an Apple TV controls the volume over HDMI-CEC, the mute button of the Remote does nothing:
the driver sends the mute command, and the Apple TV ignores it. The Mute key of the iPhone remote
works in that case. A device run on 2026-12-27 (tvOS 27.3) showed both, and that the Apple TV
reports `muted` false also while the sound is off (design.md, Context).

## What Changes

- When the volume capabilities of the Apple TV are known and lack the mute flag, `mute_toggle` of
  the media player and `MUTE_TOGGLE` of the remote entity press the Mute key one time.
- `mute` and `unmute` stay as they are. With unknown capabilities, or with the mute flag,
  `mute_toggle` stays as it is.
- On a new connection, the capabilities come a short time after the connect. A `mute_toggle`
  in that time waits at most 1 s for them, and then presses the Mute key or sets mute.
- With capabilities that lack the mute flag, the media player sends no `muted` attribute: the
  Apple TV cannot report the mute state, and the driver does not guess it. The Remote keeps
  what it has.
- ADR 0032 supersedes ADR 0014: it keeps its decisions and adds these two.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-player`: MODIFIED "Volume commands of the media player" and "Volume features are always
  listed" (both point to the new rule); ADDED "mute_toggle presses the Mute key when the Apple TV
  cannot set mute" and "No muted attribute while the Apple TV does not report mute".

## Impact

- Integration API messages: `entity_command` with `mute_toggle` (media player) and `send_cmd`
  with `MUTE_TOGGLE` (remote entity); the `muted` attribute in `entity_change`, which is left
  out in that case. No new message.
- Apple TV protocol messages: the Mute key, Companion `_hidC` with code 18, or the MRP button
  `Mute` when Companion is not open; read: the MRP volume control capabilities. The MRP set mute
  message is not sent for `mute_toggle` in that case.
- tvOS versions: seen on tvOS 27.3. The rule depends on the capabilities that the Apple TV
  reports, not on a version.
- No work in `ucr-integration` or `ratv`: ratv `22809b4` has `Key::Mute` and
  `Volume::capabilities`. No new dependency.
- Code: `src/device/state.rs`, `src/device/commands.rs`, `src/entities/media_player.rs`,
  `src/device/actor/connect.rs`, `src/device/actor/run.rs` and `src/device/actor/mod.rs` (the
  wait of the first toggle), `tools/remote-sim/src/checks.rs` (the `mute_key`
  step also sends `mute_toggle`; the state check leaves `muted` out in that case).
- Docs: `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, `tools/remote-sim/README.md`,
  `docs/adr/0032-mute-toggle-presses-the-mute-key-when-the-apple-tv-cannot-set-mute.md`,
  `docs/adr/README.md`.
