# Proposal

## Why

The driver remembers, in memory, the last image that it showed for an item, by title, artist and
album. It shows this image again when the Apple TV gives no image for the item. When the
remembered image is wrong, for example for a title that several programs share, the user can
only restart the driver to get rid of it.

## What Changes

- New simple command `CLEAR_IMAGE_CACHE` on the media player and the remote entity. It makes the
  driver forget the images that it remembers for the items of the Apple TV, and which titles
  count as shared by channels.
- When the image of the current item is an image that the driver serves, the driver drops it and
  asks the Apple TV for the image of the item again. An image URL of the Apple TV stays.
- The command sends no command to the Apple TV. A command with only this name is answered `OK` at
  once, starts no connect and ends no run of another command.
- The app icons and the stored image files are not changed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-artwork`: new requirement "The command that forgets the images seen before". Two open
  changes also change `media-artwork` (`channel-change-drops-the-short-item-image` and
  `same-title-after-a-channel-key-is-a-new-item`). This change only adds a requirement and
  modifies none of theirs. Its requirement names the item keys that channels share, a rule of
  `same-title-after-a-channel-key-is-a-new-item`: archive this change after that one.
- `media-player`: modified requirement "Simple commands" (the list gets `CLEAR_IMAGE_CACHE` as
  its last entry).
- `remote-entity`: modified requirements "Features and simple commands of the remote entity" and
  "The media player command names of the remote entity": 23 simple commands of the media player
  follow the 21 media player command names.
- `command-execution`: modified requirements "A command starts a connect", "A new command
  ends long remote runs" and "A command wakes the Apple TV first": each names the exception for
  `CLEAR_IMAGE_CACHE`.

## Impact

- Integration API messages: `entity_command` for the media player and the remote entity
  (`CLEAR_IMAGE_CACHE` as a simple command and as a name in `send_cmd` and `send_cmd_sequence`),
  the entity definitions (`simple_commands`), and `entity_change` with `media_image_url`. A
  Remote that has the entities keeps its old command lists until the entities are added again
  (README.md, Update).
- Apple TV protocols: none for the command itself. The image of the current item is asked for
  again with the MRP now playing artwork request, as for a new item.
- No tvOS version dependency.
- Code: `src/entities/media_player.rs`, `src/entities/remote.rs` (test), `src/device/commands.rs`,
  `src/device/actor/run.rs`, `src/device/actor/artwork.rs`, `tools/remote-sim/src/checks.rs`.
  Docs: `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`.
- No work needed in ratv or in the library.
- No new dependencies.
