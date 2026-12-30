# Proposal

## Why

An Apple TV with `Require Password` on in its AirPlay settings asks for the AirPlay password at
every MRP connect. The driver has no password to send. It connects with Companion only, so the
Remote shows no artist, album, volume state or outputs, and seek, stop, shuffle and repeat do
nothing. The driver tries MRP again every 30 s without end. One warning in the log names the
error; nothing on the Remote tells the user why the media info is missing.

Such an Apple TV also shows no PIN for a new pairing, so the setup of the driver cannot pair it:
the PIN page waits for a PIN that never shows.

ratv can send the password at a connect since `085a3a2` (`ClientOptions::airplay_password`) and
can end a pairing with it since `0825af3` (`finish_with_password`). The maintainer chose on
2026-12-30 that the driver supports the password, and that the setup asks for it when the Apple
TV announces that it requires one.

## What Changes

- The setup shows the page `AirPlay password` in place of the PIN page for an Apple TV that
  announces `Require Password`, and ends the pairing with the entered password. A pairing that
  ends shows that the password is right; the setup makes no other connect to check it. A wrong
  password is handled as a wrong PIN: the page shows again, and the third wrong password ends
  the setup.
- `Pair a device again`, and a new pairing of a configured Apple TV, show the same page each
  time. A stored password is never used for a pairing.
- The PIN page gets one text line for an Apple TV that shows no PIN.
- `Configure a device` has an AirPlay password field when the Apple TV requires a password, when
  the device is marked, or when a password is stored. An empty field keeps the stored password.
- The password is stored with the device in `config.json`, as the pairing key is, and is part of
  the backup. The driver never writes it in its own log lines.
- While the Apple TV asks for a password and the driver has none, does not accept the stored
  one, or has locked its password check after wrong passwords, the device stays connected with
  Companion. The driver stops the MRP tries, logs the reason, and marks the device in the setup
  as `AirPlay password needed`. `Configure a device` shows a text for a marked device, because a
  setup with one device shows no device list.
- The driver does not send a stored password again that the Apple TV did not accept, until the
  setup stores a password for the device (also the same one, entered again), the device gets
  another pairing, address or identifiers, or the driver or the device starts again. The Apple
  TV locks its password check after 7 wrong passwords. Until then the driver connects without
  MRP, also while Companion cannot connect either.
- A device without a stored password, whose Apple TV asks for one, tries MRP again when a Remote
  asks for the device (for example when it wakes).
- A password that the setup stores for a connected device without MRP is tried at once, also
  the stored one entered again.
- New ADR 0036 records where the password is kept, that a missing password is not an error
  state of the device, and when a password is sent again. It supersedes a part of ADR 0006: the
  MRP join and the MRP connect alone are left out while the password is refused. It is proposed
  until the change is implemented (task 6.4).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `setup-flow`: the password page in place of the PIN page, the wrong password, the text on the
  PIN page, the password field of `Configure a device`, and the mark `AirPlay password needed`.
- `device-connection`: a password error stops the missing-protocol tries, a stored password that
  was not accepted is not sent again until the user or a start asks for it, a device without a
  stored password tries when a Remote asks, a stored password starts a try, and a new requirement
  names the exception to `Companion connects first and MRP joins after it`.
- `device-store`: the optional AirPlay password of a device, and its check.
- `setup-backup-restore`: the note of the backup page names the AirPlay passwords.
- `logging-and-diagnostics`: the driver does not log the AirPlay password; the trace lines of the
  WebSocket crate, which need `RUST_LOG`, have it in clear text.

## Impact

- Integration API messages: `driver_setup_change` with `require_user_action` and an input page
  that has a `password` field or a `label` field, and `set_driver_user_data` with its value. No
  new message.
- Apple TV protocols:
  - AirPlay 2 over `_airplay._tcp`, which carries MRP. With the setting on, the first `SETUP`
    request of a connect gets `401` with `WWW-Authenticate: Digest realm="airplay"`. ratv
    answers it. A request with that answer gets status 453 while the password check is locked.
  - Pairing (pair-setup) over Companion, and over AirPlay for an Apple TV without a Companion
    service: with the setting on, the AirPlay password is the secret of the pairing in place of
    the PIN.
  - mDNS: the TXT value `flags` of `_airplay._tcp`, bit `0x80`.
- tvOS: seen on tvOS 27.3.1, Apple TV 4K (AppleTV18,1). Device data, as
  [ADR 0019](../../../docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md)
  asks:
  - ratv runs of 2026-12-29: no password and a wrong password give their own errors; the right
    password connects MRP.
  - ratv run of 2026-12-30: a connect without the password fails with `PasswordRequired` right
    after a connect with the right password, and again 20 s later. So the password is needed at
    every connect.
  - mDNS browse of 2026-12-30: `flags=0x18644` with the setting off, `flags=0x184c4` with it on.
    Bit `0x80` is set and bit `0x200` is cleared.
  - Runs of the maintainer of 2026-12-30 (tasks 1.1 and 1.2): with the setting on, the Apple TV
    shows no PIN for a pairing; a pairing that ends with the AirPlay password works over
    Companion and over AirPlay, and MRP then connects with the new pairing key and the password;
    7 wrong passwords at MRP connects are each refused, and the next connect gets status 453;
    with the setting off, a connect with a password set connects.
  - Not checked: other models and tvOS versions, a wrong password in a pairing on a real device,
    how long the lock lasts and what ends it, whether connects with no password or wrong
    passwords in a pairing count toward the lock, and whether the right password also gets
    status 453 during the lock.
- Library, ratv: three changes, all on `main`. They have no issue or pull request (ratv work
  goes to `main` without one).
  - `085a3a2`: `ClientOptions::airplay_password`, `Error::is_password_required()` and
    `Error::is_password_rejected()`.
  - `285dcc4`: `Device::airplay_password_required() -> Option<bool>`, a typed getter for bit
    `0x80`.
  - `0825af3`: `finish_with_password` on the three pairing prompts, and
    `Error::is_password_locked()` for the new error `PasswordLocked` (status 453 for a request
    with the password answer).

  This change pins `0825af3` or a later commit of ratv `main`. The pin moves from `055ef42`. The
  facts about `0825af3` are as the ratv maintainers reported them; task 1.3 checks them against
  the source and lists what else the range changes for the driver.
- Library, ucr-integration: no work. `Field::password` and `Field::label` exist at `2bc9404`, and
  the message tracing shows `***` for the value of a password field.
- Dependencies: one new dev-dependency, `ratv-airplay` (a crate of the ratv repo, same revision
  as `ratv`, already built as a part of `ratv`; license MIT OR Apache-2.0 at `055ef42`, and task
  1.3 checks it at the new revision), because the tests have to make the three password errors
  and `ratv` does not give that crate to its users. The maintainer approved it on 2026-12-30, as
  `ratv-hap` for the pairing errors. No feature flag. The new ratv revision brings the crate
  `md-5` (MIT OR Apache-2.0) into the build. The driver already uses the secret text type that
  ratv gives (`src/config_store.rs:280`).
- `config.json` and backups: one new optional field, `airplay_password`. Files of earlier
  versions load unchanged. An earlier driver version keeps the field as an unknown field. Not a
  breaking change.
- Code: `Cargo.toml` and `tools/remote-sim/Cargo.toml` (the ratv pin), `src/config_store.rs`,
  `src/setup/mod.rs`, `src/setup/pages.rs`, `src/device/actor/connect.rs`,
  `src/device/actor/mod.rs`, `src/device/mod.rs`, `src/driver/host.rs`, `src/driver/link.rs`,
  `src/driver/manager.rs`, `src/main.rs`, `src/driver/lost_pairing.rs` (the second set),
  `locales/en_US.json` (the backup note), `THIRD-PARTY-LICENSES.md` (the list of third-party
  licenses, for `md-5`), and their tests.
- Test tools: `tools/remote-sim` gets the ratv pin, the password for its own connection and for
  the password page of its pairing flows, and checks for the connect, the log lines and the
  mark.
- Docs: `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, ADR 0036 and `docs/adr/README.md`.
