# Design

## Context

Current State Analysis, measured against `2e27e49` (driver) and the ratv pin `9f9202e`.

The Apple TV setting: `Allow Access` in the AirPlay settings has the values `Everyone`,
`Anyone on the Same Network` and `Only People Sharing This Home`. With the last one, the Apple
TV refuses a client that is not in the home.

What the driver does today, read from the code and not run on a device:

- The setup keeps one value of the search for a found Apple TV, `password_required`
  (`src/setup/mod.rs:192`), which `Found::new` reads from ratv (`src/setup/mod.rs:209`). It does
  not read the access setting.
- `setup_error` (`src/setup/mod.rs:709`) has 7 arms, and none names the access setting. With
  the new ratv revision, the AirPlay form of the error matches none of the first 6, so it gets
  the text of the library for an unexpected failure (`src/setup/mod.rs:720`). The Companion
  form is a `PairingStep`: the third arm (`src/setup/mod.rs:714`) reads its source, and the
  text follows the kind of that source (task 1.1 records which text each form gets today).
- A start of a pairing is tried again only after a wrong secret and only for an error with
  `is_transient` (`src/setup/mod.rs:867`-`:871`).
- The actor has one reason to leave out MRP: the refused AirPlay password, `Self::refused`, read
  by `mrp_allowed` (`src/device/actor/connect.rs:197`). `connect_plan`, `join_endpoints`,
  `missing_allowed`, `start_missing` and `retry_missing_at` all go through it
  (`src/device/actor/connect.rs:205`-`:225`, `:753`, `:1018`).
- `missing_failed` (`src/device/actor/connect.rs:1132`) has 4 outcomes: another password since
  the try started, a password error, a network that is not ready, and a pairing error. Each
  other error keeps the tries with their waits (`:1158`-`:1164`). An access refusal is such an
  error today: the tries go on, the last wait is 30 s, and the line is at debug level.
- `connect_asked` (`src/device/actor/mod.rs:933`) starts the MRP tries again for a device
  without a stored password after a password error (`:940`-`:950`).
- The mark of a needed AirPlay password is the event `DeviceEvent::PasswordNeeded`
  (`src/device/mod.rs:112`), which the link stores in its `PasswordMark`
  (`src/driver/link.rs:308`). The set is `PasswordMarks` (`src/driver/lost_pairing.rs:83`), a
  wrapper of `LostPairings`. The device manager removes a mark at 2 places
  (`src/driver/manager.rs:709`-`:710`, `:781`-`:782`). The setup reads both sets in `attention`
  (`src/setup/mod.rs:1058`).
- `pages::configure` takes one mark as `marked` and shows one text for it
  (`src/setup/pages.rs:62`, `:80`).

ratv facts, as the ratv maintainers reported them on 2026-12-30 (task 1.1 checks them against
the source):

- `Device::pairing_disabled() -> Option<bool>`: `Some(true)` when the setting is on. ratv keeps
  no cache: each scan makes a new socket and asks again. The value is `None` when the scan has
  neither of the two TXT values.
- `Error::is_access_denied()`: true for `Error::Airplay(AccessDenied)` (an MRP connect with a
  pairing key from before, and the start of an AirPlay pairing) and for `Error::PairingStep`
  with the Companion device error 58760 (the start of a Companion pairing).
- For these errors `is_auth` and `is_transient` are false. `is_rejected` is true for the AirPlay
  form and false for the Companion form.
- With `AppleTv::connect` and both protocols, the handle is connected with Companion only, and
  `connect_error(Protocol::Mrp)` gives the error.

The maintainer chose on 2026-12-30:

1. A value `Some(true)` from the search stops the pairing before its start, unless the value is
   rarely fresh. ratv answered that each scan asks the Apple TV again, and measured on
   2026-12-30 that the getter of `43abb91` follows a change of the setting in about 1.5 s in
   both directions (one run, 4 changes). So the choice stands.
2. After an access refusal the driver stops the MRP tries and tries MRP again at the next
   connect and when a Remote asks.
3. The device is marked in the setup, and the log names the cause.

## Goals / Non-Goals

Goals:

- A user whose pairing fails because of the setting reads on the Remote what to change.
- A paired device whose Apple TV refuses MRP because of the setting keeps Companion, makes no
  connect every 30 s, and shows the cause in the setup and in the log.
- MRP comes back without a visit to the setup after the user changed the setting.

Non-Goals:

- No text in the list of found Apple TVs. The pairing ends with the text.
- No watch of the mDNS value while a device is connected.
- No text on `Configure <name>` from the value of its search. Only the mark shows the text.
- No change for a device that can be reached only over MRP beyond the mark: its connects fail
  and are tried again as today.
- No change of the error that a command gets.

## Decisions

### 1. The search value stops the pairing before its start

`Found` gets the field `home_only`, set in `Found::new` from
`device.pairing_disabled().unwrap_or(false)`. `from_parts` sets it to `false`, as it does for
`password_required`. `pair_with` checks it first: with `home_only`, it logs the warning `pairing not
started: <name> allows only people of its home` and returns `SetupError::authorization` with the new
text `error_texts::HOME_ONLY`. No page shows and `Network::pair` is not called. `pair_with` is the
one path of a new pairing and of `pair_again`, so both get the check.

`None` counts as `false`: the pairing starts and the error decides (decision 2).

Alternatives considered:

- **Start the pairing each time and use only the error.** Rejected by the maintainer on
  2026-12-30: users rarely change the setting, and the text shows sooner without the start.
- **Search again right before the start, as ratv advised.** Rejected: the search of the setup
  and the search of `pair_again` already ran in the same setup, and a setup that starts again
  searches again. A second search adds up to the scan time to each pairing.
- **A text in the list of found Apple TVs.** Rejected: more text on the page for a rare case.

### 2. An access error of a pairing start has the same text

`setup_error` gets a first arm: `e if e.is_access_denied()` gives
`SetupError::authorization(error_texts::HOME_ONLY)`. It comes before the `PairingStep` arm,
because ratv gives the Companion form as a `PairingStep` and `is_access_denied` reads the whole
error. `pairing_failed` logs the warning as for each failed pairing.

The retry after a wrong secret needs no change: `is_transient` is false for these errors.

The text: `The Apple TV allows only people of its home. Change "Allow Access" in its AirPlay
settings and try again.` It names no value to choose, to stay short. `README.md` names
the two values that work, `Everyone` and `Anyone on the Same Network`: the maintainer stated on
2026-12-30 that both work, and ratv tested `Everyone`.

The kind is `AUTHORIZATION_ERROR`: the Apple TV does not allow the driver.

### 3. The actor remembers an access refusal as a second reason to leave out MRP

The actor gets two fields, as the password rule has `refused` and `password_needed`:

- `access_denied: bool`, the rule: the Apple TV refused an MRP connect because of the setting,
  and no MRP connect is made.
- `access_marked: bool`, the last value that the mark event told (decision 4).

`mrp_allowed` is true only when the password rule allows MRP and
`access_denied` is false. So the plan of a connect, the join and the missing-protocol tries
leave out MRP through the code that the refused password uses.

A new function `access_refused(e, joined, ctx)`, next to `password_refused`, handles an error
with `is_access_denied`: it sets `access_denied`, clears `missing_network_end`, stops the timer
of the missing-protocol tries, sets the mark with `set_access_marked(true)` (decision 4) and
logs the line (decision 5). It does not read `want`: a refusal in the wait of a `Disconnect` is
handled as each refusal.

It is called from:

- `missing_failed`, after the password check and before the check for a network that is not
  ready. The branch for another password since the try started stays first: it starts the next
  try, and that try ends with the same refusal.
- `connect_done`, for the MRP error of a connect of the device that Companion won, and for the
  error of a connect that failed. An access refusal is kept as a password error is kept, at
  the 4 places that filter with `password_error` today: the 3 in `connect_device`
  (`src/device/actor/connect.rs:1335`, `:1363`, `:1425`) and the one in
  `ConnectEnd::password_error` (`:1302`), which this change names `mrp_refusal`. So the call
  after the search leaves out MRP when the first call was refused.

`access_denied` is cleared, so that MRP is tried again. The mark stays, except where named:

- In `connect_now`, before the plan is read: each new connect of the device tries MRP.
- In `connect_asked`: `retry_mrp` is also true with `access_denied`. A connected device without
  MRP then starts a missing-protocol try, as a device without a stored password does today.
- In `password_stored`, and in `update_config` for another AirPlay password: the try of the
  stored password that follows must not be left out (requirement
  `A stored AirPlay password tries MRP at once`).
- In `update_config` for a new target (pairing, address or identifiers). The mark ends too.
- In `mrp_opened`. The mark ends too.

Alternatives considered:

- **Keep the tries every 30 s.** Rejected by the maintainer: a failed AirPlay connect every 30 s
  without end.
- **Try MRP only when a Remote asks, as for a device without a stored password.** Rejected: the
  maintainer chose the next connect too. No lock after refused connects is known for this
  setting, so a try at each connect costs one failed connect.
- **Wait until the mDNS value changes.** Rejected: it needs a search while connected, and the
  result of a connect decides, not the value.
- **One enum for both reasons in place of `Self::refused`.** Rejected: the password reason has a
  value (the refused password) and its own rules for a retry; a second field changes less code.

### 4. The mark is its own event and its own set

`DeviceEvent::AccessDenied(bool)`, sent by `set_access_marked` only when `access_marked` changes, as
`set_password_needed` does with `password_needed`. The link stores it in an `AccessMark`.
`AccessMarks` is a second wrapper of `LostPairings` in `src/driver/lost_pairing.rs`, so that code
that mixes the sets up does not compile. `main.rs` makes the set, the device manager removes a mark
at the 2 places where it removes the others, and the setup reads it.

The mark stays while MRP is tried again (a Remote that asks, a new connect): it ends only when
MRP opens, when an MRP connect ends with a password error (`password_refused` clears it right
after its check for a password error, so for `Refusal::Marked` and for `Refusal::Retry`), with
a new target, with the removal of the device, and with a panic. So the mark does not go off and
on each time a Remote wakes.

An access refusal does not end the mark `AirPlay password needed`: the rules of that mark do
not change. A device can so have both marks: a device without a stored password is marked for
the password, a Remote asks, and the MRP try ends with an access refusal. The setup then shows
the password mark, in the list and on the page. When the user stores a password, that mark
ends, the try is refused again, and the access mark shows.

`attention` shows `Pair again` first, then `AirPlay password needed`, then
`Change Allow Access on the Apple TV`. `configure_device` gives the mark to `pages::configure`,
which shows the text of the spec as the first field of the page, and only for a device without
the mark `AirPlay password needed`: the page has one text field for a mark.

### 5. The log line

`access_line(name, e, joined)` builds it, as `password_line` does:

- Not joined: `[<name>] MRP not connected, the Apple TV allows only people of its home: <e>.
  <lost features>. Change "Allow Access" in its AirPlay settings. No more tries until the next
  connect or until a Remote asks for the device`, at warn.
- Joined: `mrp_join_failed` has logged the warning with the error. The line is `[<name>] the
  Apple TV allows only people of its home. Change "Allow Access" in its AirPlay settings. No
  more tries until the next connect or until a Remote asks for the device`, at info.

For the MRP error of a connect that Companion won, `Link::New { refused: true }` keeps
`log_missing` from a second warning about the missing MRP, as for a password error.

## Bounds

- MRP connects after an access refusal: none until the next connect of the device or until a
  Remote asks. Each of these gives one MRP connect, and the next refusal stops the tries again.
- A device that loses its connection often makes one refused MRP connect for each connect. The
  wait between failed connects is the one of a failed connect (5 s at most, ADR 0018).
- The third mark set holds at most one key per configured device.
- No new timer, queue or cache.

## Risks / Trade-offs

Failure Mode Analysis (connection and reconnect, pairing):

- [The search value is `Some(true)` and the Apple TV would accept the pairing: the setup
  searched less than about 1.5 s after the setting was turned off, an mDNS reflector answered
  with an old record, or the case of the one ratv run where both pairing starts worked with the
  setting on] → The setup ends with the text. A setup that starts again searches again. The
  user cannot pair while the value stays wrong; accepted, because the maintainer chose the
  faster text, and no such report exists.
- [The search value is `None` or `Some(false)` and the setting is on] → The start of the
  pairing fails, and the error gives the same text.
- [Another tvOS version gives another error for the setting, so `is_access_denied` is false] →
  The setup shows the text of the error as today, and the MRP tries go on every 30 s as today.
  Not worse than today (ADR 0019).
- [Each time a Remote asks for a marked device, one MRP connect fails and one log line is
  written] → Accepted: a Remote asks when it wakes, and the line names the cause. No lock after
  refused connects was seen.
- [The user changes the setting while the device is connected with Companion only] → MRP comes
  back when a Remote asks next or at the next connect, not at once.
- [A try ends with a refusal in the wait of a `Disconnect`] → It is handled as each refusal. A
  connect that is asked for in the wait clears `access_denied` and tries MRP again. Else the
  close drops the connection, and the next connect clears the field.
- [An AirPlay password is stored while a connect of the device runs, and that connect ends
  with an access refusal] → The new password is not tried at once: MRP is tried at the next
  connect or when a Remote asks. Accepted: the try would get the same refusal.
- [A device that can be reached only over MRP] → Each connect fails and is tried again after
  its wait (5 s at most), without end while the device is wanted. Each one logs the warning of
  the refusal and the line of the failed connect. The device is marked. Accepted: no supported
  Apple TV without a Companion service is known.
- [The access refusal hides a needed AirPlay password, or the reverse] → Each MRP connect ends
  with one error. A password error clears the access mark. While a stored password is refused,
  no MRP connect is made, so the access mark cannot be set. A device without a stored password
  can have both marks (decision 4); the setup shows the password mark until the user stores a
  password.

## Migration Plan

- No migration: nothing is stored.
- Rollback: the earlier version shows the text for an unexpected error and tries MRP every 30 s.
- Verification target: unit tests for the setup (the search value, the error, the mark, the
  page) and for the actor arms and the mark; `tools/remote-sim` against a real Apple TV with
  the setting on and off for the log lines, the connect and the mark; the setup text on the
  Remote. Built with the default features.
- The person changes the setting on the Apple TV, because no command can do it. The test script
  gives the cue for each change and logs its time.
- A pairing start with the setting on adds no paired device to the Apple TV. The device checks
  with the setting off use `Pair a device again` at most once.

## Open Questions

- Does the Apple TV close an open MRP connection when the setting is turned on? It changes no
  rule: task 6.1 records it.
