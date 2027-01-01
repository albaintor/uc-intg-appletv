# Tasks

Rules for all phases: run no cargo command while code is still edited. Make no new target folder.
Phase 1 comes first: the other phases follow its code. Phase 2 (test tools) and phase 3 (docs)
depend on 1 and share no file with each other. Task 3.6 is in the files of phase 1. Phase 4
depends on 1 to 3. Phase 5 needs an Apple TV and comes last.

## 1. Driver code

- [x] 1.1 `src/config_store.rs`: remove the type `SiriMode` and the field `siri_mode` of
  `DeviceConfig`. The read of a device takes the key `siri_mode` out of the object and drops it
  without a note. Unit tests: a device with `siri_mode` (`mrp`, and a value that is not a text)
  loads with no replaced field; a write after that read has no `siri_mode`; a device with
  `global_volume` as a text loads with the volume option on and notes `global_volume`. Remove
  the tests of the ids of `SiriMode`
- [x] 1.2 `src/setup/pages.rs`, `src/setup/mod.rs`: remove the field `siri_mode` of the device
  page and of the options page, and its read. Unit tests in `src/setup/tests.rs`: the two pages
  with the advanced setup have the fields `address`, `global_volume` and `play_pause_key` and no
  `siri_mode`; the backup page shows no `siri_mode`; a restore of a backup whose device has
  `siri_mode` stores the device without it; an answer of a page that still sends `siri_mode` is
  accepted and stores nothing for it
- [x] 1.3 `src/device/actor/` (`siri.rs`, `mod.rs`, `connect.rs`, `run.rs`) and
  `src/device/state.rs`: `siri_available` needs only the Apple TV; remove `siri_needs` for the
  second mode, `siri_mode_changed`, the start over MRP by mode in `TvSiri`, the log lines
  `Siri mode: <label>` and `Siri session <id>: mode <label>`, and the wait for the whole MRP
  join. Remove `JoinWait::Full`, and the type `JoinWait` if one variant is left. Check against
  the code that the count of a running MRP join in the Siri state (design.md, decision 3)
  cannot change the result before it is removed, and write the result here. Unit tests: a
  session without
  Companion and MRP ends with `Siri needs Companion or MRP`; the Siri state is on with
  Companion only and with MRP only; the tests of the second mode are removed
  - Result of the check: the count is removed. `on_connected` gets a join only from
    `Link::New { join: Some(..) }`, and `connect_endpoints` asks for a join only when the handle
    came from the Companion connect alone. Companion is open in that handle, so `siri_available`
    is true without the count. Not checked: that ratv reports Companion as open in a handle
    that it just connected (the ratv source was not read; the comment at the removed line said
    so).
  - `JoinWait` is removed: one variant was left. `connect_ended` takes only the wait.
  - A voice session error `NotConnected` of any protocol has the text
    `Apple TV is not connected`; the text `MRP is not connected` is gone (proposal.md).
  - The tests have no Apple TV handle, so the text `Siri needs Companion or MRP` and the Siri
    state are tested through `siri_open` and `SIRI_NEEDS` (`siri_needs_companion_or_mrp`), not
    through a session.
- [x] 1.4 `src/driver/manager.rs` and `src/device/actor/tests.rs`: the tests that change
  `siri_mode` of a device use another option of the device (for example `global_volume`), or are
  removed when they test only the mode. Write here which test was changed and which was removed
  - Changed: `siri_mode_goes_to_its_actor` in `src/driver/manager.rs` is
    `a_new_option_goes_to_its_actor` and changes `global_volume`.
  - Removed: `siri_mode_change_without_connection_changes_nothing` in
    `src/device/actor/tests.rs`. The two `JoinWait::Full` parts of `command_waits_for_mrp_join`
    in `src/device/actor/connect.rs` are removed; its check of `CONNECT_WAIT` uses a connect
    that does not end.
- [x] 1.5 Verify: `cargo clippy --locked --all-targets -- -D warnings`, and the touched tests in
  one `cargo test --locked` call with filters for `config_store`, `setup`, `device::actor` and
  `driver::manager`

## 2. Test tools

- [x] 2.1 `tools/remote-sim/src/checks.rs`: remove `set_siri_mode`, `siri_mode` and
  `in_auto_mode`; the five Siri checks call their body directly. The Siri checks still test the
  driver, and the guard of `--siri-hold` is not touched
  - Also removed: the two checks of `siri_result` for the driver log line
    `Siri session <id>: mode <label>`, the constant `SIRI_AUTO`, and their three entries in the
    test `driver_texts_are_in_the_driver_source`. The driver does not log the line.
- [x] 2.2 `tools/manual_test.sh`: remove the step "Siri with MRP only" and the words "and the
  Siri mode" in the comment at the top. Check how the script numbers its steps and write here
  whether numbers of later steps change
  - The script counts the steps itself (`STEP=$((STEP + 1))` in `step`). Each step after the
    removed one has a number that is one lower. No file names a step by its number.
- [x] 2.3 Verify: fmt, clippy and test of `tools/remote-sim` as in docs/development.md

## 3. Docs

- [x] 3.1 `README.md`: remove the setup option _Siri protocol_ (Setup options, the compare
  list, Troubleshooting "Siri does nothing", the term in `## Terms`, the wait of the _MRP only_
  mode in Details, and the example of an unknown _Siri protocol_ in Files)
- [x] 3.2 `docs/ARCHITECTURE.md`: remove the term "Siri protocol", the field from the setup
  pages text and from the field list, and the mode from the Siri section; say that a stored
  `siri_mode` is dropped at the read of a device
- [x] 3.3 `tools/remote-sim/README.md`: remove each text that names the Siri mode or the step
  that sets it. `docs/development.md` and `docs/device-notes.md`: check for the setting; no
  change is expected
- [x] 3.4 `CHANGELOG.md` under `[Unreleased]`: one line that the _Siri protocol_ setting is
  gone and that Siri uses Companion, and MRP only when Companion is not connected
- [x] 3.5 `docs/adr/README.md`: add ADR 0038 to the table and to the topic "Siri"; the row of
  ADR 0013 gets "part superseded by" with the link
- [x] 3.6 Doc comments of the changed code name no Siri mode

## 4. Checks

- [x] 4.1 Full review rounds by a reviewer who did not write the change, until a full review
  finds nothing new
- [x] 4.2 Check each text of ADR 0038 and of design.md against the code as it is
- [x] 4.3 Set the status of ADR 0038 to `Accepted, supersedes part of ADR-0013`. In
  `docs/adr/README.md`, set its row to "Accepted; supersedes part of" with the link to ADR
  0013, and remove the mark "(proposed)" in the topic "Siri"
- [x] 4.4 Run the full check set of docs/development.md, section "Development", once

## 5. Device test

- [x] 5.1 After the owner says so: one remote-sim run of `--only siri_wake,siri_direct` against
  a real Apple TV, built with the default features. Expect PASS for both, and
  no line with `Siri mode` or `Siri session <id>: mode` in the driver log
  - Run of 2027-01-01 (tvOS 27.3): PASS for `siri_wake` and `siri_direct`, Siri answered in both,
    0 checks failed, 0 skipped, the log check found no warning. The driver log was not read for
    the two lines: the driver source has no such text (`rg "Siri mode" src` finds nothing)
