# Design

## Context

Current State Analysis, measured at commit `8fcc8ef` (`main`). See proposal.md - Why for the
motivation.

The images seen before:

- `src/device/state.rs` (3016 lines). `ItemArtwork` (`:1230`) keeps the newest image per item
  key, at most 32 keys (`KEEP`, `:1233`); a key that channels share has no image (`mark_shared`,
  `:1244`). `Snapshot::shared_title` (`:294`) says that the current item started as an item with
  a shared key. `Snapshot::item_artwork` (`:747`) gives the image that belongs to the current
  item; `Snapshot::clear_artwork` (`:1039`) forgets the last image and its hold.
- `src/device/actor/mod.rs:373`: each device actor has one `ItemArtwork` (`item_art`), in memory
  only. No code outside the tests empties it: the list ends only with the actor.
- `src/device/actor/artwork.rs` (1693 lines). `artwork_loaded` remembers each loaded image
  (`:509`). `show_cached` (`:454`) shows the image seen before for the item key, as the image of
  the current item. `update_artwork` (`:101`) starts the fetch or the load for an item. A fetch
  that finds no image keeps an image of the current item (`:360`), so a wrong image that was
  shown from the list stays for the whole item.
- `Snapshot::disconnected` (`src/device/state.rs:943`) keeps the media values and the image when
  the connection closes.

Commands:

- `src/entities/media_player.rs:35-60`: `SimpleCommand` has 22 names; `simple_command`
  (`:697-721`) maps each to an `Action` (`:452`). The remote entity lists the same names after
  its 21 media player command names (`src/entities/remote.rs:60-67`), so one new variant adds
  the name to both entities. `HoldKind::of` (`src/entities/remote.rs:202`) gives `Once` for an
  action without its own arm.
- `src/device/commands.rs:105`: `Planner::plan` turns each `Action` into at least one `Call`.
  0 actions have no call. `Action::needs_power` (`src/entities/media_player.rs:502`) is true for
  all actions but `On`, `Off` and `Toggle`: the plan turns the Apple TV on first.
- `src/device/actor/run.rs`: `AppleTvActor::command` (`:93`) calls `queue_command` (`:103`),
  which checks the command, starts a connect when there is none (`connect_for_command`, `:556`)
  and starts the run (`start_run`, `:573`). `start_run` answers `Apple TV is not connected`
  without a connection and without a running connect, and stops the long runs (`:597`). The
  calls run later in a task that has the handle of the Apple TV and not the actor.
- `tools/remote-sim/src/checks.rs:66`: `SIMPLE_COMMANDS` has the 22 names and is compared with
  the definition of the media player.

## Goals / Non-Goals

**Goals:**

- A user can make the driver forget a wrong image seen before, without a restart.
- The command works while the Apple TV is not connected, and connects nothing.

**Non-Goals:**

- The artwork store of the library and its files: the same artwork id still gives the kept
  image.
- The app icons.
- The image of the item before that shows under a hold (while the image of the item loads, or
  after a short item). It is not an image seen before for the item; the rules of `media-artwork`
  end it.
- A new sim check.

## Decisions

### 1. One new simple command and one new action

`SimpleCommand::ClearImageCache`, last in the list, maps to `Action::ClearImageCache`. Both
entities share the list. `Action::needs_power` is false for it, so a sequence with the name
does not turn the Apple TV on for it. A held `CLEAR_IMAGE_CACHE` runs once (`HoldKind::Once`).

### 2. The actor runs the action when the command comes

`AppleTvActor::command` takes the action out of the list of the command. If it was there, it
calls `clear_image_cache` at once, one time. The rest of the list runs as without the name, also
its delays. `Planner::plan` adds no call for the action.

- A command with only this action returns `OK` there: no check of the queue, no connect, no
  run, and no stop of the long runs. This is the case of a button on the Remote.
- A command with other actions too (a sequence) goes on as without the action. The images are
  forgotten when the command comes, not at the place of the name in the sequence, and also when
  the actor then refuses the rest (a full queue, shuffle or repeat that the app does not list,
  no connection). A sequence that the entity refuses before it reaches the actor (an unknown
  name, too many presses) forgets nothing.

Alternative, not taken: a `Call` for the action. The calls run in a task without the actor, so
the call would need a message back to the actor, and a command with only this name would wait
for a connect that it does not need.

Alternative, not taken: handle the action in `queue_command`. It returns the start values of a
run (`Start`), which a command without a run does not have. The action never comes as the begin
of a kept hold, so `command` is enough.

### 3. No connect

The command changes only memory of the driver, so a connect has no use (ADR 0007). The skip is
the early return of Decision 2; it needs no new state.

### 4. What is forgotten, and which image is dropped

`clear_image_cache` replaces the `ItemArtwork` of the actor with an empty one, and sets
`Snapshot::shared_title` to false. Without the second step, the next artwork update of the
current item would mark its key as shared again.

The image that shows is dropped when `Snapshot::item_artwork` is a `ShownArtwork::Image`: an
image of the artwork store that is bound to the current item. This is true for an image seen
before that `show_cached` showed, and for an image that was fetched or loaded for the item. The
driver does not keep which of the two it is, and the rule needs no new field. A
`ShownArtwork::Url` stays. An image of the item before under a hold stays (Non-Goals).

The drop is `Snapshot::clear_artwork`, then `update_artwork`, which is the artwork update of a
new item: a new `artwork_seq` (results of a fetch or load from before are not used), then the
load of the Companion image, or the fetch over MRP, or the wait for MRP. A fetch that finds no
image then shows none, because the list is empty.

Without a connection, `update_artwork` starts nothing. `clear_image_cache` then sets the fetch
state to `WaitsForMrp` when the item needs a fetch, so the artwork step of the next connect
(`artwork_connected`) starts the fetch. Without this, the same item would have no image after
the reconnect until its next artwork update.

Alternative, not taken: keep the image on the Remote until the new fetch ends. A fetch that
finds no image would then need a new rule to tell this image from an image of the item.

### Bounds

None new: no queue, timer, cache or retry is added. `ItemArtwork` keeps at most 32 keys as
before.

## Risks / Trade-offs

- [The image of the current item goes away until the fetch has it again; the icon of the app
  can show for a moment] → Accepted: the command is a rare action of the user.
- [The Apple TV gives an image for the item, and the store has a kept image for its artwork id]
  → The same image shows again. The command does not clear the store (Non-Goals).
- [Not connected, the item has image data from Companion and no artwork id, and the same item
  still plays after the reconnect] → The image comes back only with the next artwork update of
  the item. Not checked whether this case occurs on a device.
- [A fetch or a load runs for an item without an image when the command comes] → Its result is
  used and remembered: it is the image that the Apple TV gives now.
- [The actor refuses the rest of a sequence with the name] → The images are forgotten anyway
  (Decision 2). A sequence that the entity refuses forgets nothing.

No Failure Mode Analysis: the change does not touch the connect, pairing, standby, the actor
lifecycle, voice audio or files of the driver. The command starts no task and no timer.

## Migration Plan

- Verification: the unit tests named in tasks.md, default features. No remote-sim step: the sim
  only compares the list of simple commands. The owner checks the command on the Remote
  (tasks.md 3.4).
- Nothing to migrate: the images seen before are kept in memory only. A Remote that already has
  the entities shows `CLEAR_IMAGE_CACHE` after the entities are added again.

The physical Remote with a build of this change, 2026-12-28: the owner sent
`CLEAR_IMAGE_CACHE` from the Remote and reports that the check of tasks.md 3.4 passed. The
exported log of the Remote has the line `CLEAR_IMAGE_CACHE: images seen before forgotten`.

## Open Questions

- ADR 0016 says that the driver clears a value only on a signal of the Apple TV. This command
  drops an image on a request of the user and asks the Apple TV for it again (adr.md, Notes).
  Decided: no new ADR. The dropped image is one that the driver kept or brought back itself.
