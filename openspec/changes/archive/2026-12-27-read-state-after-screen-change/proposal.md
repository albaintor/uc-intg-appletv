# Proposal

## Why

tvOS 27.3 keeps the media controls of a paused app after Home. The Home Screen check of the
driver clears now playing only when no app has media controls, so it does not run any more. For
a third-party app (seen with Telia Play), the Apple TV then no longer has the paused item, but it
sends no message about that on an open connection. The Remote keeps a paused item that Play
cannot resume.

A new read of the state fixes it: ratv runs of 2026-12-26 show that `AppleTv::refresh` on the
open connection removes such an item, and keeps the item of an app that still has it (Music, the
TV app, an app in front).

## What Changes

- When the screen settles (no screen event for 1.5 s), the media player shows an item that does
  not play, and the Home Screen check did not clear it, the driver asks the Apple TV again for
  now playing and the media control flags, and shows the answer.
- A Home press that the driver sent counts as a screen change: it starts the same 1.5 s wait.
- The driver does not ask at a fixed interval, not while the item plays, and not while the Apple
  TV has reported that it sleeps.
- `tools/remote-sim`: the step `home_playing` accepts an item that stays after HOME when the
  driver read the state again and shows what a new second connection shows. The step
  `suspended_wake` also takes the log line of a read that was skipped because one runs, and the
  step `power` waits 30 s for the Apple TV to turn on.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `device-state-sync`: ADDED "The state is read again when the screen settles with an item that
  does not play" and "A Home press of the driver counts as a screen change".

## Impact

- Integration API messages: `entity_change` for the entities that show the item. No new message.
- Apple TV protocol messages, all sent by `AppleTv::refresh` of ratv: the MRP playback queue
  request, the Companion `FetchNowPlaying` request (or the power state request, see the ratv
  rustdoc), and the Companion media control fetch (`FetchMediaControlStatus`, or the `_iMC`
  interest in the legacy form).
- tvOS versions: the kept media controls after Home were seen on tvOS 27.3 (build 24K330, Apple
  TV 4K). Older versions drop the controls and the Home Screen check clears the item as before.
- No work in ratv or in `ucr-integration`. No new dependency.
- Code: `src/device/actor/playing.rs`, `src/device/actor/run.rs`, `tools/remote-sim/src/checks.rs`.
  Docs: `CHANGELOG.md`, `docs/ARCHITECTURE.md`.
- Not tested by anyone: third-party apps other than Telia Play, Back to the Home Screen from the
  first screen of an app, and a read while the Apple TV is busy.
