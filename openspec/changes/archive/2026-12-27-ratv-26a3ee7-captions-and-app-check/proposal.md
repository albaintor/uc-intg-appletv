# Proposal

## Why

ratv `main` (`26a3ee7`) follows the iPhone remote for keys, touch, text input, media control and
apps, follows iOS for MRP, and has a captions toggle. The driver is 27 ratv commits behind
(`fb2d33b`). Three things matter for a Remote user:

- There is no captions button. The `subtitle` command and the subtitles select need the subtitle
  track list of the app (MRP); some apps give none. The iPhone remote has a captions button that
  works without that list.
- With ratv `26a3ee7`, `play_media` with an app that the Apple TV does not have logs no error:
  ratv sends the launch request of the iPhone remote, and tvOS 27.3 answers it without an error
  and opens nothing. A user with a stale app id in an activity sees nothing happen and finds no
  reason in the log. With the old pin, ratv sent the older request, which tvOS 27.3 refuses for
  such an app.
- The driver must build with the current ratv to get its fixes. `Key::ChannelUp` and
  `Key::ChannelDown` are gone in it.

## What Changes

- The ratv pin moves from `fb2d33b` to `26a3ee7`, in the driver and in `tools/remote-sim`.
  `channel_up` and `channel_down` send `Key::PageUp` and `Key::PageDown`, the names of Apple for
  the same key codes (15 and 16).
- New simple command `CAPTIONS_TOGGLE` on the media player and the remote entity: it turns the
  captions of the playing item on or off, as the captions button of the iPhone remote does.
- `play_media` with an app that is not in the known app list sends nothing and logs
  `App not installed: "<bundle id>"`. With no app list yet, the launch is sent as before.
- `tools/remote-sim` gets three opt-in steps: `captions_toggle`; `app_icons`, which saves the
  app icons that ratv can now read, so that the owner can judge them before any use in the
  driver; and `launch_unlisted`, which shows whether the Apple TV opens an app that its app list
  does not have.

Behavior that comes with the pin and is not changed by driver code (design.md, Context, lists
it): Companion presses send key down and key up together, swipes use the touch phases of the
iPhone remote, MRP messages have the form of iOS, the MRP volume and mute calls do not wait for
an answer, and Companion media control uses the status form.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-player`: MODIFIED "Simple commands" (the list gets `CAPTIONS_TOGGLE` as its last entry)
  and "Play media ids" (names the exception). ADDED "Captions toggle" and "An app that is not
  installed is not opened".
- `remote-entity`: MODIFIED "Features and simple commands of the remote entity" and "The media
  player command names of the remote entity": 22 simple commands of the media player follow the
  21 media player command names.

## Impact

- Integration API messages: `entity_command` for the media player and the remote entity
  (`CAPTIONS_TOGGLE` as a simple command and as a name in `send_cmd` and `send_cmd_sequence`,
  `play_media`), and the entity definitions (`simple_commands`). A Remote that has the entities
  keeps its old command lists until the entities are added again (README.md, Update).
- Apple TV protocol messages: Companion `ToggleCaptions` (or media control command 13 on a device
  with a source version before "600.20"), Companion `LaunchApp` with a fallback to `_launchApp`,
  and, only in the sim step `app_icons`, `FetchLaunchableApplicationsEvent` with a range.
- tvOS versions: ratv tested the captions toggle and the launch answer on tvOS 27.3 (Apple TV
  4K, AppleTV18,1). The older captions form is not tested on any device.
- Work in ratv: done, commits `e98278a` (apps) and `08f54f5` (captions toggle). No work in
  `ucr-integration`.
- New dependency, through ratv with its feature `companion`: `unicode-segmentation` 1.14.0,
  license MIT OR Apache-2.0. No feature flag of the driver turns it on or off.
- Code: `Cargo.toml`, `Cargo.lock`, `tools/remote-sim/Cargo.toml`, `tools/remote-sim/Cargo.lock`,
  `src/entities/media_player.rs`, `src/device/commands.rs`, `src/errors.rs`,
  `tools/remote-sim/src/`. Docs: `README.md`, `CHANGELOG.md`, `docs/ARCHITECTURE.md`,
  `tools/remote-sim/README.md`, `THIRD-PARTY-LICENSES.md`.
- Not in this change: any use of the app icons in the driver. The owner decides after the
  `app_icons` run.
