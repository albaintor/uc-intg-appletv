# Tasks

Rules for all phases: run no cargo command while code is still edited. Make no new target folder.
Phase 1 comes first; its device checks are done, and task 1.3 needs the new ratv revision. Phase
2 depends on 1. Phase 3 depends on 2. Phase 4 depends on 2, its tasks 4.3 and 4.4 depend on 3.3
(the set of marks), and 4.3 depends on 3.4 (the request of the setup). The docs of phase 5 share
no file with 2 to 4 and can be written next to them; task 6.3 checks them against the code. Phase
6 depends on 2 to 5. Phase 7 needs an Apple TV and comes last.

## 1. Evidence and ratv

- [x] 1.1 Device check: a pairing with `Require Password` on. Run by the maintainer on
  2026-12-30 with the ratv example `airplay_password_probe` (a test tool in a ratv checkout), on
  one Apple TV 4K with tvOS 27.3.1, reported by the ratv maintainers. Each pairing added a
  paired device on the Apple TV
  - With the setting on, the Apple TV accepts the start of a Companion pairing and of an AirPlay
    pairing and shows no PIN (5 pairing starts). With the setting off, the PIN shows (1 run)
  - A pairing that ends with the AirPlay password in place of the PIN works over Companion and
    over AirPlay (one run each). An MRP connect with the new pairing key and the same password
    then worked. So a pairing that ends shows that the password is right
  - Result: the first plan (a PIN, then the password, then a check connect) does not work. The
    plan now has the password page in place of the PIN page, and ratv has
    `finish_with_password` for it (`0825af3`)
  - Not checked: a wrong password in a pairing (task 7.1 checks it), other models and tvOS
    versions
- [x] 1.2 Device check: wrong passwords at MRP connects. Run by the maintainer on 2026-12-30
  with the `wrong` step list of the same tool and an already paired client; the tool sent each
  connect itself and logged its result and time
  - Wrong passwords 1 to 7 are each refused in 30 to 125 ms (`is_password_rejected`). Number 8
    gets status 453: the Apple TV has locked its password check. It shows nothing on its screen
  - Three connects with no password, 8 s later, each get `is_password_required`
  - About 12 minutes later, after the setting was turned off and on, a connect worked
  - With the setting off, a connect with a password set connects
  - The maintainer states: the Apple TV refuses a password of digits only as too simple, and the
    password is set anew each time the setting is turned on
  - Not known: how long the lock lasts, what ends it, whether connects with no password count
    toward it, whether a wrong password in a pairing counts toward it, whether the right
    password also gets status 453 during the lock
  - Result: the maintainer decided on 2026-12-30 that a stored password that the Apple TV did
    not accept is not sent again until the setup stores a password (also the same one), the
    device gets another pairing, address or identifiers, or the driver or the device starts
    again; that a locked check is handled as a rejected password; and that a device without a
    stored password still tries when a Remote asks. ratv has `is_password_locked()` for status
    453 (`0825af3`)
- [x] 1.3 Pin `ratv` and `ratv-hap` in `Cargo.toml`, and `ratv` in `tools/remote-sim/Cargo.toml`,
  to `0825af3` or a later commit of ratv `main`. Add `ratv-airplay` at the same revision as a
  dev-dependency (the maintainer approved it on 2026-12-30), and name its license here. Update the
  list of third-party licenses (`tools/third-party-licenses.sh`) for the new crate `md-5`. Read
  the ratv changelog from `055ef42` to that commit and list here what else changes for the
  driver. Check against the source of that commit: each ratv fact of design.md, Context (they
  are written there as reported, not checked), with `finish_with_password` on the three prompts,
  the error of an empty password, the error of a wrong password in a pairing, and
  `is_password_locked()` with the other helpers of `PasswordLocked` (`is_network_down`,
  `is_refused` and `is_other_device` must be false); how the driver gets the secret text type;
  that ratv never logs the password; that no error that an AirPlay connect or a pairing with a
  password can return has the password or the answer to the challenge in its `Display` or `Debug`
  text; what ratv logs with the feature `sensitive-logs` at a connect and at a pairing with a
  password (if it logs the password or the answer to the challenge, name it in the logging spec
  and in `README.md`); how a test of the driver makes a value of each of the three password
  errors (if it cannot, ask ratv). Verify: `cargo check --locked --all-targets` passes for the
  driver and for tools/remote-sim, and the list is written here
  - Pin: `9f9202e`, the head of ratv `main` on 2026-12-30. It is `0825af3` plus one commit that
    only moves OpenSpec files. `cargo check --locked --all-targets` passes for the driver and for
    tools/remote-sim
  - `ratv-airplay`: MIT OR Apache-2.0 (`license.workspace` of the ratv workspace). `md-5` 0.11.0
    is in `THIRD-PARTY-LICENSES.md` under the MIT License
  - What else the range `055ef42` to `9f9202e` changes for the driver: nothing that the driver
    uses. A connect without a password to an Apple TV that requires one gives
    `PasswordRequired` in place of `Status(401)`, so the error text in the log differs.
    `ratv_mrp` compares the tint color by its bits, and `ratv_hap` has a new test helper. The
    other commits change fuzz targets, tests and docs
  - Checked against the source, each as design.md, Context, says:
    `ClientOptions::airplay_password` (`crates/ratv/src/options.rs:128`, default `None`); the
    getter (`crates/ratv-discovery/src/collector.rs:245`); `finish_with_password` on the three
    prompts (`crates/ratv/src/apple_tv.rs:188`, `crates/ratv/src/companion/pairing.rs:120`,
    `crates/ratv/src/mrp.rs:519`); an empty password gives
    `Error::InvalidArgument(Argument::Password)` before a send (`crates/ratv/src/lib.rs:155`); a
    wrong password in a pairing gives `Error::Hap(Device(Authentication))` in the tests with the
    fake devices of ratv, over Companion and over AirPlay, so `is_auth` is true
  - The three password errors (`crates/ratv/src/error.rs:511`-`:536`): each helper is true for
    its own error only. For all three, `is_rejected` is true, and `is_auth`, `is_transient`,
    `is_network_down`, `is_refused` and `is_other_device` are false: the last three match only
    an IO error or a pairing error
  - The secret text type: `ratv::SecretString` and `ratv::ExposeSecret`
    (`crates/ratv/src/lib.rs:174`)
  - The password text is hashed as it is, with no trim and no change of its Unicode form
    (`crates/ratv-airplay/src/rtsp.rs:190`)
  - Logs: ratv logs `password challenge` and `password accepted`, never the password, its hash
    or the answer to the challenge. The feature `sensitive-logs` adds MRP and Companion
    messages only, not the requests of a connect or of a pairing. `crates/ratv/tests/logs.rs`
    checks both cases; its head says that the CI of ratv runs it with and without the feature
    (not checked here). So the logging spec and `README.md` need no extra text
  - Error texts: the three password errors have fixed `Display` texts and no data, and `Debug`
    is derived on variants without data. The pairing errors hold no secret
  - A test makes each error as `ratv::Error::from(ratv_airplay::Error::PasswordRequired)`, and
    the same for `PasswordRejected` and `PasswordLocked`

## 2. Stored password (depends on 1)

- [x] 2.1 `src/config_store.rs`: `AirplayPassword` (Decision 1 of design.md) and
  `DeviceConfig::airplay_password`; one length rule (1 to 255 characters) for the read check,
  for `DeviceConfig::check` (reason `the AirPlay password is empty or longer than 255
  characters`) and for the setup; the read drops a value that is not a text, is empty or is too
  long, and names the field in the line of replaced values; `null` gives no password without a
  warning; `None` is not written. Update every place that builds a `DeviceConfig`
- [x] 2.2 Tests in `src/config_store.rs`: `a_device_without_a_password_writes_no_field`,
  `a_password_is_stored_unchanged` (letters outside ASCII, a space at the end, special
  characters, a tab and a line break), `a_bad_password_is_dropped_and_named` (a number, an empty
  text, 256 characters; the list of replaced fields has the field name),
  `a_null_password_gives_none_without_a_warning`, `debug_of_a_device_hides_the_password`,
  `a_password_of_255_characters_outside_ascii_is_kept` (counted as characters),
  `check_refuses_a_password_that_is_too_long` (the exact reason)
- [x] 2.3 Test in `src/driver/manager.rs`, next to `found_values_keep_unknown_fields`:
  `found_values_keep_the_password`

## 3. Connection (depends on 2)

- [x] 3.1 `src/device/actor/connect.rs`: `client_options` sets the password of the config
- [x] 3.2 `src/device/mod.rs`, `src/device/actor/mod.rs` and `src/device/actor/connect.rs`
  (Decision 4): the check for a password error (required, rejected and locked); the value
  `refused` and `mrp_allowed`; `companion_first` and `connect_endpoints` return the MRP error of
  a connect; `connect_device` keeps a password error of its first call and leaves the AirPlay
  endpoint out of its second; each place that can connect MRP asks `mrp_allowed`; each MRP
  connect that ends with a password error stores the password that it used; the five places
  that clear `refused`, and no other, where `connect_asked` clears only "no password"; the log
  lines of the spec, with their three cases. The rules are in functions that need no Apple TV
  handle (the five points at the end of Decision 4), so that the tests of 3.5 reach them through
  `Step` and `Run`
- [x] 3.3 `src/device/mod.rs`, `src/device/actor/mod.rs`, `src/driver/link.rs`,
  `src/driver/manager.rs`, `src/main.rs` and a second set, `PasswordMarks` with its mark
  `PasswordMark` in `src/driver/lost_pairing.rs`: types of their own around the set logic of
  `LostPairings`, so that a swap of the two sets or marks does not compile
  (Decision 5): `DeviceEvent::PasswordNeeded`, the second set, the mark of each link, its removal
  with the device and after a panic. The module docs of `src/driver/link.rs`, which list each
  `DeviceEvent`, name the new event
  - `main` gives the set to the manager here. Task 4.3 gives it to `apple_tv_flow`
- [x] 3.4 Decision 6. `src/device/actor/mod.rs`: `update_config` with another password (each row
  of the table). `src/driver/host.rs`: `HostRequest::PasswordStored` and
  `ManagerHost::password_stored`. `src/device/mod.rs`: `DeviceMsg::PasswordStored`.
  `src/driver/manager.rs`: the request sends the message to the actor of the device, and a
  device without an actor gets none. `src/device/actor/mod.rs`: the message is handled as
  another password, without a config change
- [x] 3.5 Tests in `src/device/actor/connect.rs` and `src/device/actor/tests.rs`. Actor tests
  have no fake Apple TV: each test asserts the value of `refused`, the mark event and whether the
  missing-protocol timer is set, not that a connection opens:
  `the_options_have_the_stored_password`, `a_password_error_stops_the_missing_tries` (required,
  rejected and locked; fails without the new arm, because the timer goes on),
  `a_password_error_keeps_the_status_connected`, `the_password_log_lines_have_the_text_of_the_spec`
  (no stored password, a stored password and a locked check, in the join and outside it; the
  texts come from functions without IO, as `lost_features` does; the tests of the driver cannot
  read the log, so task 6.1 checks the count and the levels),
  `a_password_error_sends_the_mark_event_and_no_status`, `an_open_mrp_clears_the_mark`,
  `a_disconnect_keeps_the_mark`,
  `companion_first_returns_the_mrp_error` (Companion slow and MRP fails; both fail),
  `a_slow_companion_with_a_password_error_starts_no_join`,
  `found_values_keep_the_refused_password` (a connect and a try that end with a found address:
  `refused` and the mark stay),
  `a_search_after_a_password_error_leaves_out_mrp` (the second call of one connect has no AirPlay
  endpoint, and `refused` holds the password),
  `the_connects_after_a_failed_connect_leave_out_mrp` (Companion fails and MRP has a password
  error; fails without `mrp_allowed`),
  `companion_back_after_a_password_error_starts_no_mrp_try`,
  `a_slow_companion_starts_no_mrp_while_the_password_is_refused`,
  `only_the_airplay_endpoint_and_a_password_error_marks_and_searches`,
  `a_lost_connection_sends_no_refused_password`,
  `a_command_that_starts_a_connect_sends_no_refused_password` (these two also cover a device
  with no stored password: `refused` holds "no password", and no MRP connect starts),
  `a_command_in_the_wait_of_a_disconnect_sends_no_refused_password`,
  `an_ask_with_an_empty_refused_value_starts_no_try`,
  `a_remote_that_asks_sends_no_stored_password_again` (a rejected password and a locked check;
  not connected, connected without MRP, in the wait of a disconnect, and while a connect without
  MRP runs: `refused` and the mark stay, no try starts, and the endpoints of a connect have no
  AirPlay endpoint),
  `a_standby_end_that_a_command_finds_sends_no_stored_password_again`,
  `a_required_error_with_a_stored_password_is_not_tried_when_a_remote_asks` (the rule is by the
  value of `refused`),
  `a_remote_that_asks_tries_mrp_of_a_device_without_a_password` (not connected, connected
  without MRP, in the wait of a disconnect, and while a connect without MRP runs; the mark stays
  during the try; a password error stops the tries again),
  `a_standby_end_that_a_command_finds_tries_mrp_of_a_device_without_a_password`,
  `a_refused_password_stored_again_is_tried` (another password between),
  `the_same_password_stored_again_is_tried` (the message `PasswordStored`: `refused` and the
  mark are cleared, and each row of the table of Decision 6 holds; a password error of the new
  try marks the device again and starts no further try; `cfg_version` stays; with a config
  change of the play/pause option before the message, and with one after it, the password is
  tried and `refused` and the mark are cleared),
  `a_new_actor_has_no_refused_password` (a command starts its first connect: the endpoints have
  the AirPlay endpoint), `a_new_password_with_a_new_address_reconnects_and_clears_the_mark`,
  `a_new_pairing_or_address_tries_mrp_once`,
  `a_new_pairing_or_address_clears_the_mark` (also of a device that is not wanted),
  `a_new_password_tries_mrp_at_once`, `a_new_password_during_a_try_starts_a_new_try` (the running
  try fails with a password error: no mark, a new try; it fails with another error: a new try
  at once, the waits from the start),
  `a_new_password_during_a_connect_joins_with_it` (the connect ends with Companion and a password
  error of the earlier password: no mark, a join),
  `a_password_stored_during_a_connect_without_mrp_is_tried_at_its_end` (the connect left out MRP
  and ends with a handle without MRP; two cases: another password, and the message
  `PasswordStored` for the same password entered again; the join or a try starts),
  `another_option_during_a_try_sends_no_refused_password` (fails with a comparison by
  `cfg_version`),
  `a_new_password_with_mrp_open_keeps_the_connection`,
  `a_new_password_starts_no_connect_of_a_device_that_is_not_wanted`,
  `a_new_password_in_the_wait_of_a_disconnect_is_tried_when_wanted_again` (the timer is set, no
  try while not wanted),
  `a_new_password_clears_the_mark_of_a_device_that_is_not_connected`,
  `a_pairing_error_is_not_a_password_error`. The tests make the three password errors with
  `ratv-airplay`. The requirement `A connect that leaves out MRP logs no password line` has no
  unit test: no code writes a password line at a connect, and the line of a connection without
  MRP is written where a handle is needed; `a_lost_connection_sends_no_refused_password` asserts
  that `refused` stays and that no mark event goes out, which is where the password lines are
  written. No run of task 6.1 reaches a password error without Companion, so the count of the
  log lines of that case is not tested
  - One more test, `a_connect_end_has_its_password_error`: the end of a device connect gives
    its kept password error, or its own error when that is a password error
  - Tests of the end of a try and of a device connect, through the functions that the spawned
    work calls with its result. `the_options_have_the_stored_password` also checks that the
    password that comes with the options is the one in them
    - `a_try_that_ends_stores_the_password_that_it_started_with`: the config gets another
      password while the try runs; `refused` holds the password of the try, no mark, a new try
    - `a_try_that_ends_with_a_password_error_marks_the_device`: the config is unchanged;
      `refused` holds its password, the mark event goes out, and the timer is not set
    - `a_connect_that_ends_stores_the_password_that_it_started_with`: the same as the first,
      for a failed connect with a kept password error, with one after a search that found
      nothing, and with a password error of its own; the next connect has the AirPlay endpoint
    - `a_connect_that_ends_with_a_password_error_marks_the_device`: the config is unchanged;
      the mark event goes out, and the next connect has no AirPlay endpoint
    - Not tested, because they need an Apple TV handle: an end with a handle (`Link::New` with
      `refused`, the join endpoints, and `mrp_opened` in `on_connected`), a try that ends with a
      new handle or with nothing missing, the warning of a failed MRP join, and the start of a
      try (`retry_missing_at`), which takes its options and password from the same function as
      the start of a connect
    - Not tested, because `connect_device` searches the network: that it keeps the password
      error of its first call and gives it to the plan of its second call. The tests call the
      plan functions. Task 7.1 counts the password lines of one connect on a device
  - These tests guard against designs that were rejected and pass also without the new arm:
    `a_password_error_keeps_the_status_connected`, `a_new_actor_has_no_refused_password`,
    `an_ask_with_an_empty_refused_value_starts_no_try` and
    `a_new_password_starts_no_connect_of_a_device_that_is_not_wanted`
- [x] 3.6 Tests: in `src/driver/link.rs`, `a_password_event_sets_the_mark_and_keeps_the_hold`
  (the event does not start the connected hold and does not forget the position pair); in
  `src/driver/host.rs`, `a_password_request_has_the_key`; in `src/driver/manager.rs`, next to the
  tests of the pairing mark, `a_removed_device_loses_the_password_mark`,
  `a_panic_clears_the_password_mark` and `a_password_request_reaches_the_actor` (the actor gets
  `PasswordStored` and no `UpdateConfig`; a device without an actor and a key that is not
  configured get nothing)

## 4. Setup (depends on 2; 4.3 and 4.4 depend on 3.3; 4.3 depends on 3.4)

- [x] 4.1 `src/setup/mod.rs`: `Found::password_required` from the ratv getter; `Network` gets
  `finish_with_password`, and the `Ratv` type calls `finish_with_password` of the ratv prompt
  (Decision 3). `Network` gets no connect
  - The line of `Found::new` that reads the ratv getter has no unit test: a test of the driver
    cannot build a ratv `Device` (the type is `non_exhaustive`). Task 7.1 covers it on a device
- [x] 4.2 `src/setup/pages.rs` and `src/setup/mod.rs` (Decisions 2 and 3): the page
  `AirPlay password` with the password field `airplay_password` (no pattern, empty at first), in
  place of the PIN page in `pair_with` when the flag is set, for `pair` and for `pair_again`; a
  stored password is never used for a pairing; the entered password is stored with the device,
  and a pairing without the flag keeps a stored password; the three error texts of the spec; the
  rules of a wrong PIN for a wrong password (a new pairing start, the same waits, at most 3),
  with the log line `wrong AirPlay password <n> of 3, pairing again: <error>` and the password
  text for the last one. The password is not trimmed; a missing value counts as empty; an empty
  or too long password is asked again without a call of ratv. The PIN page gets the label field
  with the text of the spec for an Apple TV that shows no PIN
- [x] 4.3 `src/setup/pages.rs`, `src/setup/mod.rs` and `src/main.rs`: the password field
  of `Configure <name>` and its three reasons to show; the text above it while the device is
  marked; an empty field is always accepted and keeps the stored password; a password that is
  too long is asked again; no connect. When the field is not empty and equals the stored
  password, the setup sends `password_stored`; in every other case it sends no `password_stored`
  request (the `start_again` request of `to_store` stays)
  (Decision 6). `apple_tv_flow` gets the second set as a new argument, so its call in `main`
  (`src/main.rs:100`) changes too
- [x] 4.4 `src/setup/mod.rs`: `attention` returns `Pair again` first, then
  `AirPlay password needed`. `locales/en_US.json`: the backup note
  (`setup.devices.backup.note`)
- [x] 4.5 Tests in `src/setup/tests.rs`, with the fake `Network`; a wrong password is the pairing
  error of a wrong PIN, made with `ratv-hap`:
  `a_new_device_with_the_flag_gets_the_password_page` (page order: `Connecting to <name>`,
  password, device, and no PIN page; the field is a password field without a pattern and without
  a value; the fake gets one `pair`, one `finish_with_password` and no `finish`; the device is
  stored with the password),
  `a_new_device_without_the_flag_gets_the_pin_page` (no password page; stored without a
  password),
  `an_empty_or_missing_password_is_asked_again` (the fake gets one `pair` and no finish),
  `a_password_is_used_as_entered` (letters outside ASCII, a space at the end; the fake gets the
  same text),
  `a_password_of_256_characters_is_asked_again` (on the password page and on the configure page;
  the fake gets no finish),
  `a_wrong_password_asks_again_with_a_new_pairing` (the text of the page; the fake gets two
  `pair` calls),
  `a_start_after_a_wrong_password_is_tried_again`,
  `another_error_after_a_wrong_password_ends_the_setup`,
  `the_third_wrong_password_ends_the_setup` (the kind, the text, three finish calls, nothing
  stored),
  `a_password_page_that_shows_again_has_no_value`,
  `pair_again_with_the_flag_asks_for_the_password` (with and without a stored password; the fake
  never gets the stored one; the entered one is stored),
  `a_new_pairing_of_a_configured_apple_tv_asks_for_the_password`,
  `a_pairing_without_the_flag_keeps_the_stored_password` (the PIN page shows),
  `the_pin_page_has_the_text_for_no_pin`,
  `configure_shows_the_field_for_each_reason`, `configure_without_a_reason_has_no_field`,
  `configure_shows_the_text_for_a_marked_device`, `an_empty_configure_field_keeps_the_password`,
  `an_empty_configure_field_is_accepted_when_announced_and_not_stored`,
  `a_marked_device_that_is_not_found_accepts_an_empty_field`,
  `a_configure_password_is_stored_as_entered`, `configure_starts_no_pairing` (the fake gets only
  the scan),
  `the_stored_password_entered_again_sends_the_request`,
  `another_or_an_empty_configure_password_sends_no_password_request` (a `StartAgain` request is
  fine),
  `the_password_mark_shows_and_the_pairing_mark_wins`, `merged_keeps_the_password_of_the_editor`,
  `the_backup_has_the_password_and_a_restore_stores_it`, `the_backup_note_names_the_passwords`.
  The `***` of the message tracing is behavior of the library and is not tested again. The
  tests of the driver cannot read the log: task 6.1 checks the line of a wrong password

## 5. Docs

- [x] 5.1 ADR 0036 and its row in `docs/adr/README.md` exist, and the row of ADR 0006 names the
  part that ADR 0036 supersedes
- [x] 5.2 `README.md`: the setup section names the AirPlay password page, and that it shows in
  place of the PIN page when the Apple TV announces `Require Password`. The troubleshooting part
  gets two items. One for an Apple TV that shows no PIN: `Require Password` is on; start the
  setup again, or turn the setting off for the pairing. One for missing media info with
  `Require Password` on, with the text on `Configure a device` and the mark. It says plainly:
  the Apple TV locks its password check after 7 wrong passwords and shows nothing on its screen;
  the driver does not try a stored password again that the Apple TV did not accept, until the
  password is entered again in `Configure a device` (also the same one), the device is paired
  again or gets another address in the setup, or the driver starts again; the password has to be
  entered again after it was changed on the Apple TV, after the setting was turned off and on,
  and after a lock has ended; a device without a stored password tries again when a Remote
  wakes. The backup text, the text about what `config.json` contains and the security text about
  the WebSocket port and the `RUST_LOG` trace name the AirPlay password
- [x] 5.3 `docs/ARCHITECTURE.md`: the setup flow (the password page in place of the PIN page,
  the pairing that ends with the password, the request of the setup for the same password), the
  device connect and the missing-protocol tries (the refused password, the connects without
  MRP, and when a password is sent again), the new event, the new message and the second mark,
  the config fields, the texts about what `config.json` and the backup hold
- [x] 5.4 `CHANGELOG.md`, `## [Unreleased]`, `### Added`: support for an Apple TV that requires an
  AirPlay password

## 6. Test tool and checks (depends on 2 to 5)

- [x] 6.1 `tools/remote-sim`. It reads the AirPlay password from an environment variable and
  never logs it. Its oracle connection sends that password
  - A guard against a lock of the password check, in every run: after the first password error
    (required, rejected or locked) of its own connection, remote-sim makes no more MRP connect
    of its own in that run and prints a text that names the environment variable. Today
    `reopen_mrp` (`tools/remote-sim/src/checks.rs:269`) and `reconnect_oracle` (`:9347`) connect
    again. A run without `--wrong-password` stops when the driver log has a line of a password
    that is not accepted, of a locked check, or of a wrong password in a pairing. So a wrong or
    old password in the environment variable costs at most 3 wrong passwords in one run: 1 of
    remote-sim, and 1 or 2 of the driver. In the check `airplay_password` with
    `--wrong-password`, the step that sends a wrong password runs only after the step with the
    password of the environment variable passed. `pair-driver --wrong-password` sends its wrong
    password first and ends after one more password that is not accepted
  - `pair` of remote-sim (`tools/remote-sim/src/oracle.rs:101`) ends its pairing with the
    password of the environment variable when the Apple TV announces `Require Password`, and
    with the PIN from the terminal when not. Without the variable it starts no pairing and ends
    with a text that names it
  - `pin-retry` sends a wrong secret on purpose: it starts no pairing and ends with a text when
    the Apple TV announces `Require Password`
  - The pairing flows (`pair-driver`, `wrong_creds`) answer the password page, when the driver
    shows it in place of the PIN page, with the password of the environment variable. Without
    the variable they end with a text that names it. `pair-driver --wrong-pin` ends with a text
    and sends nothing when the password page shows
  - `pair-driver --wrong-password`, a new opt-in option, sends one wrong password first: the
    password page must show again with its text, and the driver log must have
    `wrong AirPlay password 1 of 3`. Then it sends the password of the environment variable. It
    sends 1 wrong password. When the password of the environment variable is not accepted
    either, it ends and sends no third password
  - A check `airplay_password`, which runs only with `--only airplay_password` and makes no
    pairing: it starts the driver with the password of the environment variable in its copy of
    `config.json` and checks that MRP connects. Only with the option `--wrong-password`, it then
    starts the driver with a wrong password in that copy and checks the log lines of a password
    that is not accepted, that the status stays connected, that the log has one line of the
    password error, and the mark on the remove page; then it sends a standby and a wake and
    checks that the log has no new password line. It sets the file back at the end, also after
    a failure. The driver sends 1 wrong password in this run, or 2 when one connect sends it
    twice (design.md, risks). The start text of the option names both numbers and the lock
    after 7
  - A check `airplay_password_setting`, which runs only with `--only airplay_password_setting`
    and names in its start text that it lets the driver connect without a password while the
    Apple TV requires one. It gives the cues of task 7.2 where the person has to change the
    setting on the Apple TV, sends the standby, the wake and the setup steps itself, and checks
    the mark, the log lines and the MRP state after each. It starts the driver with a copy of
    `config.json` without the password, sets the file back at the end, and its own connection
    to the Apple TV uses Companion only in this check. It sends no wrong password. It logs each
    action with its time
  - In each run where the environment variable is set, remote-sim searches the driver log, its
    own log and its results file for the password and for the wrong password: neither is there
  - Add the items to `tools/remote-sim/README.md`, next to `wrong_creds`
  - Done, with these differences. The variable is `AIRPLAY_PASSWORD`; the driver does not get
    it. The run stops at the end of the check in which the line shows, not in the middle of it,
    and the driver is not started again after the line. After its first password error, the
    second connection goes on with Companion only. `pair-driver --wrong-password` sends nothing
    when the PIN page shows. The search finds the password as plain text only, not in an escaped
    form. Not run against an Apple TV: task 7 does that
- [x] 6.2 Break checks in one run, each as its own break: no arm for the password error
  (`a_password_error_stops_the_missing_tries` fails); a password error check without the locked
  error (the same test fails); a device connect that does not ask `mrp_allowed`
  (`the_connects_after_a_failed_connect_leave_out_mrp` fails); a second call of
  `connect_device` with the AirPlay endpoint (`a_search_after_a_password_error_leaves_out_mrp`
  fails); `set_config` that clears `refused` (`found_values_keep_the_refused_password`
  fails); `refused` cleared at a lost connection (`a_lost_connection_sends_no_refused_password`
  fails); `connect_asked` that clears a `refused` value with a password
  (`a_remote_that_asks_sends_no_stored_password_again` fails); a comparison by `cfg_version`
  (`another_option_during_a_try_sends_no_refused_password` fails); a trim of the entered
  password (`a_password_is_used_as_entered` fails); a derived `Debug` on the password type
  (`debug_of_a_device_hides_the_password` fails); a mark that a disconnect clears
  (`a_disconnect_keeps_the_mark` fails); the mark as a `Connected` status event
  (`a_password_event_sets_the_mark_and_keeps_the_hold` fails); `reconnect_for_config` for a new
  password (`a_new_password_tries_mrp_at_once` fails, because Companion closes); a stored
  password that a pairing uses (`pair_again_with_the_flag_asks_for_the_password` fails); no
  limit of the wrong passwords (`the_third_wrong_password_ends_the_setup` fails); a request for
  each password of the configure page
  (`another_or_an_empty_configure_password_sends_no_password_request` fails); a configure page that
  requires the field (`an_empty_configure_field_is_accepted_when_announced_and_not_stored` fails)
- [x] 6.3 Check the docs of phase 5 against the code: each page text, log line and field name in
  `README.md`, `docs/ARCHITECTURE.md` and ADR 0036 is the one of the code. ADR 0036 is still
  proposed at this point: where it differs, change the code, the ADR or the other artifacts
- [x] 6.4 After 6.3: the status line of ADR 0036 becomes `Accepted, supersedes part of
  ADR-0006`; in `docs/adr/README.md` the status of the row of ADR 0036 becomes `Accepted,
  supersedes part of 0006 (MRP while the AirPlay password is refused)`, and the row of ADR 0006
  ends with `superseded by 0036`, without `(proposed)`. Verify: the three places show these
  texts. ADR 0036 is not edited after this
- [x] 6.5 `tools/fmt-comments.sh --check` and `OPENSPEC_TELEMETRY=0 npx --yes --ignore-scripts @fission-ai/openspec@2.4.1 validate --changes --strict --no-interactive`
- [x] 6.6 Run the full check set of README.md, Development, once, with the checks of
  tools/remote-sim

## 7. Device tests (depends on 6; each run needs the maintainer's approval)

The runs of 7.1 send at most 3 wrong passwords to the Apple TV in all when each runs once; 7.2
and 7.3 send none. Both counts hold only when the password of the Apple TV, the password of the
environment variable and the password that the person types on the Remote are the same. With
another password in the environment variable, each run of remote-sim sends up to 3 wrong
passwords more before it stops, and its `pair` sends 1 (task 6.1). The Apple TV locks its
password check after 7. The approval of a repeated run names the count so far.

- [x] 7.1 With a real Apple TV and `Require Password` on. Precondition: remote-sim has a valid
  pairing of its own; if not, run remote-sim `pair` first, which ends the pairing with the
  password of the environment variable (task 6.1) and adds a paired device on the Apple TV.
  Then: remote-sim `pair-driver` (the password
  page in place of the PIN page; the pairing adds a paired device on the Apple TV), then
  `--only airplay_password`, then again with `--wrong-password` (1 or 2 wrong passwords), then
  `pair-driver --wrong-password` (1 wrong password; note the error of the wrong password, which
  ratv checked only with its fake device). Each check passes. Write the results here
  - Run by the maintainer on 2026-12-30 on one Apple TV 4K with `Require Password` on. Each run
    passed, and `password_search` passed in each. The runs sent 2 or 3 wrong passwords in all
  - remote-sim `pair` was not needed: the pairing of remote-sim was still valid
  - `pair-driver`: the password page showed in place of the PIN page, so the found Apple TV has
    the flag (the line of `Found::new`). The pairing was saved. It added a paired device
  - `--only airplay_password`: MRP connected with the stored password, 203 ms after the driver
    start. The log had 0 warnings
  - `--only airplay_password --wrong-password`: one connect logged one password error, as the
    warning of the failed MRP join (`MRP did not connect: the device did not accept the AirPlay
    password`) and one info line. The status stayed connected, and the remove page marked the
    device. After a standby and a wake the driver was connected without MRP, with no new
    password line, and the device was still marked. The driver sent 1 or 2 wrong passwords; the
    run does not show which
  - `pair-driver --wrong-password`: the error of a wrong password in a pairing on a real device
    is `device error: authentication failed`, so `is_auth` is true as with the fake device of
    ratv. The log had `wrong AirPlay password 1 of 3, pairing again: device error:
    authentication failed`, the password page showed again with its text, and the pairing with
    the right password then worked. So one wrong password in a pairing does not stop the next
    pairing. It sent 1 wrong password and added a paired device
- [x] 7.2 remote-sim `--only airplay_password_setting`, on its cues, in this order ("a Remote
  asks" is a standby and a wake that remote-sim sends): start with the setting off and a device
  without a stored password, MRP open; the setting turned on, with a password that has `å`,
  `ö`, a space and special characters (note whether the open MRP connection stays); a Remote
  asks: the device is marked, and the log has the line of a needed password; the setting turned
  off; a Remote asks: MRP connects and the mark ends; the setting turned on again with the same
  kind of password; a Remote asks: the device is marked; the password stored with
  `Configure a device` connects MRP at once and ends the mark; the setting turned off (note
  whether the open MRP connection stays); a Remote asks: MRP connects again with the password
  set.
  Write each result here
  - Run by the maintainer on 2026-12-30 on the same Apple TV. The last run passed, with
    `password_search`. It sent no wrong password
  - 1. Setting off, no stored password: MRP open 204 ms after the driver start, no mark
  - 2. Setting turned on: the open MRP connection stayed
  - 3. A Remote asks: the warning of the failed MRP join and one info line of a needed
    password, connected without MRP, marked
  - 4. Setting off, a Remote asks: MRP open after 102 ms, the mark ended
  - 5. Setting on again, a Remote asks: the same lines as in 3, marked
  - 6. The password stored with `Configure a device`: MRP open after 104 ms, the mark ended
  - 7. Setting turned off: the open MRP connection stayed
  - 8. Setting off, a Remote asks: MRP open after 101 ms with the password stored
  - The password of that run had only ASCII letters and digits. A run of
    `--only airplay_password` after it covered the other kind: the maintainer set a password
    with `å`, `ö`, a space and special characters on the Apple TV (the maintainer states the
    kinds; this check does not report them), and MRP connected with it, 101 ms after the driver
    start. A later full run of the on and off steps also passed, notes 1 to 8, with a password
    that has letters outside ASCII, and no space and no special characters, as the note of the
    tool reports
  - Six runs before it failed, each by a mistake in the test setup, not by the driver. In three,
    the Apple TV had another password than `AIRPLAY_PASSWORD` when step 6 stored it: the driver
    logged `AirPlay password not accepted`, marked the device and made no other try. In three,
    the setting was on at the start with a new password, and the start steps of remote-sim ran
    the driver with the old password that `pair-driver` had stored in `config.json`; the stored
    password was then removed from that file. These runs sent 6 wrong passwords or more. The
    Apple TV answered each as not accepted and never as locked; the setting was turned off and
    on between most of them. The maintainer thinks that each turn from off to on sets the count
    of the Apple TV back; that is not proven
  - Seen in these runs: the Apple TV offers a password of its own each time the setting is
    turned on, and the person can type another one
- [x] 7.3 On the Remote, after the maintainer's approval (each pairing adds a paired device on
  the Apple TV): a new setup with the setting on shows the password page in place of the PIN
  page and hides the typed text, and the media info shows after it; `Configure a device` shows
  the password field and hides the typed text; `Pair a device again` of the connected device
  shows the password page again, and the media info shows after it; a new setup with the
  setting off shows the PIN page with the text for an Apple TV that shows no PIN. The password
  of the Apple TV has `å`, `ö`, a space and special characters and is typed on the Remote; a
  password that the Apple TV does not accept there counts toward the total above (at most 3 in
  one setup). Write the result here
  - Run by the maintainer on 2026-12-30 on a Remote 3 with the new driver installed, and the
    same Apple TV. Each step passed, as the maintainer reports. The password had `å`, `ö`, a
    space and special characters and was typed on the Remote. No wrong password was sent
  - A new setup with the setting on: the password page showed and no PIN page, the typed text
    was hidden, one password was enough, and the media info showed after it
  - `Configure a device`: the page showed the password field and hid the typed text
  - `Pair a device again` of the connected device: the password page showed again, the pairing
    worked, and the media info showed after it
  - A new setup with the setting off: the PIN page showed with the text for an Apple TV that
    shows no PIN, the Apple TV showed the PIN, and one PIN was enough
  - A later run on the Remote with one wrong password: the password page showed again with
    `The Apple TV did not accept the AirPlay password.`, and its field was empty. It sent 1
    wrong password

## Workflow follow-up

- Archive the change in its own commit after the work commits, when tasks 7.1 to 7.3 are done.
