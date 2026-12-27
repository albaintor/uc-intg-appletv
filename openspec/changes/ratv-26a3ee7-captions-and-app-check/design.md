# Design

## Context

Current State Analysis, measured at commit `4b364a5` (`main`). See proposal.md - Why for the
motivation.

The pin:

- `Cargo.toml:22` and `:52` pin `ratv` and `ratv-hap` at `fb2d33b`; `tools/remote-sim/Cargo.toml:13`
  pins `ratv` at the same commit. ratv `main` is 27 commits later, at `26a3ee7`.
- `src/entities/media_player.rs:652-653` map `channel_up` and `channel_down` to `Key::ChannelUp`
  and `Key::ChannelDown`. ratv `26a3ee7` has no such keys; `Key::PageUp` and `Key::PageDown` send
  the same Companion key codes (15 and 16).
- The driver uses no other item that ratv renamed or removed in this range (`TouchPhase`,
  `HidCommand`, `tap`, the text calls, `ratv_mrp::encode`): 0 uses in `src/` and in
  `tools/remote-sim/src/`.

What the new ratv does differently for calls that the driver makes, with no driver code change:

- A Companion `press` queues key down and key up together and does not wait for the answer to
  the key down.
- `swipe` sends its moves with touch phase 2, and cuts coordinates toward zero.
- `control_center` presses `Key::Power` (code 19, the code it sent before) and needs Companion.
- MRP messages have the form of iOS (device info, UUID identifiers, the player path on commands
  and queue requests). ratv asks for no artwork and keyboard updates; `artwork_id` and `artwork`
  work as before.
- The MRP calls `set_volume`, `set_muted` and `set_output_volume` do not wait for an answer.
- Companion media control uses the status form when the device has it; on a device without it
  the first media control flags can come after the connect.
- The text input events are registered, so they come on tvOS 27.3. The driver reads none.
- Close and connect: a close sends the MRP state `Disconnected` before TEARDOWN and removes
  seven Companion registrations; a dropped Companion `connect` future sends the close messages;
  a `_sessionStart` answer after the connect step limit gives `Error::Timeout`.
- `launch_app` sends `LaunchApp` first and `_launchApp` only after the device answered that it
  has no handler for `LaunchApp`. tvOS 27.3 answers `LaunchApp` for an app that it does not have
  without an error.

Commands and captions:

- `src/entities/media_player.rs:35-58` `SimpleCommand` has 21 names; `:687-711` `simple_command`
  maps each to an `Action`. The remote entity lists the same names after its 21 media player
  command names (`src/entities/remote.rs:60-67`), so one new variant adds the name to both
  entities.
- `src/device/commands.rs:31-76` `Call` has 38 kinds; `:473-548` `Sender::exec` runs each with
  one ratv call; `:400-420` `one_message` lists the calls that send one message, for the retry
  after a closed connection (`:448-456`).
- `src/device/commands.rs:184-207` `subtitle` steps through the MRP subtitle tracks and fails with
  `No subtitles` without tracks. The driver has no command for captions without tracks.
- `src/errors.rs:151-187` maps a ratv error to the error of the driver; an error without its own
  arm is `ServiceUnavailable`, which is logged as a warning.

Apps:

- `src/device/commands.rs:364-381` `play_media` sends any bundle id that is not empty. The app
  select and `select_source` take the bundle id from the app list (`:157-165`, `:271`), and browse
  lists only known apps (`src/device/browse.rs:60`), so only `play_media` can name another app.
- The app list is read at connect and then by a poll (`src/device/actor/playing.rs:556-565`), and
  is kept in the cache file of the device, so it is known right after a start.

## Goals / Non-Goals

Goals: build on ratv `26a3ee7`; one captions command that works without the subtitle track list;
a log line when `play_media` names an app that is not installed; a sim step that saves the app
icons for a look.

Non-Goals: any use of app icons in the driver; a change of the `subtitle` command or of the
subtitles select; new command names for the keys that ratv renamed (`CHANNEL_UP` and
`CHANNEL_DOWN` are names of the Integration API and stay).

## Decisions

### 1. One new simple command, `CAPTIONS_TOGGLE`

A new `SimpleCommand::CaptionsToggle`, last in the list, maps to a new `Action::ToggleCaptions`,
which plans a new `Call::ToggleCaptions`, which calls `AppleTv::toggle_captions`. The name follows
`MUTE_TOGGLE`. The owner chose a new simple command over a change of `subtitle`. Because both
entities share the list, the media player gets the name too; a list only for the remote entity
would be more code for less use.

Alternative, not taken: `subtitle` calls the toggle when the item has no tracks. It puts two
caption states (Companion and MRP) behind one command and changes a released requirement.

The call sends one message and tries no other way, so it is in `one_message`. A held
`CAPTIONS_TOGGLE` runs once, as every action without a hold kind.

### 2. The driver does not guess the caption state

ratv sends the other state than the Companion caption state, and that state changes only with
the next now playing event (about 0.6 s on tvOS 27.3). Two commands within that time send the
same state, and the second changes nothing. The driver adds no wait and no own state for this:
it shows what the Apple TV reports (ADR 0016). `Ok` of the call does not mean that captions
changed (the Home Screen answers and does nothing), so the driver logs nothing more.

`Error::CaptionsUnknown` (nothing was sent) gets its own arm in the error mapping:
`NotSupported` with the text `The Apple TV reports no caption state`, logged at info as the
other refusals. A handle without Companion fails with `NotConnected(Companion)`, mapped as
before.

### 3. `play_media` checks the app list

When the snapshot has at least one app and none has the bundle id, `play_media` fails with
`NotFound` and the text `App not installed: "<bundle id>"`. It runs in the plan, after the
answer, as the Up Next check next to it, so the Remote gets `OK` (ADR 0011) and the log has the
error. With an empty app list the id is sent as before: the driver cannot tell.

Trade-off, accepted by the owner: an app that was installed after the last read of the app list
is refused until the next read.

Alternative, not taken: send and only log a warning. The Remote and the log would still show a
launch that opened nothing.

### 4. `launch_app` stays in `one_message`

The second request of `launch_app` is sent only after the device answered that it has no handler
for the first, so the first opened nothing. After `Error::Closed`, a new try on the next
connection still cannot open the app two times. The comments at `one_message` say this.

### 5. Sim steps

`captions_toggle`, `app_icons` and `launch_unlisted` run only when `--only` names them. `captions_toggle` sends the
command through the driver, reads the caption state on the second connection and puts the first
state back. `app_icons` only reads: it walks `app_details` on the second connection and saves
each image under `test-results/app-icons/`, which git ignores.

### Bounds

None new in the driver: no queue, timer, cache or retry is added. The sim step `captions_toggle`
waits at most 5 s for each state change.

## Risks / Trade-offs

- [The new ratv changes how every key press, swipe and MRP message is sent] → A full remote-sim
  run on the Apple TV after the code work (tasks.md, phase 4); the driver has no code for these
  forms.
- [`Ok` of an MRP volume or mute call no longer means that the device answered] → The driver
  shows the volume and mute state that the Apple TV reports, as before; the sim volume steps
  check the reported state.
- [Two fast `CAPTIONS_TOGGLE` presses change the captions once] → Accepted; it is the behavior of
  the Apple TV for the request of the iPhone remote (Decision 2).
- [The older captions form (source version before "600.20") is not tested on any device] →
  Named in proposal.md; ADR 0019 asks for no driver code for it, and the driver has none.
- [A fresh app is refused by `play_media` until the app list is read again: at most 300 s
  later while Companion is open, else at the next connect] → Accepted (Decision 3); the app select and browse never offer such an app.
- [The check compares the bundle id exactly. An id in another case, or an app that tvOS can open
  and does not list, is refused. With the old pin the driver sent every id. No device run has
  shown such an app, and no planned run can: the walk of `app_icons` and the app list of the
  driver come from the same request of the Apple TV] → The opt-in sim step `launch_unlisted`
  launches bundle ids that the app list does not have and asks the owner if an app opened. The
  owner decides on the check after that run (tasks.md, 4.5 and 4.7).
- [An app that was removed since the last read of the app list can still be picked in the app
  select. The launch is answered without an error, so the app select shows it as the opened app
  until its drop rule or the next read of the list] → Accepted; it comes with the pin.
- [`CAPTIONS_TOGGLE` on a sleeping Apple TV wakes it first, as every command that needs power.
  On a device with a source version before "600.20", ratv sends the older captions form also
  without a caption state] → Accepted; the spec describes the tested form.

No Failure Mode Analysis: the change does not touch the connect, pairing, standby, the actor
lifecycle, voice audio or files of the driver. The connect and close behavior that comes with
the pin is covered by the full sim run and the opt-in steps `conn_lost` and `hold` (tasks.md,
4.5).

## Migration Plan

Verification target: unit tests for the command mapping, the error text and the app check; the
full check set of README.md, Development, with the default features; then remote-sim against a
real Apple TV: the full run for the pin, `--only captions_toggle` and `--only app_icons`. No
step needs the physical Remote. No stored data changes. A Remote that already has the entities
shows `CAPTIONS_TOGGLE` after the entities are added again.

## Open Questions

- Use of the app icons in the driver: answered 2026-12-26. The icons are PNG files without a
  transparent background. The owner chose to show the icon of the app when an item has no
  artwork. That is its own change.
- The app check after the `launch_unlisted` run: answered 2026-12-26. All ten candidate ids are
  in the app list, so nothing was sent and the run shows no app outside the list. The owner
  keeps the check.

## Device runs

remote-sim on 2026-12-26, driver and sim on ratv `26a3ee7`:

- `captions_toggle`: passed. Captions were on 719 ms after the answer and off again 612 ms
  after the second command.
- `app_icons`: passed. 27 apps, 27 images, 1,911,571 bytes, the walk took 700 ms.
- `launch_unlisted`: nothing sent, see Open Questions.
- `conn_lost`: passed.
- `hold`: the held Select key (1500 ms) opened the context menu and then marked the icon to
  move. The step now asks for either result.
- Full run: `quick_wake` and `home_playing` failed, and `item_position` was skipped because the
  driver showed STANDBY. Neither comes from the pin. ratv runs of the same day (tvOS build
  24K330, also with the ratv code before the MRP changes) show for a third-party app: after a
  pause and Home, the Apple TV gives a new MRP connection no item, an open connection keeps the
  paused item and gets no message, and a `refresh` on the open connection removes the item.
  Music and the TV app keep their paused item after Home, also after a `refresh`. The owner
  confirms that tvOS 27.3 keeps the paused item of most apps after Home. `quick_wake` now compares with a new
  second connection. The Home Screen rule of the driver and the step `home_playing` expect the
  older behavior; a change of that rule is its own change.

remote-sim on 2026-12-27, driver and sim on ratv `22809b4`, tvOS 27.3, dev build of the driver:

- `captions_toggle`: passed. Captions were on 711 ms after the answer and off again 609 ms
  after the second command.
- `app_icons`: passed. 27 apps, 27 images, the walk took 733 ms.
- `launch_unlisted`: nothing sent. Each of the 10 bundle ids that the step tries is in the app
  list.
- `conn_lost`: passed. The connection closed 18 s after the cut, the media player was
  unavailable only after a failed connect, and the full connect came when the network was back.
- `hold`: passed with a movie in the Apple TV app. The held Home key opened Control Center, the
  held Select key opened the context menu, the held skip forward moved the position 87 s and
  stopped at the release. Two runs before it failed in the skip part: the step sent the skip on
  the Home Screen, and the item was live TV. The step now asks for an item that can skip and
  opens its app again before the skip.
- `home_playing`: passed with the Apple TV app and with a third-party live TV app.
- Full run: 41 passed, 5 skipped, 1 failed. Skipped: `volume` (no volume level with HDMI-CEC),
  `speed` (the app lists no speeds), `wake_home`, `sleep_clear` and `home_source` (the Apple TV
  kept or removed the paused item in a way that the step cannot use). Failed: `power`. The
  Apple TV reported awake, the step sent `toggle` 17 ms later (sleep) and `toggle` again
  (wake), and the Apple TV did not wake in 30 s. The same sequence passed in a run of the step
  alone on the same day (awake after 14.45 s). ratv sends one Wake press and does not check the
  power state. Not from the pin. A wake retry is asked from ratv.

