# Tasks

## 1. The image seen before for an item

- [x] 1.1 In `src/device/state.rs`, `ItemArtwork` keeps one image per item key and `remember` replaces the image of a known key; update the docs
- [x] 1.2 Change the test `item_artwork` in `src/device/state.rs`: a second, different image for a key replaces the first (fails without 1.1); `loaded_image_is_shown_and_remembered` in `src/device/actor/artwork.rs` expects an image seen before

## 2. The image of the item before (needs phase 1 for the tests in `artwork.rs`)

- [x] 2.1 In `src/device/actor/artwork.rs`, `artwork_fetched` does not remember the image of the short item before for the item
- [x] 2.2 In `src/device/state.rs`, add `Snapshot::channel_keys_sent` and the fields it needs; each of the two item changes uses one counted key of the last 10 s and stores if it did; `keep_artwork` is false then
- [x] 2.3 In `src/device/actor/run.rs`, `AppleTvActor::plan` calls `Snapshot::channel_keys_sent` with the number of planned calls that press or hold Page Up or Page Down
- [x] 2.4 Unit tests: `channel_key_ends_the_short_item_rule` (state), `plan_counts_the_channel_keys` and `channel_keys_are_found` (run), `no_image_after_a_short_item_keeps_its_image` remembers nothing, and `no_image_after_a_channel_key_drops_the_image_of_the_short_item`: the next item shows and remembers no image of the short item before (artwork; they fail without 2.1 to 2.3)

## 3. Records

- [x] 3.1 Add a `CHANGELOG.md` entry under Fixed
- [x] 3.2 Run `openspec validate --changes --strict`; the archive merges the `media-artwork` delta into `openspec/specs/`
- [x] 3.3 No remote-sim test: the case needs a live TV app and channel changes within 2 s. The owner checks it on the Remote with a live TV app: fast channel changes, then each channel shows its own image or the icon of the app
