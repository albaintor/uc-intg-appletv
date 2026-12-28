# Proposal

## Why

In a live TV app, several channels can show programs with the same title, for example "No program
information". The driver sees one item, so the image seen before for that title shows on all of
these channels, also when it is the image of only one of them. A sim run showed that the app
gives no field that names the channel, but that the playback position starts again after each
channel key.

## What Changes

- After a channel key that the driver sent, a now playing value with the same title, artist and
  album and a position that started again is a new item on another channel.
- The title, artist and album of such an item count as shared by channels: the image seen before
  for them is forgotten, and no image is remembered for them again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-artwork`: modified requirement "An image seen before for the item"; new requirement "The
  same title after a channel key is a new item". Both build on the change
  `channel-change-drops-the-short-item-image`, which is archived first.

## Impact

- Integration API messages: `entity_change` with `media_image_url` and the media position of the
  media player; `entity_command` with the channel up and channel down commands.
- Apple TV protocols: the MRP now playing info with the elapsed time and its timestamp; the MRP
  now playing artwork request.
- No tvOS version dependency.
- Code: `src/device/state.rs`, `src/device/actor/artwork.rs` and their tests,
  `src/device/actor/playing.rs` (a debug line), `CHANGELOG.md`.
- No work needed in ratv or in the library.
- No new dependencies.
