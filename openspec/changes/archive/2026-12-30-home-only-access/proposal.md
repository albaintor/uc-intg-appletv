# Proposal

## Why

An Apple TV with `Allow Access` set to `Only People Sharing This Home` in its AirPlay settings
refuses a client that is not in the home. The driver is such a client. A pairing fails, and the
Apple TV shows nothing. The setup then ends with a text that does not name the setting, so the
user does not know that a setting of the Apple TV is the cause.

A device that was paired before the setting was turned on still connects with Companion, but its
MRP connect fails. The Remote then shows no artist, album, volume state or outputs. The driver
tries MRP again every 30 s without end, and nothing on the Remote names the cause.

ratv can tell both cases since `0efb7a1`: `Device::pairing_disabled()` reads the setting from a
scan, and `Error::is_access_denied()` is true for an error that the setting causes. The
maintainer chose on 2026-12-30 how the driver uses them.

## What Changes

- The setup does not start a pairing with an Apple TV that announces the setting in the search.
  It ends with a text that names the setting. The same holds for `Pair a device again`.
- A pairing that the Apple TV refuses because of the setting ends the setup with the same text,
  for an Apple TV that did not announce the setting.
- While the Apple TV refuses the MRP connect because of the setting, the device stays connected
  with Companion. The driver stops the MRP tries, logs the reason once for each error, and marks
  the device in the setup as `Change Allow Access on the Apple TV`. `Configure a device` shows a
  text for a marked device, because a setup with one device shows no device list.
- The driver tries MRP again at the next connect of the device and when a Remote asks for the
  device (for example when it wakes).
- New ADR 0037 records that the setting is not an error state of the device, when MRP is tried
  again, and that the setup trusts the value of the search. It supersedes a part of ADR 0006:
  the MRP join and the missing-protocol tries are left out after the Apple TV refused MRP because
  of the setting. It is proposed until the change is implemented (task 5.4).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `setup-flow`: a pairing that is not started or that is refused because of the setting, its
  text, the mark `Change Allow Access on the Apple TV`, and the text of `Configure <name>`.
- `device-connection`: a refusal because of the setting stops the missing-protocol tries, when
  MRP is tried again, and the log lines.

## Impact

- Integration API messages: `driver_setup_change` with the error kind `AUTHORIZATION_ERROR`, and
  an input page with a `label` field. No new message.
- Apple TV protocols:
  - mDNS: the TXT value `acl` of `_airplay._tcp` and the TXT value `rpFl` of
    `_companion-link._tcp`. ratv reads them.
  - AirPlay 2 over `_airplay._tcp`, which carries MRP: with the setting on, the connect of a
    paired client fails, and the start of a pairing gets status 403.
  - Pairing over Companion: with the setting on, the start gets a device error with the code
    58760 and the text `Non-home access not allowed`.
- tvOS: seen on tvOS 27.3.1, Apple TV 4K (AppleTV18,1). Device data, as
  [ADR 0019](../../../docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md)
  asks, as the ratv maintainers reported it on 2026-12-30:
  - The TXT values changed with each value of `Allow Access`. In one run with 4 changes, the
    AirPlay value was the new one in a ratv scan about 1.5 s after each change. The Companion
    value changed later, about 6 s after the setting was turned off. Since `43abb91`,
    `pairing_disabled()` reads the AirPlay value first, so it follows a change in about 1.5 s
    in both directions. A scan of the address and a scan of the network showed the same values
    at the same times.
  - With `Only People Sharing This Home`: the start of a pairing failed over Companion and over
    AirPlay, and the Apple TV showed nothing. With a pairing key from before, Companion
    connected and MRP did not. With `Everyone` set again, both connected.
  - `Error::is_access_denied()` was true for the error of the MRP connect and of both pairing
    starts.
  - Not explained: in one run the setting was on and both pairing starts still worked. The
    setting may not have been in force yet.
  - Not checked: other models and tvOS versions, the value `Anyone on the Same Network`, a cache
    of an mDNS reflector between the driver and the Apple TV, and more than 4 changes of the
    setting.
- Library, ratv: three changes, all on `main`. They have no issue or pull request (ratv work goes
  to `main` without one).
  - `0aaf061`: `Device::pairing_disabled() -> Option<bool>`.
  - `43abb91`: `pairing_disabled()` reads the AirPlay value alone when it has a known form, and
    the Companion value only without it.
  - `7887936`: `Error::is_access_denied()`, with the error
    `Error::Airplay(ratv_airplay::Error::AccessDenied)` for an MRP connect and for the start of
    an AirPlay pairing, and `Error::PairingStep` with a Companion device error for the start of
    a Companion pairing.

  This change pins `0efb7a1` or a later commit of ratv `main`. The pin moves from `9f9202e`. The
  facts about these commits are as the ratv maintainers reported them; task 1.1 checks them
  against the source and lists what else the range changes for the driver.
- Library, ucr-integration: no work. `SetupError::authorization`, `Field::label` and the
  `attention` text of a device exist at the pinned revision.
- Dependencies: no new one. The dev-dependency `ratv-airplay` gives the tests the error
  `AccessDenied`.
- `config.json` and backups: no change.
- Code: `Cargo.toml` and `tools/remote-sim/Cargo.toml` (the ratv pin), `src/setup/mod.rs`,
  `src/setup/pages.rs`, `src/device/mod.rs`, `src/device/actor/connect.rs`,
  `src/device/actor/mod.rs`, `src/driver/link.rs`, `src/driver/manager.rs`,
  `src/driver/lost_pairing.rs` (the third set), `src/main.rs`, and their tests.
- Test tools: `tools/remote-sim` gets the ratv pin and a step list for the device checks.
- Docs: `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, ADR 0037 and `docs/adr/README.md`.
