# Design

## Context

Current State Analysis, measured against commit `6b1a9c1`.

- The type `SiriMode` (`Auto`, `Mrp`) is in `src/config_store.rs:503`, with the labels
  `Auto (Companion, else MRP)` and `MRP only` (`src/config_store.rs:515`). A device has the field
  `siri_mode` (`src/config_store.rs:60`). The read of a device takes `siri_mode` out of the JSON
  object, notes a value that cannot be read, and uses `Auto` as default
  (`src/config_store.rs:320`).
- Lines that name `SiriMode` or `siri_mode`: `src/config_store.rs` 24, `src/setup/tests.rs` 34,
  `src/device/actor/siri.rs` 20, `src/device/actor/mod.rs` 7, `src/setup/pages.rs` 5,
  `src/device/actor/tests.rs` 5, `src/driver/manager.rs` 5 (tests), `src/setup/mod.rs` 4,
  `src/device/actor/connect.rs` 3, `tools/remote-sim/src/checks.rs` 9.
- Setup: the field `siri_mode` with the label `Siri protocol (change only to find errors)` is
  built in `src/setup/pages.rs:136` and added to the two pages with the advanced setup
  (`src/setup/pages.rs:118`). `src/setup/mod.rs:382` reads it.
- Actor: a new value is logged as `Siri mode: <label>` and sets whether Siri can start
  (`src/device/actor/mod.rs:636`, `siri_mode_changed` at `:1051`). A session reads the value
  (`src/device/actor/siri.rs:305`), logs `Siri session <id>: mode <label>`, and uses it in
  three places: `siri_available` and `siri_open` (`:534`, `:539`), the error text `siri_needs`
  (`:547`), and the start in `TvSiri::start_siri` (`:578`). With `Mrp` the session waits for the
  whole MRP join (`JoinWait::Full`, `src/device/actor/siri.rs:356`); no other code uses
  `JoinWait::Full` (`src/device/actor/connect.rs:1649`, and its tests). The other callers of
  `connect_ended` are in `src/device/actor/run.rs` and pass `JoinWait::Deadline`.
- A Siri start that fails because MRP is not connected gives the text `MRP is not connected`
  (`siri_result` in `src/device/actor/siri.rs`). Only the start over MRP by mode returns this
  error in the driver.
- `src/device/actor/connect.rs:585`, `:774` and `:1253` set the Siri state of the voice entity
  with `siri_available`; `:585` also counts a running MRP join, which matters only for `Mrp`.
- Test tools: `tools/remote-sim/src/checks.rs` sets the option to Auto before the Siri checks and
  sets it back (`set_siri_mode` at `:7832`, `siri_mode` at `:8013`, `in_auto_mode` at `:8034`).
  Its `siri_result` needs the driver log line `Siri session <id>: mode` with `mode Auto`.
  `tools/manual_test.sh:606` has the step "Siri with MRP only".
- Unknown fields of a device are kept and written back (`UnknownFields`,
  `src/config_store.rs:183`). A field that the read takes out of the object is not an unknown
  field.

## Goals / Non-Goals

**Goals:**

- Siri has one way to choose its protocol: Companion, and MRP only when Companion is not
  connected.
- No option, no type, no log line and no error text for a second way.
- A `config.json` or a backup of an earlier version loads without a warning.

**Non-Goals:**

- No change to the Siri start over MRP for a connection without Companion.
- No change to the wake of a sleeping Apple TV, to the audio path or to the time limits of a
  session.
- No change in ratv or in `ucr-integration`.
- No removal of the Siri state of the voice entity, which is on for each connection with a
  protocol.

## Decisions

1. **Remove the type and the field, do not rename them.** `SiriMode`, the field `siri_mode` of a
   device, the setup field, `siri_needs`, `siri_mode_changed` and the two log lines are removed.
   `siri_available` takes only the Apple TV and is true when Companion or MRP is open.
   `TvSiri::start_siri` calls ratv `start_siri`. Alternative: keep the option and use one word for
   it in the code, the log and the specs. Rejected: the option is not needed, see
   [ADR 0038](../../../docs/adr/0038-siri-has-no-protocol-setting.md).
2. **The read of a device takes `siri_mode` out and drops it.** The read removes the key from
   the JSON object before the rest becomes the unknown fields, and it does not note the field, so
   there is no warning. The next write of `config.json` has no `siri_mode`. Alternative: leave
   the key as an unknown field, which is written back. Rejected: the file would keep a value that
   no version reads again, and the backup page would show it.
3. **Remove the code that only the second value used.** `JoinWait::Full` has no user left, so
   the type `JoinWait` is removed and `connect_ended` takes only the wait. The count of a
   running MRP join in the Siri state at `src/device/actor/connect.rs:585` is removed: the
   driver starts a join only for a handle that came from the Companion connect alone, so
   Companion is open and `siri_available` is true. The comment at that line in `6b1a9c1` says
   the same ("Companion is open, so only the MRP mode can need the join"). The ratv source was
   not read for this.
4. **A Siri start without a connection has one text.** `siri_result` gives
   `Apple TV is not connected` for the ratv error of a protocol that is not connected, whatever
   the protocol is. The text `MRP is not connected` is removed with the start that gave it.
5. **Test tools follow.** remote-sim calls the Siri checks without `in_auto_mode`, the three
   helpers are removed, and `siri_result` does not look for the mode in the driver log. The
   manual step "Siri with MRP only" is removed. The script numbers its steps itself.

Bounds: the change adds no queue, timeout, cache or retry. It removes one wait: a session with
the value MRP only waited for the whole MRP join, at most 10 s. A session now waits for the MRP
join at most 0.5 s from the start of the join, as a command does.

## Risks / Trade-offs

Failure Mode Analysis (the change touches voice audio streaming and a file in the config
folder):

- [A device was set to MRP only, and Companion Siri does not work on that Apple TV] → Siri over
  Companion is the default of every device and works on tvOS 27 (ADR 0013). The
  `CHANGELOG.md` entry says that the option is gone.
- [A later tvOS breaks Siri over Companion and the option to compare is gone] → remote-sim
  `siri_direct` sends the same audio through ratv without the driver, and ratv can start Siri
  over MRP in a probe. A fix for such a case waits for data from a device
  ([ADR 0019](../../../docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md)).
- [A user goes back to an earlier version of the driver] → that version reads a device without
  `siri_mode` as Auto. A value MRP only is lost. This is accepted.
- [The read drops `siri_mode` but a write still has it] → the field is removed from the type, so
  a write cannot have it. A test reads a device with `siri_mode`, writes it and checks the file.
- [A backup of an earlier version is refused because of `siri_mode`] → the restore uses the same
  read of a device. A test restores such a backup.
- [The Siri state of the voice entity goes `OFF` during an MRP join] → a join runs only while
  Companion is open (decision 3), so the state is `ON`. When Companion closes during the join,
  no protocol is open: the connection counts as closed and the driver connects again, as
  without this change.

## Migration Plan

- No step for the user. The first start of the new version reads `config.json` as it is; the
  next write of the file has no `siri_mode`.
- Verification target: unit tests of `src/config_store.rs`, `src/setup/`, `src/device/actor/`
  and `src/driver/manager.rs`, with the default features and with `--no-default-features` and
  `--features sensitive-logs` as the check set has them. Then one remote-sim run of the Siri
  checks against a real Apple TV (`--only siri_wake,siri_direct`), built with the default
  features. No step on the real Remote is needed: the setup pages are tested as a Remote in
  `src/setup/tests.rs`.

## Open Questions

None.
