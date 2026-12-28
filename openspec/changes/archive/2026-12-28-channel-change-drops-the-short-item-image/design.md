# Design

## Context

Current State Analysis, measured at commit `ea0fbab` (`main`). See proposal.md - Why for the
motivation. The Remote log of the case shows, in this order: a program with an image seen before
plays again and gets a second image from Companion; 1.2 s later a channel down key; the next
program, with no image, keeps and remembers the image of the program before; on later visits the
first program shows the icon of the app and the second shows the image of the first.

- `src/device/state.rs` (2759 lines).
  - `ItemArtwork` (`:1147`): at most 32 keys, each with `Option<Artwork>`. `remember` (`:1152`)
    turns a key that gets a second, different image into a key with no image. It stays so until the
    key leaves the list.
  - `Snapshot::keep_artwork` (`:1029`): true when the last image belongs to the item before and
    that item lasted less than 2 s.
  - The item changes at `:359-364` (MRP) and `:511-515` (Companion) set `prev_item_lasted` and
    `item_started`.
- `src/device/actor/artwork.rs` (1602 lines). `artwork_fetched`, arm for no image after a short
  item (`:354-367`): it sets the hold `ShortItem` and remembers the shown image for the item when
  the key has no image (`:361-365`).
- `src/device/actor/run.rs` (4995 lines). `AppleTvActor::plan` (`:28`) builds the calls of a
  command while the Apple TV is connected, and keeps the seek state of the plan. Channel up and
  channel down are planned as `Press(Key::PageUp)` and `Press(Key::PageDown)`
  (`src/entities/media_player.rs:662-663`).
- `openspec/specs/media-artwork/spec.md`: "An image seen before for the item" (`:84`), "A fetch
  that finds no image" (`:106`), "An item that waits for MRP" (`:152`).

## Goals / Non-Goals

**Goals:**

- A wrong image from a fast channel change does not stay for later visits.
- A program that gets a new image keeps an image seen before.
- A channel change with the Remote does not carry the image of the channel before.

**Non-Goals:**

- A channel change that the driver does not send (Siri Remote, the menu of the app): the driver
  has no signal for it. The 2 s rule applies there, for that one play of the item.
- A second fetch some time after a fetch that found no image. The log shows that an app can give a
  program an artwork id minutes after its start. If a later fetch finds an image before the Apple
  TV reports it is not known and needs a probe on a real Apple TV first (ADR 0019).
- A title that many programs share (for example "No program information") can show the image of
  the last program with that title. Owner decision: an image seen before is worth more than this
  case.

## Decisions

- **The newest image wins.** `ItemArtwork` keeps `Artwork`, not `Option<Artwork>`; `remember`
  replaces the image of a known key and moves the key to the newest place. Owner decision. This
  replaces the rule that a key with more than one image keeps none. Alternative: keep the old rule
  (a program that gets its image and later the channel logo shows the icon of the app).
- **The image of the short item before is not remembered.** It is a guess. A remembered guess
  shows on each later play, also after a long item before. Owner decision. This replaces the rule
  of the change `waiting-item-keeps-short-item-image` that remembers it for a key without an
  image. Alternative: remember it only when no channel key was sent (a channel change that the
  driver does not see would still stay wrong).
- **A channel key from the driver tells a channel change.** `Snapshot::channel_keys_sent` counts
  the keys and stores the time of the last one. Each item change uses one counted key and stores
  if it did; `keep_artwork` is false then. So after one key, the first new item gets no image of
  the item before, and the item after that one (the program after a short logo item) can keep the
  logo. Two fast keys cover two item changes. Owner decision. Alternatives: no 2 s rule at all (a
  program after a short logo item would show the icon of the app on its first play); compare the
  time of the key with the start of the item before (two fast keys cover one item change only,
  and a new artwork id of the same item moves that start).
- **`plan` counts the keys.** `AppleTvActor::plan` already changes state for a plan that succeeds
  (the seek state), and it sees the keys of a repeat and of a sequence. The keys are counted when
  the run is planned, not when it ends: the Apple TV can report the new item before the run ends.
  Alternative: a field of `Expect` that `run_command` reads (`run_command` is at the line limit of
  clippy).

## Risks / Trade-offs

- [A channel key that changes nothing, for example in an app without channels] → An item change
  in the next 10 s uses the key: a new item without an image keeps no image of a short item
  before; the image seen before or the icon of the app shows. After 10 s the key is not counted.
- [A planned key that is not sent, for example the connection closes] → Same effect as above.
- [A command that is sent again after a new connection is planned twice] → Its channel keys are
  counted twice. Same effect as above.
- [A sequence or repeat with delays sends a key more than 10 s after the plan] → That key is not
  counted; the 2 s rule applies to its item change.
- [An app that reports more than one item change for one key, with fast keys] → A program after
  a short logo item can use the second key and show the image seen before or the icon of the app,
  not the logo.

Bounds: a channel key is counted for 10 s after the last plan with a channel key; then the count
is 0. The count is at most 255; more keys are not counted. `ItemArtwork` keeps at most 32 keys.

## Migration Plan

- Verification: the unit tests named in tasks.md, default features. No remote-sim test (see
  tasks.md 3.3); the owner checks the case on the Remote with a live TV app.
- Nothing to migrate: the images seen before are kept in memory only.

The physical Remote with a build of this change, 2026-12-28, a live TV app: 14 presses of
channel up in 47 s, 2 to 4 s apart. From the exported log of the Remote:

- Each item for which the app gave no image showed the icon of the app. No item showed the
  image of another channel.
- Two presses were 2.2 s apart. The item between them lasted 0.8 s, and the item after it
  showed the icon of the app: each item change used one counted key.
- One channel sent an item with an image and, 1 s later and without a key, the item with its
  name and no image. That item kept the image, by the rule for a short item.
- The owner saw no wrong image on the Remote.

## Open Questions

None.
