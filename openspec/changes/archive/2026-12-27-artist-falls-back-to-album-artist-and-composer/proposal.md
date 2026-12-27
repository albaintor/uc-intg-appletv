# Proposal

## Why

The media player of the Remote has places for a title, an artist and an album only. An app on the
Apple TV may send no artist but an album artist or a composer. The artist place on the Remote
then stays empty, although the Apple TV names who made the item.

Not every app can be tested. The owner decided on 2026-12-27 to use a fallback for a field where
it makes sense, that the fallback depends on the media type, and that it only fills an artist
place that would be empty.

## What Changes

- An item that is not a video (audio, or a media type that is unknown or not sent) with no
  artist and no series name shows the first value that is set and not empty of: the album artist,
  the composer.
- Every other item shows what it shows today: the artist, or else the series name. The series
  name wins over the album artist and the composer for every media type.
- A video never shows an album artist or a composer: they are not the artist of a TV episode or
  a movie.
- No other field gets a fallback. A radio station is not an artist. The description, the album
  year, the track number, the director and the other fields that the driver does not show have no
  place on the media player.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-player`: ADDED "The album artist or the composer fills an empty artist place". The
  requirement "Media text attributes while the Apple TV is awake" (the series name
  of a TV episode) does not change.

## Impact

- Integration API messages: `entity_change` of the media player, attribute `media_artist`. No
  new message or attribute.
- Apple TV protocol messages: none new. The album artist and the composer are in the MRP content
  item metadata, which ratv already reads into its now playing value. Companion has no artist,
  album artist or composer.
- tvOS versions: none.
- No work in `ucr-integration` or `ratv`. No new dependency.
- Code: `src/device/state.rs` (the now playing copy of the snapshot).
- `CHANGELOG.md`: one line.
- Not proven on a device: no test device showed an item with an album artist or a composer and
  no artist. The fallback is a small safe fix as ADR 0019 allows (design.md, Decisions, 3).
