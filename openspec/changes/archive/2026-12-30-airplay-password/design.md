# Design

## Context

See proposal.md, Why. Current State Analysis against commit `0077d66`:

- **No password is sent.** `client_options` (`src/device/actor/connect.rs:93`) builds the
  `ClientOptions` of every connect: the device connect (`:1023`, `:1061`) and both
  `connect_missing` calls of a missing-protocol try (`:824`, `:847`). It sets three options and no
  password. The pinned ratv revision `055ef42` has no password option.
- **A password error is retried without end.** A missing-protocol try stops only on
  `pairing_not_valid` (`src/device/actor/connect.rs:873`), which is `is_auth() ||
  is_other_device()` (`src/device/mod.rs:56`). For the password errors of ratv, `is_auth` is
  false. They reach the general arm (`:874`), and the timer runs on. Outside the MRP join that arm
  logs at debug; in the join it logs nothing, and `mrp_join_failed` (`:893`) has logged the
  warning `MRP did not connect` with the lost features. The waits are 1, 2, 5, 10, 30 s and then
  every 30 s.
- **The device connect drops an MRP error.** With both endpoints, `connect_endpoints`
  (`src/device/actor/connect.rs:1083`) runs a Companion-only connect and, when Companion is slow
  or fails, an MRP-only connect (`:1093`-`:1098`). `companion_first` returns a handle and no MRP
  error when Companion connects (`:1152`), and the Companion error when both fail (`:1154`). The
  handle of a Companion-only connect has no MRP connect error. So three cases lose the password
  error:
  1. Companion connects after more than 0.5 s: the MRP error is dropped, and the join asks again.
  2. Companion fails and MRP fails: the call returns the Companion error.
  3. Only the AirPlay endpoint is known: `AppleTv::connect` (`:1089`) returns the password error.

  `connect_device` (`:1014`) calls `connect_endpoints` two times: with the last endpoints
  (`:1023`), and after a search of the network (`:1061`) when the first call fails, unless the
  network is not ready (`:1035`); a pairing error connects again only at another address. So in
  cases 2 and 3 one connect of the device can send the password two times. When the second call
  fails too, the connect fails (`:178`), and the connects after a failed connect go on, with a
  wait of at most 5 s.
- **A Remote that wants the device sends `Connect`.** `connect_asked`
  (`src/device/actor/mod.rs:905`) runs for it and for the end of a standby (`:921`), also while
  the device is connected.
- **A status event goes out only on a status change.** `set_status`
  (`src/device/actor/mod.rs:569`) sends `DeviceEvent::Status` when the shown status differs. The
  link takes each `Connected` status as a new connection: it forgets the position pair and starts
  the connected hold (`src/driver/link.rs:287`-`:292`).
- **One mark exists.** `LostPairings` (`src/driver/lost_pairing.rs`) holds the keys of the devices
  that rejected the pairing key. `main` makes the set (`src/main.rs:96`), the manager makes the
  mark of each link (`src/driver/manager.rs:719`) and removes it when the device is removed
  (`:683`) and after a panic (`:753`). The link sets it from `DeviceEvent::Status { rejected, .. }`
  (`src/driver/link.rs:287`), and `attention` shows `Pair again` for it (`src/setup/mod.rs:877`).
  With one configured device, the library shows no device list for an own action, so the mark
  shows only on the remove page.
- **The setup pairs with a PIN and never connects.** The `Network` trait
  (`src/setup/mod.rs:73`-`:118`) has `scan`, `find`, `pair`, `finish` and three time limits.
  `pair_with` (`src/setup/mod.rs:656`) starts a pairing (`start_pairing`, `:702`, with the page
  `Connecting to <name>`), asks for the PIN, checks it without a send (`pin_error`, `:539`) and
  ends the pairing (`:680`). A new device is stored after the device page, and the actor makes
  the first connect.
- **A wrong PIN starts a new pairing.** For an `is_auth` error, `pair_with` starts a new pairing
  and shows the PIN page again (`src/setup/mod.rs:688`), until the third wrong PIN
  (`MAX_WRONG_PINS`, `:61`) ends the setup. A start after a wrong PIN that fails for a short
  time (`is_transient`) is tried again every 1 s (`PAIR_RETRY_STEP`, `:69`), and no start begins
  later than 10 s after the first (`PAIR_RETRY_LIMIT`, `:66`). All starts of one new pairing
  have 30 s (`PAIR_TIME_LIMIT`, `:58`). `setup_error` gives the text of a wrong PIN for each
  `is_auth` error (`:597`).
- **`Found` has no password flag.** `Found::new` (`src/setup/mod.rs:171`) reads the identifier,
  name, model, addresses and endpoints of a `ratv` `Device`.
- **A config change connects again for five values.** `update_config`
  (`src/device/actor/mod.rs:1001`) compares the credentials, the pairing id, the address, the
  identifiers and the play/pause option.
- **An equal config is not sent to the actor.** `Manager::updated` returns when the stored device
  equals the one of the manager (`src/driver/manager.rs:584`).
- **The setup has one way to the manager.** `ManagerHost::start_again`
  (`src/driver/host.rs:49`) sends `HostRequest::StartAgain` (`:13`), which the manager reads in
  its loop (`src/driver/manager.rs:529`). The setup sends it before the library stores the
  device (`to_store`, `src/setup/mod.rs:745`).
- **A try that runs blocks the next one.** `retry_missing_at` returns while `missing_running` is
  set (`src/device/actor/connect.rs:802`). The end of a try compares `cfg_version` (`:862`).
- **The device config has 10 fields and keeps unknown ones** (`src/config_store.rs:40`-`:67`).
  The pairing key is written with `expose_secret` (`:280`). `DeviceConfig` derives `Debug`,
  `PartialEq` and `Eq`. `DeviceConfig::check` (`:78`) checks the key, the name and the
  identifiers.
- **A paired Apple TV of a configured device keeps the device.** `paired_config`
  (`src/setup/mod.rs:438`) keeps the existing config for `pair` and `pair_again`.
- **The library has the fields.** `Field::password` and `Field::label` exist in ucr-integration at
  `2bc9404` (`crates/ucr-integration/src/setup/form.rs:135`, `:192`), and the message tracing
  replaces the values of password fields with `***`
  (`crates/ucr-integration/src/integration.rs:407`).

Facts about ratv at `0825af3` (on `main`), as the ratv maintainers reported them. Task 1.3
checked each one against the source of the pinned revision `9f9202e`, and each holds; tasks.md
has the places in the source:

- `ClientOptions::airplay_password: Option<SecretString>`, default `None`
  (`crates/ratv/src/options.rs`). `ratv` gives `SecretString` and `ExposeSecret`
  (`crates/ratv/src/lib.rs`; checked at `055ef42`, line 162). The text is used as it is, with no
  trim and no change of its Unicode form (`crates/ratv/src/airplay.rs`).
- `ratv_discovery::Device::airplay_password_required() -> Option<bool>`: `Some(true)` when bit
  `0x80` of the AirPlay `flags` TXT value is set; `None` without an AirPlay service, without the
  value, or with a value that is not hex. The value is from the search and can be old.
- `finish_with_password(self, password: &SecretString) -> Result<Credentials, Error>` on
  `ratv::PinPrompt`, `ratv::companion::PinPrompt` and `ratv::mrp::PinPrompt`. Any text that is not
  empty is used as it is. An empty password fails with `Error::InvalidArgument(Argument::Password)`,
  sends nothing and uses up the prompt. `finish(pin)` and `ratv::is_valid_pin` are as before
  (digits only).
- A wrong text: `finish_with_password` fails with the device error, like a wrong PIN. In the fake
  device tests of ratv it is `Error::Hap(Device(Authentication))`, and `is_auth` is true. Not
  checked on a real device. The prompt is used up after every failed finish, so a new try needs a
  new `pair` call.
- `pair` returns the same prompt for an Apple TV with and without the setting. So the prompt does
  not tell which secret the Apple TV expects; the host reads
  `Device::airplay_password_required()` before the pairing.
- The password errors of an MRP connect are `Error::Airplay(PasswordRequired)`,
  `Error::Airplay(PasswordRejected)` and `Error::Airplay(PasswordLocked)`.
  `Error::is_password_required()`, `Error::is_password_rejected()` and
  `Error::is_password_locked()` (feature `mrp`, a default feature) are true for their own error
  only. For the three errors, `is_rejected` is true, and `is_auth`, `is_transient`,
  `is_network_down`, `is_refused` and `is_other_device` are false (`crates/ratv/src/error.rs`;
  for `PasswordLocked` the report names `is_rejected`, `is_auth` and `is_transient` only). The
  driver needs the last three: a true value would send the password again in a fast retry
  (`src/device/actor/connect.rs:871`), in a second connect after a search (`:826`), or treat the
  error as a pairing error (`src/device/mod.rs:56`).
- An MRP connect gives `PasswordLocked` when a request that carried the answer to the password
  challenge gets status 453. Status 453 for a request without that answer stays `Status(453)`,
  and no helper is true for it.
- The `Display` texts of the password errors are fixed texts without data. ratv logs no password
  and no answer to the challenge, also with the feature `sensitive-logs`; a ratv test checks it
  (`crates/ratv/tests/logs.rs`).
- `AppleTv::connect` with both endpoints, where Companion connects and MRP fails with a password
  error, returns a handle, and `connect_error(Protocol::Mrp)` of the handle gives the error.
  With only the AirPlay endpoint it returns the password error itself. `connect_missing`, when
  only MRP is missing and fails, returns the MRP error.
- A test in another crate makes the errors as `ratv::Error::from(ratv_airplay::Error::…)`, also
  `PasswordLocked`. ratv does not give `ratv_airplay` to its users, so the driver needs
  `ratv-airplay` as a dev-dependency, as it has `ratv-hap` for the pairing errors.
- ratv keeps nothing between connects.
- From `055ef42` to `285dcc4`, no change is marked as breaking; the report says nothing about
  `285dcc4` to `0825af3`. A connect without a password to an Apple TV that requires one gives
  `PasswordRequired` where it gave `Status(401)`; `is_rejected` is true for both. ratv has the
  new dependency `md-5` (MIT OR Apache-2.0).

Device evidence of 2026-12-30 (runs of the maintainer with the ratv example
`airplay_password_probe`, one Apple TV 4K, tvOS 27.3.1, reported by the ratv maintainers; tasks
1.1 and 1.2 have the details):

- With `Require Password` on, the Apple TV shows no PIN for a Companion pairing or an AirPlay
  pairing. With it off, the PIN shows.
- A pairing that ends with the AirPlay password in place of the PIN works over Companion and over
  AirPlay, and an MRP connect with the new pairing key and the same password then worked.
- Wrong passwords 1 to 7 at MRP connects are each refused. Number 8 gets status 453: the Apple TV
  has locked its password check. It shows nothing on its screen. About 12 minutes later, after
  the setting was turned off and on, a connect worked.
- With the setting off, a connect with a password set connects.
- The maintainer states: the Apple TV refuses a password of digits only, and the password is set
  anew each time the setting is turned on. So a stored password can be an old one.
- Not known: how long the lock lasts, what ends it, whether connects with no password count
  toward it, whether a wrong password in a pairing counts toward it, whether the right password
  also gets status 453 during the lock, other models and tvOS versions.

## Goals / Non-Goals

Goals:

- A user with `Require Password` on can pair the Apple TV and gets the media info, with the
  password page in place of the PIN page.
- A user who turns the setting on later, or changes the password, finds out in the setup what to
  do, also with one configured device.
- While the driver and the device run without a restart, the driver sends a stored password that
  the Apple TV did not accept at most two times on its own. The risks name the cases that send
  more: restarts, and a connect that is stopped after it sent the password.

Non-Goals:

- No password page for an Apple TV that does not announce the setting. The PIN page has a hint
  for a pairing where no PIN shows. If such an Apple TV asks for a password at a connect, the
  mark and the configure page cover it.
- No setup page that deletes a stored password; a restore of a backup without the field does. A
  stored password that the Apple TV does not ask for does no harm: a connect with a password set
  and the setting off connected (task 1.2).
- No error state of the entities because of a missing password (ADR 0036).
- No connect of the setup to check a password. A pairing that ends shows that the Apple TV
  accepted the password of the password page. `Configure a device` stores a password without a
  check.
- No try of a stored password when a Remote asks for the device, and no timer that tries it
  again. The driver does not know when a lock ends.
- No own parsing of the mDNS TXT record in the driver (ADR 0004).
- No special rule for `Configure a device` that links the device to another Apple TV: the field
  follows the Apple TV of the device before the link. A password of the earlier Apple TV is then
  sent to the new one; when it is not accepted, the mark shows it.

## Decisions

### 1. The password is a field of the device config

`DeviceConfig` gets `airplay_password: Option<AirplayPassword>`. `AirplayPassword` is a small
driver type around the secret text type of ratv. Its `Debug` prints `***`, it compares by value,
and it serializes as the text. `None` is not written. The only rule for the text is its length,
1 to 255 characters (see Bounds). The same rule is used at a read of `config.json`, in
`DeviceConfig::check` and in the setup, so that a password that the setup stores is never dropped
at the next start. A value that breaks the rule is dropped at a read and named in the line of
replaced values; `null` gives no password without a warning, as for the other optional values.

Why: `DeviceConfig` derives `Debug`, `PartialEq` and `Eq`, and the secret type of ratv has no
`PartialEq`, `Eq` and `Serialize`. A wrapper keeps the derives and makes a log of the config safe.

Alternatives:

- **A plain `String`.** Rejected: `Debug` of the config would print it.
- **The one-line rule of the name.** Rejected: the maintainer chose on 2026-12-30 that no
  character is refused. JSON keeps each character.
- **A file of its own for passwords.** Rejected: the backup and the restore read one list; a
  second file needs its own backup path for no gain, because the pairing key in the same file is
  as secret.
- **Not in the backup.** Rejected by the maintainer on 2026-12-30: the password is stored like the
  pairing key.

### 2. The setup reads the flag from ratv and asks for the password in place of the PIN

`Found` gets `password_required: bool` from the ratv getter of `Device`; `None` of the getter
counts as `false`. `pair_with` reads the flag of the found Apple TV, in `pair` and in
`pair_again`:

- **The flag is set:** after the page `Connecting to <name>`, the page `AirPlay password` shows in
  place of the PIN page. The Apple TV shows no PIN in this case (task 1.1).
- **The flag is not set:** the PIN page shows, as today.

The pairing start is the same in both cases (`start_pairing`); ratv returns the same prompt.

A pairing never uses a stored password: the password page always shows when the flag is set,
also for `Pair a device again` and for a new pairing of a configured Apple TV. The maintainer
decided this on 2026-12-30. The stored password can be an old one, and each wrong password may
count toward the lock of the Apple TV.

`pair_with` returns the pairing key and, when the password page showed, the password.
`paired_config` stores that password; without one (the flag was not set) a configured device
keeps its stored password, and a new device has none.

The password field has no pattern: the Remote would count a length pattern in its own way, and
the driver checks the length in characters itself. A value that is missing in the answer counts
as empty. The driver sends no value for the field, also when the page shows again.

The PIN page gets one text line, a label field of the library: `If the Apple TV shows no PIN,
"Require Password" is on in its AirPlay settings. Start the setup again, or turn the setting off
for the pairing.` It is for an Apple TV whose mDNS record does not have the flag yet. It needs
no logic. A label field of the library needs an id and a label, which the spec does not name:
the field has the id `info` and the label `Note`, below the PIN field.

Alternatives:

- **A stored password is tried first.** Rejected by the maintainer on 2026-12-30: an old password
  costs a wrong password and a new pairing start.
- **A choice on the PIN page to enter a password.** Rejected: more logic for a rare case; a new
  setup reads the flag again.

### 3. The pairing ends with the password, and a wrong password is handled as a wrong PIN

The `Network` trait gets `finish_with_password(prompt, password)`; the password has the type
`AirplayPassword`, never a plain text. The `Ratv` type calls `finish_with_password` of the ratv
prompt. `Network` gets no connect: a pairing that ends shows that the Apple TV accepted the
password (task 1.1), so the setup stores the password without a check connect.

`pair_with` keeps one loop for both secrets. The password page differs from the PIN page in
four points:

| Point                           | PIN page                              | Password page                      |
| ------------------------------- | ------------------------------------- | ---------------------------------- |
| Read of the field               | trimmed                               | as entered                         |
| Asked again without a send      | empty, or not only digits             | empty, or more than 255 characters |
| Text after a wrong secret       | `... Enter the new PIN that it shows now.` | `The Apple TV did not accept the AirPlay password.` |
| Text of the last wrong secret   | `The Apple TV did not accept the PIN.` | `The Apple TV did not accept the AirPlay password.` |

All other rules are those of a wrong PIN (Context): an `is_auth` error of the finish starts a
new pairing, because ratv uses up the prompt; the start is tried again for a short time; the
third wrong password of a setup ends it with `AUTHORIZATION_ERROR`; any other error ends the
setup as today. The log line is `wrong AirPlay password <n> of 3, pairing again: <error>`.
`setup_error` gets the kind of the secret, so that an `is_auth` error of a password gives the
password text.

An empty password is never given to ratv: ratv would use up the prompt for it.

Why three tries: it is the limit of the PIN, and a wrong password in a pairing may count toward
the lock of the Apple TV (not known). Three is below seven.

Alternatives:

- **A check connect after the pairing.** Rejected by the maintainer on 2026-12-30: the pairing
  is the check, and a connect more is one more place that can send a wrong password.
- **No limit of the wrong passwords.** Rejected: seven wrong passwords lock the password check.

### 4. The actor remembers the password that the Apple TV refused

A new function next to `pairing_not_valid` (`src/device/mod.rs`) is true for
`is_password_required()`, `is_password_rejected()` and `is_password_locked()`: a password error.
A locked check is handled as a rejected password (the maintainer decided this on 2026-12-30); it
differs only in its log text.

The actor gets one value, `refused`: nothing, or the password (or no password) of an MRP connect
that ended with a password error. A password in it has the type `AirplayPassword`, whose `Debug`
prints `***`; it is never a plain text. One function, `mrp_allowed`, is true unless `refused`
holds a value that equals the password of the config. Every place that can connect MRP asks it:

- `connect_device` gives `connect_endpoints` the endpoints without the AirPlay endpoint when
  MRP is not allowed. A connect with no endpoint left searches the network, as a connect without
  endpoints does today, and fails as `not found` when no Companion service is there. The
  endpoints that the actor keeps (`endpoints`) stay complete.
- The MRP join is not started.
- No missing-protocol try runs for MRP. When a connect ends with a handle without MRP, the
  missing-protocol tries start only if `mrp_allowed` is true at that time. So a connect that left
  out MRP gets a join or a try at its end when the setup stored a password while it ran.
- A device connect that returns a handle with a password error of MRP logs the warning of the
  password error and not the line of a connection without MRP for it.

Each MRP connect knows the password that it used, because it has its options. Where it ends with
a password error, that password goes into `refused`:

- The missing-protocol try and the MRP join (`src/device/actor/connect.rs:869`): a new arm,
  before the arm for a network that is not ready (`:871`). A try makes no second call after a
  password error: the search after its first `connect_missing` call runs only for `is_refused()`
  (`:826`), which is false for a password error.
- The device connect: `companion_first` also returns the MRP error when MRP was tried and failed,
  in each of its results, and `connect_endpoints` passes it on. `connect_device` keeps a password
  error of its first call and makes its second call, after the search, without the AirPlay
  endpoint. The connect result carries the error next to the handle, the Companion error or the
  `not found` result.
- The connect with one known endpoint (`:1089`): the error of `AppleTv::connect` is kept the same
  way.

After `refused` is set, `mrp_allowed` decides what follows:

- It is false (the password of the config is the refused one): the missing-protocol timer stops
  as in `stop_missing`, no join starts, the mark is set (Decision 5), and the lines of the spec
  are logged. This is the same in each path, also when the connect failed and the connects after
  a failed connect go on for Companion.
- It is true (the config has another password since the connect started): no mark and no log
  line about the password. The warning of a failed MRP join is still logged. With a connection
  without MRP, a missing-protocol try starts at once.

So the comparison is by the password, not by `cfg_version`: a change of another option during a
try does not send the refused password again.

The log text has three cases, chosen in this order: the error is `is_password_locked()`; else the
connect had no password; else the connect had a password. The texts come from a function without
IO.

`refused` is cleared in five places, and nowhere else:

1. `connect_asked` (`src/device/actor/mod.rs:905`), only when `refused` holds "no password": a
   Remote asks for a device without a stored password, or a command found the end of a standby
   (ADR 0034). While the device is connected without MRP, the missing-protocol tries start again
   then (`start_missing`), with their normal waits; a password error stops them again. This also
   holds when the ask comes in the wait of a disconnect (`want_again`,
   `src/device/actor/connect.rs:763`). A connect that runs at that time without MRP gets a join
   or a try at its end. An ask while `refused` is empty, or holds a password, clears nothing and
   starts no try of its own, so a stored password that was not accepted is not sent, and tries
   that a pairing error stopped stay stopped. In the wait of a disconnect, `want_again` still
   tries at once when the missing-protocol timer is set (`:769`), as today; that try leaves out
   MRP while MRP is not allowed.
2. `update_config` with another pairing, address or identifiers (`target`): the Apple TV may be
   another one, or the setup has just paired with the password. An address or identifiers that a
   connect finds on the network do not go through `update_config` and do not clear it.
3. When MRP opens.
4. `update_config` with another password (Decision 6).
5. The message that the setup stored the same password again (Decision 6).

A lost connection, a failed connect, a disconnect, a search and a command that starts a connect
do not clear it. So an actor does not send a password again on its own while `refused` holds it,
and a Remote that asks sends only "no password" again. A connect or a try that is stopped after
it sent the password leaves no `refused` value (see the risks).

The rule is by the value of `refused`, not by the kind of the error. So a device with a stored
password whose connect ends with `is_password_required()` is also not tried again when a Remote
asks. ratv answers the challenge when a password is set, so this case is not expected (not
checked).

`refused` lives in the actor, so it is remembered only while the device runs. A new actor has no
`refused` value and tries MRP again at its first connect, also when a command starts that
connect. A new actor starts with the driver, when a device is added (by a setup or a restore),
when a setup or a restore starts a device that had no actor (`src/driver/manager.rs:624`), and
after a panic; ADR 0008 limits the restarts after a panic. A setup or a restore of a device that
runs changes its config (`update_config`) and starts no new actor.

Actor tests have no Apple TV and cannot make a handle. So the rules are in functions that need
none, and the tests call them through the `Step` and `Run` helpers of the actor tests, as the
tests of `stop_missing` do:

- One function takes the MRP error of a connect or try and the password that it used, sets
  `refused`, and returns what follows: mark and stop, a new try, or nothing.
- The end of a device connect and the end of a missing-protocol try are functions of the actor
  that take the result and the password that the connect or try started with. One function
  gives the options of a connect together with the password in them. So a test reaches each
  end that has no handle (a failed connect or try) and sees which password it stores.
- One function runs when MRP opens: it clears `refused` and the mark.
- The choice of the endpoints of a connect, with and without the AirPlay endpoint, is a function
  without IO.
- `companion_first` is generic and is tested with plain futures, as today.

A test asserts the value of `refused`, the mark event, and whether the missing-protocol timer is
set. It does not assert that a connection opens. The tests of the driver cannot read the log: the
texts of the new log lines come from functions without IO, which tests call, and remote-sim
checks the lines in the driver log (task 6.1).

Alternatives:

- **A flag that is cleared when a connection ends.** Rejected: each lost connection would send
  the refused password again, and each place that ends a connection would have to know the rule.
- **Stop all connects, as for a pairing error.** Rejected by the maintainer on 2026-12-30:
  Companion would not come back while a Remote stays on the device.
- **Leave the connects after a failed connect as they are.** Rejected by the maintainer on
  2026-12-30: one wrong password every 5 s at most, without end.
- **Try a stored password again when a Remote asks.** Rejected by the maintainer on 2026-12-30,
  after task 1.2: a Remote asks many times a day, and seven wrong passwords lock the password
  check.
- **Try again some time after a lock.** Rejected by the maintainer on 2026-12-30: how long the
  lock lasts and what ends it are not known.

This differs from ADR 0006: while a password is refused, the MRP connect alone and the MRP join
are left out. The reason of that rule, a device with only MRP, cannot be met without the
password. ADR 0036 supersedes that part of ADR 0006.

### 5. The mark is its own event and its own set

The actor sends a new event, `DeviceEvent::PasswordNeeded(bool)`, when the mark changes. It is
not part of `DeviceEvent::Status`: a password error keeps the status `Connected`, so no status
event goes out, and a second `Connected` event would start the connected hold of the link again.

The mark and `refused` are two values. The mark follows the spec: set when a password error
leaves MRP not allowed, for each of the three errors; cleared when MRP opens, when
`update_config` gets another password or a `target` (another pairing, address or identifiers),
and when the setup stored the same password again (Decision 6), also for a device that is not
wanted. `connect_asked` clears `refused` of a device without a stored password and keeps the
mark, so the mark stays while the try runs.

The link keeps the mark in a second set, `PasswordMarks`, a type of its own around the set logic
of `LostPairings`, with its own mark type `PasswordMark`: a swap of the two sets, or of the two
marks, must not compile. `main` makes it, and the
manager makes the mark of each link and removes it when the device is removed and after a panic,
as for the pairing mark. `apple_tv_flow` gets the set. `attention` returns `Pair again` first,
then `AirPlay password needed`.

`Configure <name>` shows the text of the spec above the password field while the device is in
the set, because a setup with one configured device shows no device list. The text is a label
field with the id `info` and the label `Note`, as on the PIN page (Decision 2). The text and the
password field follow the list of the Apple TVs and come before the other options.

Alternatives:

- **The pairing error status (`AuthError`).** Rejected: it stops all connects and makes commands
  fail, while Companion works (ADR 0036).
- **A second mark text for a locked check.** Rejected by the maintainer on 2026-12-30: the user
  does the same in both cases, and the log line names the lock.

### 6. A stored password needs no reconnect, and the same password is told to the actor

`update_config` (`src/device/actor/mod.rs:1001`) gets a third case next to `target` and `option`:
another password. It clears the mark, and does not clear the endpoints or close the connection.
It also clears `refused`, so MRP is allowed, also when the new password is one that the Apple TV
refused before (the user stored another one between). A try that still runs with the earlier
password sets `refused` to that earlier password at its end, which differs from the config.

Another password that comes together with another pairing, address, identifiers or play/pause
option connects again as today (`reconnect_for_config`), with the new password, and the mark is
cleared. The table is for a stored password alone:

| State of the device                         | What happens                                         |
| ------------------------------------------- | ---------------------------------------------------- |
| Connected without MRP, wanted, no try runs  | a missing-protocol try now, the waits from the start |
| Connected without MRP, wanted, a try runs   | the try ends; a password error of it sets no mark when it used another password than the config has; when it ends without MRP open, with any error, and it used another password than the config has, a new try starts at once and the waits start again (`start_missing`) (Decision 4) |
| Connected without MRP, not wanted           | no try; the missing-protocol timer starts (`schedule_missing`), so that an ask or a command in the wait of a disconnect tries MRP (`want_again`); a disconnect stops the timer |
| MRP open                                    | nothing; `client_options` reads the config at the next connect |
| Connecting                                  | the connect ends; a password error of it sets no mark when it used another password; with a handle without MRP, the join or a try starts with the password of the config (Decision 4) |
| Not connected                               | nothing; the next connect uses the password          |

A try waits while Siri runs or a fast forward or rewind is active, as each missing-protocol try
does.

**The same password, entered again.** The maintainer decided on 2026-12-30 that the stored
password entered again on `Configure <name>` ends the mark and starts one try. An equal config
does not reach the actor (`src/driver/manager.rs:584`), so the setup tells the manager, on the
way that it has (`src/driver/host.rs`):

- `HostRequest` (`src/driver/host.rs:11`) gets a second kind, `PasswordStored(key)`, and
  `ManagerHost` gets `password_stored(key)` next to `start_again` (`:49`).
- `configure_device` (`src/setup/mod.rs:777`) sends it when the password field is not empty and
  the entered password equals the stored one of the device, before the `StartAgain` request
  of `to_store`, so that a device without an actor gets no message. In every other case it sends
  no `password_stored` request (`to_store` still sends `StartAgain`, `:747`): an empty field stores no password and starts nothing, and another password reaches
  the actor as a config change.
- The manager reads the request next to `StartAgain` (`src/driver/manager.rs:529`) and sends a
  new message, `DeviceMsg::PasswordStored` (`src/device/mod.rs:274`), to the actor of the
  device. A device without an actor gets none: `to_store` has asked for its start
  (`src/setup/mod.rs:747`), and a new actor has no `refused` value.
- The actor handles the message as another password in `update_config`: it clears `refused` and
  the mark and follows the table. The config does not change, and `cfg_version` stays.

Why only for an equal password: the request and the config change can reach the actor in either
order. The setup sends its requests before the library stores the device, and the loop of the
manager takes a store change before a request when both wait (`src/driver/manager.rs:527`). For
another password, the config change alone starts the try. A request for it would send one
password more: the earlier one when the request comes first, or the new one a second time when
the request comes after a try that ended with a password error. For an equal password both
orders give one try. This also holds when another option of the same page changes the config.
With the play/pause option the device connects again, and that connect, or the join or try at
its end, is the try; a try that this reconnect stops can have sent the password before (see the
risks).

Why only `Configure <name>`: a pairing always gives a new pairing key, so its config differs
and `update_config` clears `refused` as a `target`. A restore that stores the same values
stores no password that a user entered; it starts nothing.

Alternatives:

- **Send each stored device to the actor, also an equal one.** Rejected: each setup page and
  each restore that changes nothing would send a config, and an equal config would have to mean
  "try the password".
- **A request for each password of the configure page.** Rejected: see the order above.
- **A count in the device config that each stored password changes.** Rejected: a field in
  `config.json` and in the backup that has no meaning for the user.

Why not `reconnect_for_config`: it closes Companion, and the user loses the keys for the time of a
connect for no reason.

### 7. `merged` keeps the password of the editor

`merged` (`src/setup/mod.rs:392`) returns the edited config with some values of the stored one.
The password is always the one of the edited config: only the setup changes it, never the actor.
No code change is expected there; a test proves it.

## Bounds

- Password: 1 to 255 characters, counted as characters and not as bytes. Every character is
  allowed and nothing is trimmed, because the Apple TV lets the user choose the password freely
  (its keyboard has letters outside ASCII, digits and special characters). The length limit of the
  Apple TV is not known; 255 is the driver's own bound, the same as for the other stored texts. A
  longer text is asked again in the setup and dropped at a read of `config.json`.
- Wrong passwords in one setup: at most 3, as wrong PINs. The third ends the setup. A password
  that is empty or too long is not sent and does not count.
- Starts of a new pairing after a wrong password: tried again every 1 s, none later than 10 s
  after the first, 30 s in all, as after a wrong PIN.
- A password stored with `Configure a device`: one MRP try for each stored password that is not
  empty. A missing-protocol try sends the password one time. For a device that is not connected,
  the next connect is the try, and a device connect can send the password two times (see the
  risks).
- MRP connects with a stored password that the Apple TV did not accept: none, until the setup
  stores a password, the device gets another pairing, address or identifiers, or the driver or
  the device starts again. Each of these gives one try.
- MRP connects of a device without a stored password after a password error: the tries start
  again each time a Remote asks for the device, and the next password error stops them. A Remote
  asks when it wakes and when it connects to the driver. These connects send no password.
- The second mark set holds at most one key per configured device.

## Risks / Trade-offs

Failure Mode Analysis (connection and reconnect, pairing and stored keys, files in the config
folder):

- [Seven wrong passwords lock the password check of the Apple TV; the eighth connect gets status
  453. How long the lock lasts and what ends it are not known] → The driver sends a stored
  password that was not accepted again only after an action of the user in the setup, or after a
  start of the driver or of the device. A stopped connect or try is the one exception (below).
  One setup sends at most 3 wrong passwords.
- [Each wrong text stored with `Configure a device` may count toward the lock, and each wrong
  password in a pairing may count too (not known)] → Accepted. Each needs a confirmed page from
  the user. `README.md` names the lock.
- [One device connect sends a refused password twice, which is 2 of 7: Companion connects after
  its head start, the MRP connect that runs is dropped after it sent the password, and the MRP
  join sends it again; or the connect searches the network after its first call] → Accepted for
  the first case; the second call of a connect leaves out MRP (Decision 4). The driver sees one
  error and stops after it. Tests assert one mark, not one MRP connect.
- [A driver or a device that starts again many times sends an old stored password once or twice
  at each start. Several restarts in a short time can reach 7 wrong passwords: a device starts
  again up to 3 times in 10 minutes after panics (`src/panics.rs:68`), and a driver can be
  started again and again] → Accepted. ADR 0008 limits the restarts after a panic. The mark and
  the log line tell the user to enter the password. Keeping the refused password on disk would
  end it; that is not part of this change.
- [A connect or a try that is stopped after it sent the password leaves no `refused` value; the
  next connect sends the password again. `close_for` stops a connect and a running try
  (`src/device/actor/mod.rs:663`)] → Accepted: it needs a disconnect, a config change or a lost
  connection in that short time, and it is one wrong password each time.
- [During a lock, the right password also gets status 453 (not known), and after the lock the
  driver does not try it again] → Accepted by the maintainer on 2026-12-30: the user enters the
  password again in the setup, or starts the driver again. The log line of the lock says so.
- [After `Require Password` is turned off, a device with a stored password that was not accepted
  stays without MRP] → Accepted by the maintainer on 2026-12-30: the setup or a driver start
  brings MRP back. ADR 0036 names the cost.
- [Status 453 for a connect without a password is not a password error] → Not seen: the three
  connects with no password during the lock got `is_password_required`. Such an error would be
  tried again with the normal waits, as each unknown error; these connects send no password.
- [Connects with no password count toward the lock (not known), and a device without a stored
  password makes one each time a Remote asks] → Accepted: it is the only way to see that the
  setting was turned off. Three such connects during a lock got the normal answer.
- [A wrong password in a pairing gives another error than `is_auth` on a real device (ratv
  checked it only with its fake device)] → The setup then ends with the text of a failed
  pairing, and nothing is stored. Task 7.1 checks it with one wrong password.
- [A pairing with the password during a lock fails (not known)] → The setup ends with an error
  text, and nothing is stored.
- [The mDNS flag is missing or late: the PIN page shows, and the Apple TV shows no PIN] → The
  PIN page has the hint. A new setup reads the flag again. The connect error decides the mark.
- [The mDNS flag is old: the password page shows while the setting is off, and the Apple TV
  shows a PIN] → Not checked. The page asks for the AirPlay password; a user who enters the PIN
  there may get a pairing, and the PIN is then stored as the password. It does no harm while the
  setting is off, and it is an old password when the setting is turned on.
- [The AirPlay pairing of the setup (an Apple TV without a Companion service) with the password]
  → One run of task 1.1 worked. The driver has no code of its own for it: ratv picks the
  protocol.
- [A password with letters outside ASCII is encoded in another way than the Apple TV expects, so
  the right password is rejected] → Not checked. ratv builds the answers; the driver passes the
  text unchanged. The keyboard of the Remote and the keyboard of the Apple TV may give another
  Unicode form of the same letter. Task 7.2 tests a password with `å`, `ö`, a space and special
  characters on a device (the driver passes the text unchanged), and task 7.3 types it on the
  Remote. A failure is reported to ratv.
- [The setting is turned on, or the password is changed, while MRP is open] → Not checked whether
  the open connection stays (a report for pyatv says it does). The next connect finds it in each
  case, and a changed password then costs one or two wrong passwords.
- [`Pair a device again` of a connected device stores a new pairing key and a password] → The
  device connects again as for each new pairing, with the new password. Task 7.3 covers it on a
  device.
- [The Apple TV got a new address, another Apple TV with `Require Password` has the old one, and
  its password error at the first call of a connect marks the device] → Accepted: it needs both
  at once. A device without a stored password tries MRP at the new address when a Remote next
  asks; a device with a stored password after a setup visit or a driver start. Whether ratv
  reports the password error before the error of another device is not checked.
- [A crash, or an abort of the setup at the password page, between the pairing start and the
  store] → No pairing has ended at that point, so the Apple TV has no new paired client. After
  the pairing, an abort at the device page leaves a paired client that the driver does not
  know, as today.
- [The password is plain text in `config.json` and in the backup] → Same protection as the pairing
  key: on Unix the file can be read only by its owner, and the backup note names the passwords.
- [The password crosses the WebSocket connection in clear text when the driver does not run on
  the Remote, at the setup and in the backup] → As for the pairing keys today. The password is
  chosen by the user and may be used elsewhere, so `README.md` names it in its security text.
- [A log of the device config prints the password] → `Debug` of `AirplayPassword` prints `***`; a
  test formats a config with a password and searches the text.
- [An error text of ratv has the password, and the driver logs the error] → Task 1.3 reads the
  `Display` of the password errors and of the pairing errors in the ratv source.
- [An older driver version reads the new file] → It keeps `airplay_password` as an unknown field
  and connects without MRP, as today.

## Migration Plan

- No migration of `config.json`: the field is optional.
- Rollback: an earlier version ignores the field.
- Verification target: unit tests for the config, the setup pages, the actor arms, the request
  of the setup and the marks; `tools/remote-sim` against a real Apple TV with `Require Password`
  on for the pairing with the password, the connect, the log lines and the mark; the setup pages
  on the Remote. Built with the default features.
- The device tests send at most 3 wrong passwords in all when each runs once and the environment
  variable of remote-sim has the password of the Apple TV (tasks 7.1 to 7.3).
  No test locks the password check on purpose; the lock is tested with the error value of
  `ratv-airplay`.
- The person turns the setting on and off, because no command can do it. The test script gives the
  cue for each change and logs its time.

## Open Questions

- Does the Apple TV keep an open MRP connection when the setting is turned on or the password is
  changed? It changes no rule of this design; task 7.2 records both.
- How long does the lock of the password check last, and what ends it? It changes no rule of
  this design: the driver does not wait for the end of a lock.
