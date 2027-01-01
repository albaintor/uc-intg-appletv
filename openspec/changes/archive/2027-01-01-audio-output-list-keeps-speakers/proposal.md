# Proposal

## Why

The audio output list is often incomplete: HomePods and other AirPlay speakers disappear or show up
late. Each AirPlay scan replaces the whole list, so one lost answer removes a speaker for about 5
minutes.

## What Changes

- A known speaker stays in the list until it misses 3 scans in a row. Until then, the next scan
  comes after 15 s, also after a failed scan, or at the next connect. A failed scan is no miss.
- The AirPlay scan takes 5 s instead of 3 s, as in pyatv.
- A speaker in the group of the Apple TV that is not in the list starts a scan, unless the last scan
  that found all known devices ended less than 15 s ago.
- The new ratv revision also finds speakers that publish only AirPlay `pi`, as speakers of other
  makers do, and finds more speakers in one scan.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `device-state-sync`: modified requirement "The AirPlay scan runs only when the list is old"; new
  requirements "A speaker that misses a scan stays in the list" and "A new speaker in the group
  starts a scan".

## Impact

- Integration API messages: `entity_change` with `options` of the audio output select and
  `sound_mode_list` of the media player.
- Apple TV protocols: mDNS for the scan; the MRP device info message, which has the group.
- No tvOS version dependency.
- Code: `src/device/discovery.rs`, `src/device/actor/mod.rs`, `src/device/actor/connect.rs`,
  `src/device/actor/playing.rs` and its tests, `docs/ARCHITECTURE.md`, `CHANGELOG.md`.
- ratv: the pin moves to the revision with henrikwidlund/ratv#34. No work is needed in the
  library.
- No new dependencies.
