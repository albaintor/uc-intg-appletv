# Proposal

## Why

When only one of the two protocols is open, the driver logs what does not work. Both lines are
wrong against ratv `22809b4`, so a user who reads the log looks for the fault in the wrong place:

- The MRP line says that the volume is not available. ratv sets the volume over Companion then.
  What is lost is the volume state and the mute command. The line also does not name seek, stop,
  shuffle, repeat, the playback speed, like and dislike, which all need MRP.
- The Companion line names the power state only, but power on and off need Companion too. It
  does not name the captions toggle, Control Center, Guide, the channel keys and Screensaver.

## What Changes

- The two log texts of `lost_features` name what is lost, as ratv `22809b4` routes the calls.
- No behavior of a command or of an entity changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `device-connection`: MODIFIED "A connection can have only one protocol" (the two log texts in
  its scenarios) and MODIFIED "Commands and Siri in Auto wait at most 0.5 s for the MRP join"
  (it points to the MRP line and no longer repeats the text).

## Impact

- Integration API messages: none.
- Apple TV protocol messages: none.
- tvOS versions: none.
- No work in `ucr-integration` or `ratv`. No new dependency.
- Code: `src/device/actor/connect.rs` (two texts). No doc quotes the texts.
- No `CHANGELOG.md` line: only the text of two log lines changes.
- Not tested on a device: the texts follow the ratv source, not a case of the Apple TV.
