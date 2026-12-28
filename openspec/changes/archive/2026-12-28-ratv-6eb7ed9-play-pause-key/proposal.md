# Proposal

## Why

Right after an app is opened, the play/pause button of the Remote often does nothing. The
button sends `play_pause`, a media command. While nothing plays, the Apple TV has no app to give
it to: in device runs on 2026-12-28 (tvOS 27.3) it took three presses until the Music app
played, and with another app on the screen the command started music in the background. The
Play/Pause key goes to the app on the screen, and one press was enough (design.md, Context).

## What Changes

- ratv moves from `895b22a` to `6eb7ed9`. The only change that a host sees is the new option
  `ClientOptions::play_pause_key_when_nothing_plays`, off by default (ratv `827b3b5`).
- The driver turns the option on. `play_pause` of the media player and `PLAY_PAUSE` of the remote
  entity then press the Play/Pause key while the Apple TV reports that nothing plays. In every
  other case `play_pause` stays a media command.
- Each Apple TV gets the option `When nothing plays, play/pause goes to the app on the screen`
  (`play_pause_key`) on the device page and the options page of the advanced setup. It is on for
  a new device and for a stored device without the field. A change of it connects the device
  again.
- `PLAY_PAUSE_KEY`, `PLAY`, `PAUSE` and `PLAY_PAUSE_HOLD` stay as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-player`: MODIFIED "Playback commands of the media player" (points to the new rule);
  ADDED "play_pause presses the Play/Pause key when nothing plays".
- `setup-flow`: ADDED "The play/pause option is in the advanced setup".
- `device-connection`: MODIFIED "A new pairing, address or identifiers connect again" (a new
  play/pause option connects again, but not with a pairing error).
- `device-store`: ADDED "A device without the play/pause option has it on".

## Impact

- Integration API messages: `entity_command` with `play_pause` (media player) and `send_cmd`
  with `PLAY_PAUSE` (remote entity); the setup pages `device` and the options page get one
  field. No new message.
- Apple TV protocol messages: the Play/Pause key, Companion `_hidC`, or the MRP button when
  Companion is not open; read: MRP now playing with its command list. The MRP play/pause command
  is not sent in that case.
- tvOS versions: seen on tvOS 27.3. The rule depends on what the Apple TV reports, not on a
  version.
- Work in ratv: done, `827b3b5` on `main` (`6eb7ed9`), ratv ADR 0048. No work in
  `ucr-integration`. No new dependency.
- `config.json` and backups: one new field per device, `play_pause_key`. A file without it
  loads with the option on. Not a breaking change: an older driver keeps the field as an unknown
  field.
- Code: `Cargo.toml`, `Cargo.lock`, `tools/remote-sim/Cargo.toml`, `tools/remote-sim/Cargo.lock`,
  `src/config_store.rs`, `src/setup/pages.rs`, `src/setup/mod.rs`, `src/setup/tests.rs`,
  `src/device/actor/connect.rs`,
  `src/device/actor/mod.rs`, `tools/remote-sim/src/checks.rs`, `tools/remote-sim/src/main.rs`.
- Docs: `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, `tools/remote-sim/README.md`.
