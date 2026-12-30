# Tasks

Rules for all phases: run no cargo command while code is still edited. Make no new target folder.
Phase 1 comes first. Phases 2 and 3 depend on 1. Task 3.3 depends on 2.2 (the set of marks).
Phases 2 and 3 share no file except `src/main.rs` (2.2 makes the set, 3.3 gives it to the
setup). The docs of phase 4 share no file with 2 and 3 and can be written next to them; task 5.3
checks them against the code. Phase 5 depends on 2 to 4. Phase 6 needs an Apple TV and comes
last.

## 1. ratv

- [x] 1.1 Pin `ratv`, `ratv-hap` and `ratv-airplay` in `Cargo.toml`, and `ratv` in
  `tools/remote-sim/Cargo.toml`, to `0efb7a1` or a later commit of ratv `main`. Read the ratv
  changelog from `9f9202e` to that commit and list here what else changes for the driver. Check
  against the source of that commit, and write the result here: each ratv fact of design.md, Context
  (they are written there as reported, not checked); that `is_auth`, `is_transient`,
  `is_network_down`, `is_refused` and `is_other_device`, and `network_down` of the driver, are false
  for both forms of the error; whether `password_error` of the driver can be true for one of them
  (it must not); which error `connect_endpoints` of the driver returns when Companion fails and MRP
  is refused; how a test of the driver makes a value of each form (if it cannot make the Companion
  form, the tests use the AirPlay form, and this is written here); which setup
  text each form of the error gets at `2e27e49`; whether `tools/third-party-licenses.sh --check`
  still passes. Verify: `cargo check --locked --all-targets`
  passes for the driver and for tools/remote-sim
  - Pin: `0efb7a1`, the head of ratv `main` on 2026-12-30
  - What else the range `9f9202e` to `0efb7a1` changes for the driver: nothing that the driver
    uses. An MRP connect that the setting refuses gives `AccessDenied` in place of a pairing
    error with an unexpected state, so the error text in the log differs. The other commits
    change the Companion pairing errors, tests, examples, fuzz targets and docs
  - Checked against the source of `0efb7a1`: `is_access_denied` (`crates/ratv/src/error.rs:558`)
    is true for `Error::Airplay(AccessDenied)` and for a `PairingStep` whose root cause is the
    Companion device error 58760, also nested, and false for that device error without a
    pairing step. The getter (`crates/ratv-discovery/src/collector.rs:265`) gives the AirPlay
    value `acl` when it is `0` or `1`, else bit `0x04` of the Companion value `rpFl`, else
    `None`
  - For both forms, `is_auth`, `is_transient`, `is_network_down`, `is_refused` and
    `is_other_device` are false: none of them matches an AirPlay error without a pairing error
    inside, or a Companion device error. `network_down` of the driver is false: the root cause
    is not an IO error. The three password helpers match only their own AirPlay error, so
    `password_error` of the driver is false. `is_rejected` is true for the AirPlay form and
    false for the Companion form. The tests of ratv assert these
    (`airplay_access_denied` and `companion_access_denied` in `crates/ratv/src/error.rs`)
  - The text of the AirPlay form is `the device allows access only to people who share its
    home`
  - The setup text at `2e27e49`: both forms get the text of the library for an unexpected
    failure. The AirPlay form matches no arm before the last one. For the Companion form the
    `PairingStep` arm reads the source, a Companion device error, which matches no arm before
    the last one either
  - When Companion fails and MRP is refused, `connect_endpoints` of the driver returns the
    Companion error as its result and the MRP error as its second value
    (`src/device/actor/connect.rs`, `companion_first`). `connect_device` keeps that MRP error
  - Not checked against the source: that ratv keeps no cache between scans, and that
    `AppleTv::connect` with both protocols gives a handle with Companion only and the error in
    `connect_error(Protocol::Mrp)`. The driver connects each protocol with its own call and
    does not use that path
  - `tools/third-party-licenses.sh --check` passes with the new pin: no new crate
  - Tests of the driver make the AirPlay form with the dev-dependency `ratv-airplay`. The
    Companion form needs the crate `ratv-companion`, which is not a dependency of the driver:
    the tests use the AirPlay form only

## 2. Connection (depends on 1)

- [x] 2.1 `src/device/actor/mod.rs` and `src/device/actor/connect.rs` (Decision 3 of design.md):
  the fields `access_denied` and `access_marked`; `mrp_allowed` reads `access_denied`;
  `access_refused` next to `password_refused`; the calls in `missing_failed` and `connect_done`;
  the 4 places that filter with `password_error` keep an access refusal; the clears in
  `connect_now`, `connect_asked`, `password_stored`, `update_config` and `mrp_opened`;
  `password_refused` clears the mark of this change.
  `access_line` (Decision 5)
- [x] 2.2 `src/device/mod.rs`, `src/device/actor/mod.rs`, `src/driver/link.rs`,
  `src/driver/lost_pairing.rs`, `src/driver/manager.rs` and `src/main.rs` (Decision 4):
  `DeviceEvent::AccessDenied(bool)`, `set_access_marked`, `AccessMarks` and `AccessMark`, the
  link arm, the two removes in the device manager, and the set in `main.rs`
- [x] 2.3 Tests in `src/device/actor/connect.rs` and `src/device/actor/tests.rs`, next to the
  tests of the password error and with their helpers:
  - `a_try_that_ends_with_an_access_refusal_marks_the_device`: the timer of the tries is
    stopped, one `AccessDenied(true)` is sent, and `mrp_allowed` is false
  - `a_connect_that_ends_with_an_access_refusal_marks_the_device`: Companion won, the MRP error
    is the refusal, the device is connected and marked, and no try starts
  - `a_search_after_an_access_refusal_leaves_out_mrp`: the call after the search has no AirPlay
    endpoint
  - `a_remote_that_asks_tries_mrp_after_an_access_refusal`: `connect_asked` on a connected device
    starts a try, and no second `AccessDenied(true)` is sent when it is refused again
  - `a_new_connect_tries_mrp_after_an_access_refusal`: after a lost connection, the plan of the
    next connect has MRP, and no `AccessDenied(false)` is sent
  - `a_disconnect_keeps_the_access_mark`: no `AccessDenied(false)` is sent
  - `an_open_mrp_ends_the_access_mark`, `a_new_target_ends_the_access_mark` and
    `a_password_error_ends_the_access_mark`: each sends `AccessDenied(false)`. The first one
    goes through the clear of `connect_asked` before MRP opens. The last one has both cases of
    a password error: the device is marked for the password, and the configuration has another
    password since the try started
  - `a_refused_connect_logs_no_second_line_for_the_missing_mrp`: after a connect that Companion
    won and whose MRP error is the refusal, the log has the warning of the refusal and no line
    `not connected:` for MRP; after a refused join, the line of the refusal is at info
  - `a_connect_without_companion_that_is_refused_is_a_failed_connect`: the next connect is
    planned, and the device is marked
  - `a_refusal_with_only_the_airplay_endpoint_ends_as_not_found`: the call after the search is
    left out, and the device is marked
  - `a_stored_password_tries_mrp_after_an_access_refusal`: `password_stored`, and `update_config`
    with another password, each start a try on a connected device
  - `a_refusal_of_a_try_with_an_earlier_password_starts_one_more_try`: the next try starts, and
    its refusal stops the tries and marks the device
  - `an_access_refusal_keeps_the_password_mark`: no `PasswordNeeded(false)` is sent
  - `an_access_line_names_the_setting`: both forms of `access_line`
  - `another_error_keeps_the_tries`: a timeout of a try stops nothing and marks nothing (fails
    when the new arm matches each error)
- [x] 2.4 Tests: in `src/driver/link.rs`, `an_access_event_sets_the_mark_and_keeps_the_hold`; in
  `src/driver/lost_pairing.rs`, `an_access_mark_sets_only_its_own_device`; in
  `src/driver/manager.rs`, the remove and the panic tests of the password mark also check the
  access mark

## 3. Setup (depends on 1; 3.3 depends on 2.2)

- [x] 3.1 `src/setup/mod.rs` (Decisions 1 and 2): `Found::home_only` from the ratv getter;
  `error_texts::HOME_ONLY`; the check at the start of `pair_with` with its warning; the first arm
  of `setup_error`
- [x] 3.2 Tests in `src/setup/tests.rs`, with the fake `Network`:
  - `an_apple_tv_that_allows_only_its_home_is_not_paired`: the setup ends with
    `AUTHORIZATION_ERROR` and the text, `pair` of the network is not called, no page is asked,
    nothing is stored, and the warning of Decision 1 is logged
  - `pair_again_stops_for_home_only_access`: the same for `Pair a device again`, and the stored
    device is unchanged
  - `a_refused_pairing_start_names_the_setting`: `pair` of the network returns the AirPlay form
    of the error (and the Companion form, if task 1.1 found a way to make it) for an Apple TV
    that did not announce the setting; the setup ends with the kind and the text
  - `a_refused_start_after_a_wrong_pin_is_not_tried_again`: one call of `pair` after the wrong
    PIN
  - `an_unknown_search_value_starts_the_pairing`: `home_only` is false, the PIN page shows
- [x] 3.3 `src/setup/mod.rs`, `src/setup/pages.rs` and `src/main.rs` (Decision 4): the setup gets
  the `AccessMarks`; `attention` returns the third mark last; `pages::configure` shows the text as
  its first field for a device with this mark and without the password mark. Tests in
  `src/setup/tests.rs`: `the_access_mark_shows_after_the_other_marks` (each pair of marks, and all
  three) and `the_configure_page_names_allow_access_for_a_marked_device` (with the mark, without it,
  and with both marks: only the text of the password mark)

## 4. Docs

- [x] 4.1 `README.md`: the requirements list says that `Allow Access` must not be
  `Only People Sharing This Home`; the setup section names the text of a pairing that is not
  started; Troubleshooting gets an entry for no artist, album, volume or outputs with the mark
  `Change Allow Access on the Apple TV`, and the entry `The pairing does not work` names the
  text. The list and the entry name the two values that work, `Everyone` and
  `Anyone on the Same Network` (design.md, Decision 2)
- [x] 4.2 `docs/ARCHITECTURE.md`: the event `AccessDenied` in the diagram and in the list of the
  link, the third mark set, and a short part next to `Refused AirPlay password` with the rule of
  Decision 3
- [x] 4.3 `CHANGELOG.md`, `## [Unreleased]`: one line under `### Added` or `### Changed`, in user
  words: the setup and the device list say when `Allow Access` of the Apple TV blocks the driver

## 5. Test tool and checks (depends on 2 to 4)

- [x] 5.1 `tools/remote-sim`: a step list `--only home_only_access` for phase 6. It gives a cue
  for each change of the setting, logs each command and each cue with its time, sends each
  Remote request itself, and reads the driver log lines and the mark. With one configured
  device the setup shows no device list: the step list reads the text of `Configure <name>`. No
  step can lock the Apple TV. `tools/remote-sim/README.md` names the step list
- [x] 5.2 Break checks in one run, each as its own break: no arm for the access error in
  `missing_failed` (`a_try_that_ends_with_an_access_refusal_marks_the_device` fails); no clear
  in `connect_asked` (`a_remote_that_asks_tries_mrp_after_an_access_refusal` fails); no check in
  `pair_with` (`an_apple_tv_that_allows_only_its_home_is_not_paired` fails); no first arm in
  `setup_error` (`a_refused_pairing_start_names_the_setting` fails)
- [x] 5.3 Check the docs of phase 4 and ADR 0037 against the code: each page text, log line and
  mark text in them is the one of the code
- [x] 5.4 After 5.3: the status line of ADR 0037 becomes `Accepted, supersedes part of
  ADR-0006`. In `docs/adr/README.md`, its row starts with `Accepted, supersedes part of 0006`,
  and the row of ADR 0006 ends with `superseded by 0037` without `(proposed)`
- [x] 5.5 `tools/fmt-comments.sh --check` and `OPENSPEC_TELEMETRY=0 npx --yes --ignore-scripts
  @fission-ai/openspec@2.4.1 validate --changes --strict --no-interactive` pass
- [x] 5.6 Run the full check set of README.md, Development, once, with the checks of
  tools/remote-sim

## 6. Device tests (depends on 5; each run needs the maintainer's approval)

The person changes `Allow Access` on the Apple TV on each cue, because no command can do it.
Write each result here.

- [x] 6.1 remote-sim `--only home_only_access`, part 1, with a paired device and the setting off at
  the start: MRP is connected. Cue: turn the setting on. Record whether the open MRP connection
  closes. If it stays open, the script sends a disconnect and a connect: the MRP join is refused,
  and the log has the warning of the join and the info line. A Remote request then gives one
  refused MRP try, the warning of Decision 5, and the text on `Configure <name>`. A second Remote
  request gives one more line and keeps the mark. `Pair a device again` ends with the text and
  without the page `Connecting to <name>`
  - Result 2026-12-30, tvOS 27.3, `home_only_access` passed. Before the change: MRP open, no
    mark. After the setting was turned on, the open MRP connection stayed for the 5 s that the
    step waits
  - Each of the two Remote requests (a standby and a wake) gave the warning of the failed MRP
    join and one info line, no full connect, the mark on the remove page and the text on the
    configure page. The refusal came in the MRP join both times, so the warning outside the
    join (`MRP not connected, ...`) was not seen on the device
  - `Pair a device again` ended with `AUTHORIZATION_ERROR`, showed no page and logged
    `pairing not started`
- [x] 6.2 Part 2. Cue: turn the setting off. A Remote request connects MRP, and the mark is
  gone
  - Result 2026-12-30: MRP open 102 ms after the wake, no line of a refusal, the mark ended
- [x] 6.3 On the Remote, after the maintainer's approval, with the setting on: a setup with
  `Pair a device again` shows the text of the spec in full on the screen of the Remote. Then
  the setting is turned off again
  - Result 2026-12-30, on the Remote: `Pair a device again` showed the text in full, `The Apple
    TV allows only people of its home. Change "Allow Access" in its AirPlay settings and try
    again.`
