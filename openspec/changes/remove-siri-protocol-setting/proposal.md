# Proposal

## Why

Each Apple TV has the setup option `Siri protocol` with the values Auto and MRP only. MRP only was
added to find errors while Siri over MRP gave no answer on tvOS 27.2 and 27.2.1. Siri over
Companion works, it is the default, and no user needs the other value. The option costs a second
Siri path in the driver, its own error text and tests, and the docs, the log and the specs name it
with two names ("Siri mode" and "Siri protocol").

## What Changes

- **BREAKING** The option `Siri protocol` is removed from the setup. Siri starts over Companion,
  and over MRP only when Companion is not connected, as the value Auto did. A device that was set
  to MRP only starts Siri this way after the update.
- **BREAKING** The value `siri_mode` of a device is not part of `config.json` and of a backup
  anymore. The driver drops the value when it reads a `config.json` or a backup of an earlier
  version, without a warning. The next write of `config.json` has no `siri_mode`.
- The error text `Siri needs MRP (Siri mode: MRP only)` and the text `MRP is not connected` of a
  voice session are removed. The log lines `Siri mode: <value>` and `Siri session <id>: mode
  <value>` are removed.
- The manual test step "Siri with MRP only" and the remote-sim helper that sets the option to
  Auto before a Siri check are removed.

Entity ids and simple command names do not change.

The change depends on no new message. The Integration API messages of a voice session
(`voice_start`, the assistant events `ready`, `finished` and `error`) and the Siri start of ratv
over Companion and MRP stay as they are. Siri over MRP hears the audio on tvOS 26.6.1 and 27.3 and
not on tvOS 27.2 and 27.2.1
([ADR 0013](../../../docs/adr/0013-siri-uses-companion-mrp-is-a-fallback.md)); the start over MRP
stays only for a connection without Companion.

The change needs no work in ratv and none in `ucr-integration`. It adds no dependency.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `siri-voice`: Siri has one way to choose its protocol; the requirement "Siri mode" gets a new
  name and text, and the state of the voice assistant entity and the texts of a session without a
  protocol do not depend on an option.
- `setup-flow`: the device page and the options page have no Siri protocol field.
- `device-store`: a device has no Siri value; a stored `siri_mode` is dropped.
- `setup-backup-restore`: the backup has no `siri_mode`.
- `device-connection`: the wait of a Siri start for the MRP join does not name a mode.

## Impact

- Code: `src/config_store.rs` (type `SiriMode`, the field `siri_mode`, the read of a device),
  `src/setup/` (the field of the two pages and its read), `src/device/actor/` (`siri.rs`,
  `mod.rs`, `connect.rs`, `run.rs`), `src/device/state.rs`, and the tests of these modules and of
  `src/driver/manager.rs`.
- Test tools: `tools/remote-sim/src/checks.rs`, `tools/manual_test.sh`.
- Docs: `README.md`, `docs/ARCHITECTURE.md`, `tools/remote-sim/README.md`, `CHANGELOG.md`,
  `docs/adr/README.md`.
- ADR: a new ADR supersedes the part of ADR 0013 that keeps the second value and its setting.
- Users: a user who set MRP only gets Siri over Companion. Nothing to do in the setup.
