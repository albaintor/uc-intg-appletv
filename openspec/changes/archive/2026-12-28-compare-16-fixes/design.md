# Design

## Context

Current State Analysis, measured at commit `370795e`. See proposal.md - Why for the motivation.

The app icons, `src/device/actor/app_icons.rs`:

- `MAX_FAILURES` is 3 (`:16`). `walk_due` (`:37-39`) lets a read of the icons (a walk) start
  while fewer than 3 walks in a row failed.
- `app_icons_walked` (`:167-197`) counts each error of a walk (`:192`), also
  `ratv::Error::Disconnected` and `ratv::Error::Closed`. The test `walk_decision` names this
  rule ("A closed connection counts as a failure").
- After a walk without an error, `:178` clears `checked` when the app list changed during the
  walk. No walk starts there: the next one starts in `apps_read`, with the next app list read.
  The app list is read at most every 5 minutes (`POLL_INTERVAL`, `src/device/actor/playing.rs:18`).

The stored address:

- `stored_address` (`src/setup/mod.rs:249-253`) stores a typed address only if it is IPv4. The
  reason was that the scan could not send to IPv6. Commit `64bb65d` removed that reason: `find`
  and `scan_apple_tvs` ask an IPv6 host from an IPv6 socket (`ask_host`,
  `src/device/discovery.rs:50-56`).
- The stored address is used as the target of the direct query in `find`
  (`src/device/discovery.rs:82-104`) and is kept while the Apple TV has it (`new_address`,
  `:156-161`). The connect does not use it: it takes the endpoints of the device that the scan
  found (`Endpoints::from`, `src/device/actor/connect.rs:844` and `:1048`), and ratv puts an
  IPv4 address first there (`address_rank`, ratv `5a21f0b`,
  `crates/ratv-discovery/src/collector.rs:257-264`).
- `pick_address` (`src/device/discovery.rs:166-171`) never gives a link-local IPv6 address: the
  configuration has no scope id. `new_address` counts a stored link-local address as gone.

The log line, `lost_features` (`src/device/actor/connect.rs:1192-1204`): the MRP text names no
artist, album or image. Without MRP, now playing has only the Companion data: app, title,
state, rate, length, position, image data and the caption state (ratv `5a21f0b`,
`crates/ratv/src/now_playing.rs:332-344`). An item without image data from Companion waits for
MRP for its image (`needs_artwork_fetch`, `src/device/actor/artwork.rs:232-237`).

The refused app: `src/device/commands.rs:403` gives `App not installed`. The app list is read
only at a connect and every 5 minutes.

ratv at `5a21f0b` (source read for this change):

- `Error::is_closed` (`crates/ratv/src/error.rs:332`) is true for `Closed` and `Disconnected`.
  `Error::NotConnected` (`:100`) is the error of a call for a protocol that did not connect.
- An answer above the frame limit of 1 MiB closes the Companion connection. The call fails
  with `Disconnected`, and `closed` of the Companion client gives a reason where
  `Error::is_too_large` is true (`crates/ratv/src/apple_tv.rs:1920-1924`).
- `companion::Client::closed` (`crates/ratv/src/companion/client.rs:2416`) returns when the
  connection task has ended. A call fails with `Disconnected` or `Closed` only when that task
  has dropped the answer channel, so `closed` returns soon after such an error.

## Goals / Non-Goals

Goals: the changes of proposal.md.

Non-Goals: a push of app list changes from the Apple TV; a scope id in the configuration; a
change of the address that the connect uses.

## Decisions

### 1. A lost connection is not a failed read of the icons

`failure` decides if a failed walk counts. It does not count when the error only says that the
connection is closed (`is_closed`) or that Companion is not connected (`NotConnected`). Such a
walk is logged at info, as a command for an Apple TV that is off (`failure_level`,
`src/device/actor/run.rs:838`). It is tried again with the next app list read, as before.

Exception: the walk asks the Companion client why it closed. When the reason is too large
(`is_too_large`), the walk counts and the reason is logged as a warning. Without this, each
walk would close the Companion connection again, every 5 minutes without an end.

Alternative, not taken: count no closed connection at all. See the exception.

### 2. A list that changed during a walk gets its walk at once

After a walk without an error, `app_icons_walked` calls `walk_app_icons`. It starts a walk only
when `walk_due` is true, which needs a list that changed during the walk. After a failed walk
nothing starts, so a failing Apple TV gets no request loop.

### 3. A typed address is stored unless it is link-local

`stored_address` takes the typed address when the Apple TV has it and it is not a link-local
IPv6 address. A link-local address cannot be stored: the configuration has no scope id.

### 4. The MRP log line

`lost_features` names `artist, album, some images` first. "Some": Companion sends image data
for some items, and an image seen before or the app icon can still show.

### 5. A refused app reads the app list again

The refusal asks the actor for a new read of the app list, at most once in 10 s. The command
stays refused: a launch after the read would come late and without an answer to the Remote.
ratv at `5a21f0b` has no event for a change of the app list: the Companion `Event` type
(`crates/ratv-companion/src/message.rs:1399`) has no such variant. Whether the Apple TV sends
such a message was not checked. The maintainer asked for the read.

### 6. Swipes use `swipe_direction` of ratv

The driver keeps no start points of its own: `swipe_direction` has them. Its release follows
the last move with no wait, where `swipe` rests 16 ms before its release (ratv `5a21f0b`,
`crates/ratv/src/apple_tv.rs:1961-1973`). No device run has shown that the Apple TV takes
these swipes in the same way: the device check of tasks.md shows it.

### Bounds

- The read of the app list after a refused app: at most once in 10 s. A refused command in
  that time starts no read.
- No new bound for the icons: 3 failed walks in a row, as before.

## Risks / Trade-offs

- [A connection that closes at each walk for a reason that is not "too large"] → The walk is
  tried again only with an app list read, at most every 5 minutes, and only while Companion is
  open.
- [An app list that changes during each walk] → Each change starts one walk when the walk
  before ends. The app list is read at most every 5 minutes, or once in 10 s after a refused
  app.
- [A stored IPv6 address that does not answer] → `find` asks it for 2 s and then scans the
  network, as for an IPv4 address.

Failure Mode Analysis (the connection to the Apple TV):

- [The Companion connection closes during a walk] → the walk ends, is logged at info, and is
  tried again with the next app list read.
- [An icon answer above 1 MiB] → ratv closes Companion; the walk counts as failed; after 3 in
  a row no walk starts until the app list changes. No test device has shown this case; the
  rule keeps the stop that existed before this change.
- [The wait for the reason of the close] → it ends when the connection task has ended, which
  is the cause of the error.

## Migration Plan

Verification target: unit tests (`failure_counts`, `walk_decision`,
`walk_end_starts_the_walk_of_a_changed_list`, `stored_address_is_the_typed_address_of_the_device`,
`a_typed_address_is_entered_only_for_its_apple_tv`, and the tests of the app list read and of
the channel key count); the full check set of README.md, Development, with the default features; two
device runs with remote-sim (tasks.md, phase 5). No stored data changes: a device that has an
IPv4 address stored keeps it.

## Device results

2026-12-28, tvOS 27.3, remote-sim with the driver of `main` after this change.

- Setup with a typed address (tasks.md 5.1): `pair-driver` with a global IPv6 address of an
  Apple TV that also has an IPv4 address. The pairing started 6 ms after the query to the typed
  address. The setup stored the typed IPv6 address in `config.json` with `manual_address` true;
  the file had the IPv4 address before. The pairing used the IPv4 endpoint of the scan, as the
  Context says. In the next run the driver logged
  `found at` with the stored IPv6 address and connected with Companion in 51 ms and with MRP in
  63 ms. The check `states` passed with 0 warnings and no errors in the driver log.
- Swipes (tasks.md 5.2): `simple_commands` sent `SWIPE_DOWN`, `SWIPE_UP`, `SWIPE_RIGHT` and
  `SWIPE_LEFT`, each answered with code 200. The maintainer saw the focus move on the Apple TV
  for each of the four.

## Open Questions

None.
