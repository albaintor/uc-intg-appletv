# Proposal

## Why

Many apps send no image for the item that plays, for example live TV apps. The media player on
the Remote then shows an empty image area. The Apple TV has an icon for each installed app, and
the driver knows which app plays the item. The icon tells the user at one look which app plays.

The maintainer decided on 2026-12-26 to show the icon of the app when an item has no artwork.

## What Changes

- The driver reads the icon of each installed app from the Apple TV and keeps it on disk.
- When the media player shows an item and the artwork rules give no image for it, the media
  player shows the icon of the app that plays the item.
- An item whose app is not known, or whose app has no kept icon, shows no image, as today.
- The icons of apps that are no longer installed are deleted. The icons of a removed Apple TV are
  deleted with its other images.

Not in this change: an icon while nothing plays, and icons in the source list or in the media
browser.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-artwork`: ADDED "An item without an image shows the icon of its app", "App icons are
  read from the Apple TV" and "App icons are kept apart from the item images".

## Impact

- Integration API messages: `entity_change` of the media player with `media_image_url`. No new
  message.
- Apple TV protocol messages: the Companion request `FetchLaunchableApplicationsEvent` with app
  metadata, one app per request (`AppleTv::app_details` of ratv). The app list request that the
  driver sends today stays as it is.
- tvOS versions: seen on tvOS 27.3 (build 24K330, Apple TV 4K): 27 apps, 27 PNG icons, 1.9 MB,
  0.7 s for all. Not checked on older versions. A device that does not answer the request shows
  no icons.
- No work in ratv or in `ucr-integration`: `app_details` is in the pinned ratv `26a3ee7`, and the
  kept images (`ArtworkStore::keep`, `cached`, `remove`) are in the pinned library `ae9b67e`. No
  new dependency.
- Code: `src/device/actor/` (a new module for the icons, `playing.rs`, `mod.rs`),
  `src/device/state.rs`, `src/entities/media_player.rs`, `tools/remote-sim/src/checks.rs`.
  Docs: `CHANGELOG.md`, `docs/ARCHITECTURE.md`, `README.md` if it lists the disk use, a new ADR.
- Disk: the kept icons use the limit of the library for kept images (10 MB for all Apple TVs),
  apart from the 16 MB of the item images.
