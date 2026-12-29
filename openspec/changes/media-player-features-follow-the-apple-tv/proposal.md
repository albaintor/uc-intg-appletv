# Proposal

## Why

The media player always lists all its volume, shuffle and repeat features (ADR 0032, ADR 0033).
So the Remote shows controls that do nothing:

- Without HDMI-CEC the Apple TV cannot change the volume. The volume slider, the volume keys and
  the mute buttons stay on the Remote and do nothing.
- With HDMI-CEC the Apple TV reports no volume level. The slider stays at 0 or at an old value,
  and a move of it does nothing. `mute` and `unmute` do nothing.
- While an app plays an item without shuffle or repeat, for example a station in the Music app,
  the shuffle and repeat buttons do nothing.

A test build (branch `test/runtime-features`, never merged) showed on a Remote 3 with firmware
2.15.0 and tvOS 27.3 that the driver can change the features while it runs: the Remote shows the
new controls after the next open of the media player screen, and it sends no command for a
feature that is not listed. ADR 0033 rejected a change of the feature list because of a wrong
volume slider after a change. The test build saw a wrong slider only in the HDMI-CEC case without
a level, where this change hides the slider.

The maintainer chose on 2026-12-29 that the features follow what the Apple TV reports.

## What Changes

- The volume slider (`volume`) is listed only while the Apple TV can change the volume and
  reports the `ABSOLUTE` volume capability. `volume_up_down` and `mute_toggle` are listed while it
  can change the volume. `mute` and `unmute` are listed while it can change the volume and
  reports the `MUTE` volume capability.
- `shuffle` is listed while the app lists `ChangeShuffleMode`, and `repeat` while it lists
  `ChangeRepeatMode`. While the app lists no commands, for example while nothing plays or before
  MRP sends the list, they keep their value.
- The features change only when the Apple TV has reported the value they depend on. Until then,
  and while the Apple TV or MRP is not connected, the media player keeps the features it has.
  When the driver adds the Apple TV, it has all features, as today.
- A rename keeps the features of the moment. A restart of a device after a panic sends the kept
  features one time at its start.
- New ADR 0035 supersedes the parts of ADR 0032 and ADR 0033 that fix the feature list. The
  Mute key rule and the hidden mute state of ADR 0032, and the answer OK for shuffle and repeat
  that the app does not list of ADR 0033, stay in force.
- The voice assistant entity does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-player`: the feature list follows the volume control, the volume capabilities and the
  command list that the Apple TV reports.

## Impact

- Integration API messages: the event `entity_available` that the library sends at a new
  definition of an entity, and the response to `get_available_entities`. The Remote sends no
  `entity_command` for a feature that is not listed.
- Apple TV protocols: MRP `VolumeControlAvailabilityMessage`,
  `VolumeControlCapabilitiesDidChangeMessage` and `GetVolumeControlCapabilitiesResultMessage`
  (the `available` flag and the capabilities, as ratv reports them in `ratv::mrp::Volume`), and
  the supported commands of the MRP now playing state.
  No new message is sent.
- tvOS: the HDMI-CEC case without `ABSOLUTE` and `MUTE` was seen on tvOS 27.3. The rule reads the
  flags, not the version.
- Code: `src/entities/media_player.rs`, `src/device/state.rs`, `src/device/actor/mod.rs`,
  `src/device/mod.rs`,
  `src/driver/link.rs`, `src/driver/manager.rs`, and the tests that build the media player.
- Test tools: a new step in `tools/remote-sim`.
- Docs: `README.md` (Known limits), `docs/ARCHITECTURE.md`, `CHANGELOG.md`, ADR 0035 and
  `docs/adr/README.md`.
- Library: no work in ratv: `ratv::mrp::Volume` has `available` and `capabilities` at the pinned
  revision `055ef42`. No work in ucr-integration: `EntityHandle::redefine` at `e04c7f8` keeps the
  attributes and subscriptions, tells the Remotes, and sends nothing for an equal definition. No
  new dependencies.
- Remote UI: an open media player screen does not redraw after a change of the features until it
  is opened again. This is a fault of the Remote UI. A report to Unfolded Circle is drafted and
  not posted yet.
