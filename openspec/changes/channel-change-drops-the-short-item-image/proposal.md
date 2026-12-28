# Proposal

## Why

In a live TV app, a fast channel change gives wrong images that stay wrong. A Remote log shows two
cases. A channel that was left after less than 2 s gave its image to the next channel, and the
driver remembered it there, so that channel showed the image of the other channel on each later
visit. A program that got a second, different image (first the program image, then the channel
logo) lost its image seen before for good, so it showed the icon of the app.

## What Changes

- The newest image of an item is the image seen before for it. A second, different image replaces
  the first one.
- The image of a short item before is never remembered for the next item. It can still show for
  that one play of the item.
- Each channel up or channel down key that the driver sends counts for one next item change, for
  10 s. An item without an image that starts with such a change does not keep the image of the
  item before, also when that item was short.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-artwork`: modified requirements "An image seen before for the item" and "A fetch that
  finds no image"; new requirement "A channel key ends the stay of the image of the item before".

## Impact

- Integration API messages: `entity_change` with `media_image_url` of the media player;
  `entity_command` with the channel up and channel down commands of the media player and the
  remote entity.
- Apple TV protocols: the MRP now playing artwork request; Companion now playing info; the
  Companion key presses Page Up and Page Down.
- No tvOS version dependency.
- Code: `src/device/state.rs`, `src/device/actor/artwork.rs`, `src/device/actor/run.rs` and their
  tests, `CHANGELOG.md`.
- No work needed in ratv or in the library.
- No new dependencies.
