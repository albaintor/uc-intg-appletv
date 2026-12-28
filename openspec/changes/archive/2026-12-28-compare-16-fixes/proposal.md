# Proposal

## Why

A comparison of the driver with another driver found small faults that a user can notice:

- When the connection to the Apple TV closes three times while the driver reads the app icons,
  for example because the Remote goes to standby, the driver reads no icon until the app list
  changes or the driver starts again. Items without an image then show no app icon.
- An app that is installed while the driver reads the icons gets its icon only with the next
  app list read, up to 5 minutes later.
- A user who enters an IPv6 address of an Apple TV that also has an IPv4 address gets the IPv4
  address stored. The entered address is lost, without a reason: the driver can ask an IPv6
  address directly (change `ipv6-direct-query`).
- The log line for a connection without MRP does not name the artist, the album and the images
  that are missing.
- `play_media` refuses an app that was installed in the last 5 minutes, and the driver does
  not read the app list before the next timed read.

## What Changes

- A read of the app icons that fails because the connection closed or is not open is tried
  again and does not count as one of the 3 failed reads. A read that an answer above the size
  limit closed still counts.
- When the app list changed during a read of the icons, the next read starts when that read
  ends.
- The entered address is stored when the Apple TV has it and it is not a link-local IPv6
  address, also when it is an IPv6 address and the Apple TV has an IPv4 address.
- The MRP log line names `artist, album, some images` first.
- A `play_media` that is refused because the app is not in the app list makes the driver read
  the app list again, at most once in 10 s. The refused command stays refused.
- The driver sends a swipe with the ratv call `swipe_direction`. Same path and time; the release
  comes without the 16 ms rest. A device run checks that the Apple TV takes it in the same way
  (tasks.md, 5.2).
- A command that sent nothing takes its channel keys out of the count of sent channel keys, so
  a key that is sent again counts one time. The requirement for the count does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-artwork`: MODIFIED "App icons are read from the Apple TV"; ADDED "A lost connection
  is not a failed read of the app icons".
- `device-discovery`: MODIFIED "Each found Apple TV gets one address to store".
- `setup-flow`: MODIFIED "The advanced setup can enter an address or restore a backup".
- `device-connection`: MODIFIED "A connection can have only one protocol".
- `media-player`: ADDED "A refused app makes the driver read the app list again".

## Impact

- Integration API messages: `play_media` of the media player (`entity_command`); the setup
  messages of the address page. None is new.
- Apple TV protocol messages: the Companion request `FetchLaunchableApplicationsEvent`, for
  the app list and for the details of one app. None is new.
- tvOS versions: none known.
- No work in `ucr-integration` or `ratv`. No new dependency.
- Code: `src/device/actor/app_icons.rs`, `src/device/actor/connect.rs`, `src/setup/mod.rs`,
  `src/device/discovery.rs`, and the code of the app list read and of the swipes. Docs:
  `CHANGELOG.md`.
