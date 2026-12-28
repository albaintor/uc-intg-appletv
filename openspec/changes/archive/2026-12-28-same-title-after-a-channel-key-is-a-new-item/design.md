# Design

## Context

Current State Analysis, measured at commit `85e4ebf` (`main`). See proposal.md - Why for the
motivation. A sim run with `channel_fields` in a live TV app read 21 now playing values on 14
channels, 7 of them with the same title. No value had an artwork id, an image, a content
identifier, a subtitle or a series name. Between two channels with the same title, only the
elapsed time and its timestamp changed: the elapsed time started again at about 46 s.

- `src/device/state.rs` (2850 lines).
  - The MRP copy sets `item_changed` from title, artist and album only (`:362`). The same title on
    another channel is the same item: no new fetch, and the image seen before for the title shows.
  - The Companion copy sets `new_item` from the title only (`:518`).
  - `Snapshot::channel_keys_sent` (`:1052`) counts the channel keys that the driver plans;
    `use_channel_key` (`:1062`) uses one per item change, for 10 s after the last key.
  - `ItemArtwork` (`:1189`) keeps the newest image per item key, at most 32 keys; `remember`
    (`:1194`) replaces the image of a known key.
- `src/device/actor/artwork.rs` (1648 lines). `update_artwork` (`:98`) starts the fetch or the load
  for a new item; `show_cached` (`:442`) shows the image seen before for the item key.
- `openspec/specs/media-artwork/spec.md`: "An image seen before for the item" (`:84`). The change
  `channel-change-drops-the-short-item-image` is not archived yet: it modifies this requirement and
  adds the channel key count.

## Goals / Non-Goals

**Goals:**

- A channel whose program has the title of the channel before does not show the image of that
  channel.
- No app name and no title text in the code.

**Non-Goals:**

- A channel change that the driver does not send (Siri Remote, the menu of the app): the driver
  has no signal for it.
- The first visit of a channel with a shared title after a channel with another title: the title
  counts as shared only after one change between two channels with this title.
- The Companion copy: Companion values are used only until the first MRP value, and its item
  change clears the fields of the item, which a now playing value with the same title does not
  send again.
- A channel change after which the new position is less than 1 s away from the counted position
  of the channel before. The next change between such channels can still show it.

## Decisions

- **A position that started again after a channel key is a new item.** `Snapshot::channel_restart`
  is true when a channel key is counted and the position in the now playing value is more than 1 s
  away from the last position of the item, counted on at normal speed to the timestamp of the
  value. The MRP
  copy then runs its item change: a new item sequence, the use of the counted key, a new fetch.
  Alternatives: a field of the app that names the channel (the app gives none); any now playing
  value after a channel key (an app that ignores the key can still send values).
- **The item key counts as shared.** `Snapshot::shared_title` tells the actor that the item
  started this way. `update_artwork` then calls `ItemArtwork::mark_shared`: the entry of the key
  becomes `None`, `get` gives no image, and `remember` keeps the entry as it is. Each new change
  between channels with this key makes the entry the newest; it leaves the list when 32 newer
  keys came. Alternative: forget the image only (the next image for the title would show on all
  channels with this title again).
- **The position counts on at normal speed, and an update without a position keeps the last
  one.** Seen in sim runs with this rule: after some channel keys, the app sends a paused state
  for a few ms, and once it sent an update without a position before the position of the next
  channel. That update made the rule miss the change, because the item had no position to
  compare with. So `channel_restart` ignores the rate, and keeps the last position in
  `Snapshot::channel_base` when an update has none. The sim run that showed the miss had 6
  changes between channels with the same title: 5 started a new item, and the missed one had
  the update without a position. `channel_base` came after that run: a unit test covers it, no
  device run yet (tasks.md 3.3). A pause of the user that ends within 10 s after a channel key
  then also starts a new item (see Risks).
- **A debug line shows the position while a channel key is counted.** The actor logs
  `after a channel key: position <elapsed> at <timestamp>, rate <rate>, item <sequence>` for each
  now playing value then. It shows why the rule did or did not start a new item.
- **1 s as the limit.** A now playing value of the same playback is expected close to the
  counted position; how close was not measured. In the sim run, the 5 changes between channels
  with the same title were 1.8 s to 8.5 s away from it.

## Risks / Trade-offs

- [Within 10 s after a channel key that changed nothing: a seek, a pause that ends, playback at
  another speed, or a paused item for which the app sends its position again with a newer
  timestamp] → In a sim run with a paused song in the Music app, 5 channel keys changed no value.
  The item counts as new and its title as shared: the image is fetched again, and no image seen
  before is used for this title. The image that the app gives still shows.
- [Two programs with the same title that are one program, for example the same channel in SD and
  HD] → The title counts as shared: the icon of the app shows where the app gives no image.
- [An app that restarts the position for a channel key without a channel change] → Not seen in
  the sim run. Same effect as the first risk.
- [More keys are counted than the app changes channels, for example at the last channel, and
  the position jumps in the next 10 s, for example after a stall] → Same effect as the first
  risk.
- [After a channel key, the app sends a value with the title of the channel before and a
  position that started again, then the title of the new channel] → The title of the channel
  before would count as shared and the key would be used before the new title. Not known if an
  app does this: tasks.md 3.3 checks it in the driver log of a sim run.
- [The first MRP value after Companion values has a position more than 1 s away, within 10 s of
  a channel key] → Same effect as the first risk. Not checked which clock the Companion value
  uses.
- [Both channels give the same artwork id] → The image of the item before is the image of the
  new item, and the title counts as shared at the next image update. Not seen in the sim run.

Bounds: none new. The limit of 1 s is a constant. `ItemArtwork` keeps at most 32 keys, shared
keys included.

## Migration Plan

- Verification: the unit tests named in tasks.md, default features. A sim run with
  `channel_fields` in an app without channels shows that a channel key does not restart the
  position there (tasks.md 3.3). The owner checks the case on the Remote with a live TV app.
- Nothing to migrate: the images seen before are kept in memory only.

Device runs, 2026-12-28:

- Sim run with `channel_fields` in the Music app, a paused song: 5 channel keys changed no
  value.
- Sim run with `channel_fields` in a live TV app, before `channel_base` was added: 6 changes
  between channels with the same title, 5 of them started a new item. The missed one sent an
  update without a position first. The driver log had the line `channels share this title`
  once, after the first of these changes, and not after a change to another title.
- The physical Remote with a build of this change, a live TV app, 14 presses of channel up.
  From the exported log of the Remote: the line `channels share this title` came once, after
  the first change between two channels with the same title, and not after a change to another
  title. Each later item with that title was a new item, also the one whose channel sent an
  update without a position first. Each of them showed the icon of the app; one came with an
  image of the app and showed that image. The owner saw no image of another channel.

## Open Questions

None.
