# Design

## Context

Current state, measured against commit `83b3cc5`:

- `Planner::plan` turns `Action::PlayPause` into `Call::PlayPause` (`src/device/commands.rs:126`),
  which runs ratv `AppleTv::play_pause`. `play_pause` of the media player and `PLAY_PAUSE` of the
  remote entity both give `Action::PlayPause`.
- The actor builds the ratv options of a connect in `client_options`
  (`src/device/actor/connect.rs:93`): the client name and the stall timeout.
- A device has two options, `global_volume` and `siri_mode` (`src/config_store.rs:58`). The
  pages show them in `options` (`src/setup/pages.rs:50`) and read them in `apply_options`
  (`src/setup/mod.rs:334`). `update_config` connects again only after a change of the address,
  the pairing or the device ids (`src/device/actor/mod.rs:944`).
- ratv is pinned at `895b22a`. ratv `6eb7ed9` has four more commits. One changes the library:
  `827b3b5` adds `ClientOptions::play_pause_key_when_nothing_plays`, off by default and set at a
  connect. With it, `AppleTv::play_pause` presses `Key::PlayPause` when MRP is open, MRP has sent
  its first value, and the value has no playback state, no title and an empty command list. The
  other three change docs and an example (told by the ratv maintainer session).

Device runs, 2026-12-28, tvOS 27.3, nothing plays, one `play_pause`. The driver runs used the
sim step `play_pause_ways`; the ratv runs used the ratv probe:

| On the screen           | Media command                           | Play/Pause key          |
|-------------------------|-----------------------------------------|-------------------------|
| Music app               | Music played after 3 presses            | Music played, 1 press   |
| Apple TV app            | nothing, no answer for 5 s              | the last show played    |
| A third-party app page  | music started in the background         | nothing                 |
| Home Screen             | music started in the background         | nothing                 |

With a paused song of the Music app, the media command resumed it from every screen, also on a
new connection. The key did nothing on the Home Screen.

The Apple TV does not tell which app is on the screen.

## Goals / Non-Goals

**Goals:**

- One press of the play/pause button reaches the app on the screen when nothing plays.
- `play_pause` stays a media command where it works: it resumes a paused item from every screen.
- A user can turn the rule off for an Apple TV.

**Non-Goals:**

- No change of the default command of the Remote button.
- No rule in the driver for when to press the key: ratv decides with its live MRP value. The
  copy of now playing in the driver can be older, and the driver clears it on the Home Screen
  and after a wake while the Apple TV still has a paused item.
- No rule for a paused item of another app than the one on the screen. The media command goes
  to the app of that item (ADR 0016).
- No command that opens the Music app.

## Decisions

1. **The rule is in ratv, the choice in the driver.** The driver only sets the ratv option.
   Alternative: a rule in `Planner` on the snapshot. It was built and dropped: a review found
   that the snapshot is empty after the Home Screen clear and the wake clear while a paused item
   exists, so the rule would press the key where the media command resumes.
2. **On by default.** A press that does nothing in the app on the screen is worse than no start
   of music from the Home Screen (decision of the maintainer).
3. **One option for each device, in the advanced setup.** `DeviceConfig::play_pause_key`, shown
   after the Siri protocol. It is stored in `config.json` and is in the backup. Alternative: one
   switch for the driver, as an own menu action with an own settings file. It is not in the
   backup and needs a new file store.
4. **A stored device without the field has the option on.** The field is lenient like
   `global_volume`: a value that is not a boolean takes the default and is logged.
5. **A change connects again.** ratv takes the option only at a connect. `update_config`
   connects again when the value changed, like after a new address, but keeps the known
   endpoints. A device with a pairing error does not connect for it and keeps its status: the
   option does not make the pairing valid, and the next connect uses the option.

## Risks / Trade-offs

- [Home Screen, nothing plays] → Play/pause does nothing. Without the option the Apple TV
  starts music in the background. Seen only after all apps were closed in the app switcher: the
  Music app keeps its song otherwise, and the media command resumes it. README names it.
- [A new connection does not get the paused item of a third-party app] → Seen before on tvOS
  27.3. ratv then has an empty value, presses the key, and the item is not resumed from the Home
  Screen. Not tested with the option on: tasks.md 3.2.
- [The setup turns the option on or off while a command runs] → The device connects again: a
  command that does not run yet is not sent, like after a new address.
- [A press in the first second after the MRP connect] → ratv waits for the command list of the
  app, at most 1 s, before it decides. Later presses go out at once.
- [The Apple TV sleeps or shows the screensaver] → ratv handles the screensaver before this
  rule. The driver turns the Apple TV on before the call, as before.

Failure modes of the connection: the only new one is the reconnect after a change of the
option. It uses `reconnect_for_config`, the path of a new address.

Bounds: none new.

## Migration Plan

- Verification: the unit tests named in tasks.md, default features. remote-sim against a real
  Apple TV with `--only play_pause_ways` and `--only play_pause_reconnect` (tasks.md, phase 3).
- `config.json` and backups: nothing to migrate. A file without `play_pause_key` loads with the
  option on, and the driver writes the field at the next save.

## Device results

2026-12-28, tvOS 27.3, remote-sim with the driver of this change, the option on.

- `play_pause_ways` (tasks.md 3.1): the Music app was closed in the app switcher and a video
  played in the Apple TV app. After the Music app opened, the Apple TV reported no state, no app
  and no title. One `play_pause` started a song in the Music app. After `PAUSE` and `HOME`,
  `play_pause` resumed the song from the Home Screen, and `PLAY_PAUSE_KEY` did not.
- `play_pause_reconnect` (tasks.md 3.2), with a video of the Apple TV app: after `PAUSE` and
  `HOME`, the new second connection and the new driver connection both got the paused video,
  and `play_pause` resumed it from the Home Screen.
- `play_pause_reconnect` (tasks.md 3.2), with a live TV channel of a third-party app: after
  `PAUSE` and `HOME`, the old second connection had the paused channel. The new second
  connection and the new driver connection got no state, no app and no title, also after
  `play_pause` and after `PLAY_PAUSE_KEY`. The connections report nothing for this channel, so
  the run does not show whether it resumed.
- `play_pause_reconnect` (tasks.md 3.2), with a video of a third-party app: after `PAUSE` and
  `HOME`, the new second connection and the new driver connection both got the paused video,
  so `play_pause` was the media command. After it, both connections had no state, no app and
  no title, also after `PLAY_PAUSE_KEY`. The Apple TV stayed on the Home Screen.

- Real Remote (tasks.md 3.3), with the driver of this change installed: the options page of
  the advanced setup has the checkbox, ticked. With the Music app closed in the app switcher
  and opened again, one press of the play/pause button played a song.

No run shows a resume that the option takes away. Not checked: the live TV channel on the
Home Screen with the option off.

## Open Questions

None.
