# Tasks

## 1. A new item for the same title

- [x] 1.1 In `src/device/state.rs`, add `Snapshot::channel_restart` and the field `shared_title`; the MRP copy starts a new item when `channel_restart` is true, and both item changes set `shared_title`
- [x] 1.2 Unit test `same_title_after_a_channel_key_is_a_new_item` (state): a jump without a key, a key without a jump, a key with a jump, a new title after a key, a short pause before the same position, an update without a position before the next channel, an old key, a value without a position, a Companion value (fails without 1.1)
- [x] 1.3 In `src/device/actor/playing.rs`, log the position at debug level for each now playing value while a channel key is counted

## 2. A shared item key (needs phase 1)

- [x] 2.1 In `src/device/state.rs`, `ItemArtwork` keeps `None` for a shared key: add `mark_shared`, which makes the entry the newest also for a key that was marked before; `remember` keeps a shared key as it is
- [x] 2.2 In `src/device/actor/artwork.rs`, `update_artwork` marks the item key as shared when `shared_title` is set, and logs it once at debug level
- [x] 2.3 Unit tests: `item_artwork` with a shared key (state), `shared_title_forgets_the_image_seen_before` (artwork; fails without 2.1 and 2.2)

## 3. Records

- [x] 3.1 Add a `CHANGELOG.md` entry under Fixed
- [ ] 3.2 Run `openspec validate --changes --strict`; archive after `channel-change-drops-the-short-item-image`, which this delta builds on
- [ ] 3.3 Sim runs with `--only channel_fields`: in an app without channels, for example the Music app, channel up and channel down do not restart the position; in a live TV app, the driver log has the line `channels share this title` only after a change between two channels with the same title, never after a change to another title
- [ ] 3.4 The owner checks on the Remote with a live TV app: channels with the same title show the icon of the app after one change between two of them
