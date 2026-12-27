# Design

## Context

Current State Analysis, measured at commit `fabf569`. See proposal.md - Why for the motivation.

The driver:

- `src/device/state.rs:234` `Snapshot::artist` holds the artist of the item.
- `src/device/state.rs:336-363` `copy_now_playing` (the MRP path) is the only place that reads
  the artist of the ratv now playing value: `:340` compares it for the new item check (title,
  artist, album), `:363` copies it.
- `src/device/state.rs:485-590` `copy_companion_now_playing` (the Companion path) copies no
  artist. A new title clears the artist (`clear_item_fields`, `:600`).
- `Snapshot::artist` is read by `item_key` (`:971-975`, the key of the image memory),
  `item_has_no_artwork` (`:980-991`), `has_item_key` (`:995-999`), a log line
  (`src/device/actor/playing.rs:382`) and `metadata` (`src/entities/media_player.rs:300-312`),
  which builds `media_artist` and uses the series name when the snapshot has no artist.
- `src/entities/media_player.rs:417-428` `media_type` shows how the driver reads the type: audio,
  a video with a series name or an episode number (TV show), another video, and no type for
  `UnknownMediaType` or `None`.
- The artist of an Up Next item (`src/device/browse.rs:79`, `src/entities/select.rs:342`) is a
  field of the ratv queue item, which has no album artist and no composer.
- The sensors show no artist. The driver reads `album_artist` and `composer` nowhere: 0 uses.
- `Snapshot::media_type` and `Snapshot::series_name` are copies of the ratv values
  (`src/device/state.rs:365`, `:370`).

ratv at `22809b4` (source read for this change):

- `crates/ratv-mrp/src/player.rs:149-151` the now playing value has `album_artist` and
  `composer`, from the content item metadata (`:1712-1713`).
- `:1566-1568` `text` turns an empty text into `None`, so the three fields and `series_name`
  (`:1722`) are never `Some("")` in a value from ratv. Tests of the driver set `Some("")`, so the
  driver rule skips an empty text too.
- `:1726` `media_type` is `None` when the Apple TV sends no type or a number that ratv does not
  know, and `Some(UnknownMediaType)` when it sends the type 0.
- `crates/ratv/src/now_playing.rs:332-343` a value made from Companion data has no artist, album
  artist or composer.

Device evidence (remote-sim step `now_playing_fields`, 2026-12-27, tvOS 27.3):

- Music app, album track: `album_artist`, `album_year`, `track_number` and `lyrics_available`
  were set. The artist was set too.
- Apple TV app, episode: `language_options_available`, `description` and `content_identifier`
  were set.
- A third-party live TV app: none of the 21 fields that the driver does not use was set.
- No device showed an item with an album artist or a composer and no artist.

## Goals / Non-Goals

Goals: the artist place of the Remote shows the album artist, or else the composer, when it
would be empty and the item is not a video. Every other item shows what it shows at `fabf569`.

Non-Goals: a fallback for another field; a new attribute; showing the album artist or the
composer next to the artist; a change of the Up Next items.

## Decisions

### 1. The album artist and the composer only fill an empty artist place

The owner decided on 2026-12-27: an album artist or a composer makes no sense as the artist of a
TV episode or a movie, and the series name wins for every media type. The artist place is filled
like this, where "set" means set and not empty:

| Item                             | Artist place, in order         |
| -------------------------------- | ------------------------------ |
| Video                            | artist, series name            |
| Not video, series name set       | artist, series name            |
| Not video, no series name        | artist, album artist, composer |

An item is not a video when its media type is audio, `UnknownMediaType` or `None`. The first two
rows are the behavior at `fabf569`. In code: a stand-in for the artist is allowed when the media
type is not video and the series name is not set. `metadata` does not change, so an item with a
series name and no artist shows the series name, as at `fabf569`. `radio_station` is not an
artist. `description`, `album_year`, `track_number`, `director` and the other fields that the
driver does not show have no place on the media player.

### 2. The rule is applied where the snapshot copies the value

`copy_now_playing` picks the value once, by reference, with the new function `item_artist`, and
uses it for the new item check and for the copy into `Snapshot::artist`. For an item that is
not a video and has no series name, the value is the first of `artist`, `album_artist` and
`composer` that is set and not empty. In every other case, and with none of the three, it is
`artist` as ratv gives it. Every reader of
`Snapshot::artist` then sees one value: `media_artist`, the key of the image memory and the
check for an item without metadata.

- This is the smallest place: the ratv value there has the media type, the series name and the
  three fields, and `metadata` needs no change. `metadata` uses the series name when the snapshot
  has no artist, which gives the series name of the first two rows of the table.
- No extra copy: an item with an artist costs a few `Option` checks more, and no allocation. An
  item without an artist copies one text, as an artist would.
- The new item check compares the same value that is stored. Comparing `np.artist` with the
  stored album artist would count every update of such an item as a new item.
- A video, an item with a series name and an item with an artist give the same snapshot as at
  `fabf569`. For an item that shows the album artist or the composer, a change of that value
  counts as a new item, as a change of the artist does.

Alternative: keep `album_artist` and `composer` in the snapshot and pick the value where
`media_artist` is built. Rejected: the Music app sends an album artist with each track, so each
new track would copy a text that is almost never shown, and the snapshot would hold two more
fields.

The Companion path needs no change: Companion has none of the three fields.

### 3. Not proven on a device

No test device showed an item with an album artist or a composer and no artist. ADR 0019 allows
a small fix that cannot make the result worse without data from a real device. This is one: the
result differs from `fabf569` only for an item that is not a video and has no artist and no
series name. For such an item `metadata` sent an empty artist. Only an empty artist place gets a
value; no value that showed at `fabf569` changes.

### Bounds

None.

## Risks / Trade-offs

- [An app sends a composer or an album artist that a user does not see as the artist] → The
  value shows only for an item that is not a video, and only when the app sends no artist and
  no series name.
- [The media type or the series name of an item comes in a later update than its album artist]
  → The artist that is shown changes, which counts as a new item. Not seen on a device. ratv
  reads the type, the series name and the three fields from the same content item metadata, but
  they do not always come in the same message: ratv merges partial updates.
- [An item has an album artist or a composer and no title, artist, album or series name] → It
  counts as an item with metadata (`has_item_key`, `item_has_no_artwork` in
  `src/device/state.rs`), so the driver tries to fetch its image. Not seen on a device.
- [ratv sets the series name to the title for an episode without a series name
  (`AdditionalMetadata::copy_to` in `crates/ratv-mrp/src/player.rs`)] → Such an item has a
  series name, so it gets no album artist and no composer, and shows what it showed before.

## Migration Plan

Verification target: unit tests of the snapshot (`src/device/state.rs`) and of the media player
(`src/entities/media_player.rs`), built with the default features. No remote-sim step and no
device run: no app with such an item is known. remote-sim does not compare `media_artist` with
the artist of the Apple TV, so no step changes. No stored data changes.

## Open Questions

None.
