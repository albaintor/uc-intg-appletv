# Design

## Context

Current State Analysis, measured at commit `5e437d6` (`main`). See proposal.md - Why for the
motivation. Library lines are from `ucr-integration` at `e04c7f8`, ratv lines from `055ef42`.

The entity:

- `FEATURES` (`src/entities/media_player.rs:65`) lists the 35 features, the volume features last.
  `entity` (`:109`) builds the media player from the configuration and the press-and-hold
  switch; it takes no state of the Apple TV.
- `change` (`:209`) sends `volume` and `muted` when they are known (`:220`). It leaves `muted`
  out under the Mute key rule. It does not change with this change.

Who builds the definition:

- `add_entities` (`src/driver/manager.rs:852`) adds the media player once per device, with all
  features. It also makes the `ReleaseGate` of the device, which `Entities` keeps
  (`Entities::gate`), and gives a clone to each command handler. Its callers are `Manager::add`
  (`:637`) and the link test helper `handled_device` (`src/driver/link.rs:948`). `redefine`
  (`src/driver/manager.rs:921`) builds all entities of a device again after a rename; it is
  called at `:602` (a setup) and at `:827` (a name found on the network).
- A restart after a panic (ADR 0008) makes a new actor and a new link and keeps the entities
  (`run_device`, `:683`). A setup of a device without an actor starts a new one first
  (`start_again`, `:595`; `restart` sets `run`, `:782`), and then calls `redefine` (`:602`).
  `config_changed` (`:799`-`:803`) needs `run`. So each call of `redefine` comes while the device
  has an actor.
- `MakeActor` (`src/driver/manager.rs:82`-`:83`) has no `Send` bound; the actor, the link and the
  manager run as local tasks. `Entities` (`src/driver/link.rs:55`) goes into a `tokio::spawn` in
  the link tests (`:485`-`:500`), so it must stay `Send`. Its `ReleaseGate` is an `Arc` of a
  `Mutex`, so it does not change this. The manager keeps each device in `Device`
  (`src/driver/manager.rs:216`).
- The link (`src/driver/link.rs`) gets the `DeviceEvent`s (`src/device/mod.rs:76`) of the actor
  and gives the changes to the library (`event`, `:272`). It has no configuration of the device.
  An error of a library call ends the link loop without a panic (`:190`-`:193`: the device was
  removed, or the driver stopped). The module docs (`:1`-`:25`) list each `DeviceEvent`.
- The actor sets a new configuration in `set_config` (`src/device/actor/mod.rs:544`), which sets
  the new name (`:551`). It is called by `update_config` (`:950`, `:960`) for a setup, and by the
  actor itself for a name found on the network (`src/device/actor/connect.rs:141`, `:858`),
  before the manager renames the entities at `src/driver/manager.rs:827`. The actor sends the
  changes of each update in a row from `emit` (`src/device/actor/mod.rs:480`), and sends nothing
  when no group is dirty (`:495`-`:497`).
- `EntityHandle::redefine` (library, `entity/handle.rs:357`-`:371`) keeps the attributes and the
  subscriptions, tells Remotes that support it, and sends nothing for a definition that is equal
  to the one the entity has.

What the Apple TV reports:

- `Snapshot::update_volume` (`src/device/state.rs:854`) copies `available` and sets the Mute key
  rule from the capabilities. It does not keep the capabilities. ratv keeps them in
  `Volume::capabilities` (`crates/ratv-mrp/src/volume.rs:27`); its level is `None` without
  `ABSOLUTE` (`:229`-`:231`).
- At the close of MRP, `clear_protocol_state` (`src/device/actor/connect.rs:512`, MRP arm
  `:514`-`:525`) sets the volume state to `Volume::default()`: `available` and the capabilities
  become unknown.
- `Snapshot::commands` (`src/device/state.rs:266`) is the command list of the item. It is cleared
  at each new item (`clear_item_fields`, `:630`, called at `:539`) and set from the now playing
  state (`:455`-`:457`); a change of the list alone sets no dirty group. A new item from
  Companion has no commands until MRP sends them (test at `:1381`). So an empty list can mean
  "nothing plays" or "not known yet".
- ratv `listed` (`crates/ratv-mrp/src/player.rs:528`-`:530`) gives `None` for an empty list, and
  ratv then sends shuffle and repeat. ratv has a flag for a known now playing state
  (`AppleTv::now_playing_known`, `crates/ratv/src/apple_tv.rs:846`), on its own `watch`
  (`crates/ratv/src/now_playing.rs:500`-`:503`). The now playing value is sent only when it
  changes (`:585`-`:599`), so the flag can turn true without an update that the actor sees.
- The snapshot fields that the rule reads change only in `Snapshot::update_volume`,
  `Snapshot::update_now_playing` and `Snapshot::update_companion_now_playing`. The last one only
  clears the command list, at a new item (`clear_item_fields`), so it keeps the features. The
  Home Screen clear (`clear_for_home`, `src/device/actor/playing.rs:466`, called at `:231` and
  `:451`) calls `update_now_playing` with an empty value (`:473`): it only clears the list too.
  The callers in the actor (`src/device/actor/mod.rs:796`, `:799`,
  `src/device/actor/playing.rs:305`, `:339`, `:341`, `:473`, `:520`, `:529`,
  `src/device/actor/connect.rs:297`, `:370`, `:377`, `:412`-`:413`, `:428`, `:499`, `:524`,
  `:907`, `:914`) return their dirty value to a call of `emit`; task 2.2 checks each one.
- The media player state (`state`, `src/entities/media_player.rs:127`) is `STANDBY` while the
  Apple TV is awake and nothing plays.

Test build `95fbd4a` (branch `test/runtime-features`, not reviewed, never merged) showed the
approach on a Remote 3. Its gaps: a new actor starts with all features; the features fall back at
each connect without MRP; a rename can show the old name until the next change.

## Goals / Non-Goals

**Goals:**

- The rules of ADR 0035. A definition is sent only when a feature changes, at a rename and at
  the start of an actor.
- No change of the features while a value is not known.
- The name and the features in each definition are the current ones, also after a rename and a
  restart.

**Non-Goals:**

- The voice assistant entity (living spec `siri-voice`).
- A hold against quick changes of `shuffle` and `repeat` (ADR 0035, ADR 0019).
- A fix of the Remote UI that does not redraw an open screen.

## Decisions

### Decision 1: One value type for the shown features

`MediaFeatures` in `src/entities/media_player.rs` is a small `Copy` type with five switches:
`slider` (`volume`), `keys` (`volume_up_down`, `mute_toggle`), `mute` (`mute`, `unmute`),
`shuffle`, `repeat`. `MediaFeatures::ALL` has all of them on. `entity` takes it and filters
`FEATURES`; the order stays.

Alternative: a list of `MediaPlayerFeature`. Rejected: a compare would allocate.

### Decision 2: The actor computes the features and keeps the unknown parts

The actor has `shown: MediaFeatures`, the features of the definition that the entity has. A pure
function `MediaFeatures::next(shown, s)` returns the new value. It reads only the snapshot: no
flag of ratv and no state of the actor, so each of its inputs changes in a snapshot update.

- Volume part: changes only while `available` is known. `available` false: all three volume
  switches off. `available` true: `keys` on; `slider` and `mute` from the capabilities, each only
  when the capabilities are known (else the switch keeps). The volume values come only from MRP,
  and they become unknown when MRP closes (`clear_protocol_state`), so no MRP check is needed.
  After a full close of the connection (`close_for`, `src/device/actor/mod.rs:584`) the volume
  values stay as they were, but no update can come until a new handle: the volume channel is
  dropped (`:592`). A connect without MRP clears them (`src/device/actor/connect.rs:297`).
- `shuffle` and `repeat`: change only with a non-empty command list. `shuffle` is on when the
  list has `ChangeShuffleMode`, `repeat` is on when it has `ChangeRepeatMode`. An empty list keeps
  both: it can mean that nothing plays, that a new item from Companion has no list yet, or that
  MRP has closed. The code does not call ratv `listed`.

For this, `Snapshot` keeps the volume capabilities of the last update (`update_volume`).

`emit` runs the check at its top, before its early return on no dirty group, at every call. So a
change of an input that sets no dirty group, for example a new command list alone, is still
checked. The check compares two `Copy` values and does not allocate. `emit` also writes `shown`
to the cell at each call (Decision 3).

When the result differs from `shown`, the actor sets `shown` and sends
`DeviceEvent::MediaPlayer(Box<Entity<MediaPlayer>>)`, built with the current configuration, before
the changes of that update. It logs one info line with the five switches. Each definition that the
actor builds, also at its start and at a rename, is
`media_player::entity(&self.cfg, self.ctx.press_and_hold, shown)`, so `press_and_hold` stays the
last feature while the switch is on (ADR 0030).

Alternative: compute in the link. Rejected: the link has no configuration and no state.
Alternative: list `shuffle` and `repeat` on an empty list while nothing plays, with
`AppleTv::now_playing_known` and an MRP check as more inputs. Rejected by the maintainer on
2026-12-29: the actor can wait for the flag only one time at a connect and sees no later change
of it, and the MRP check lags behind the close of MRP, so the features could stay wrong.
Alternative: run the check only when a dirty group is set, with new groups for the inputs that
have none. Rejected: each new input needs its own trigger, and a missed trigger keeps wrong
features without any error.

### Decision 3: The actor is the only sender while it runs, and sends at each start

The features live in one shared cell per device, `Rc<Cell<MediaFeatures>>`, made in
`add_entities` with `MediaFeatures::ALL` and kept in the manager's `Device`, not in `Entities`
(which must stay `Send`). `ActorStart` takes a clone; it has no `Send` bound (`MakeActor`). All
tasks run on one thread (ADR 0003). The actor reads the cell at its start as `shown`, and writes
`shown` to it at each `emit`. The manager never reads it.

- Each new actor sends its media player definition one time at its start, with its configuration
  and `shown`. The library drops it when it is equal. So a restart after a panic, a setup that
  starts a device again, and a cell that differs from the entity (a definition lost in the queue
  of a link that ended) all end with the right name and features.
- `set_config` sends the definition when the name changes. It covers the setup (`update_config`)
  and the name found on the network (`connect.rs:141`, `:858`).
- The manager's `redefine` always leaves out the media player: each of its calls comes while the
  device has an actor (Context). A `debug_assert!` on `run` at the call keeps it so.

Alternatives: the test build's reset to all features at a rename (rejected: shows features that
do not work, and can send the old name); a field in the manager only (rejected: the actor and
the manager would race at a rename); the cell in `Entities` (rejected: `Rc` is not `Send`, and the
link does not need it).

### Decision 4: The link only passes the definition on

`DeviceLink::event` gives `DeviceEvent::MediaPlayer` to `entities.media_player.redefine`. An error
ends the link loop as for the other library calls: the device was removed or the driver stopped.
A list with fewer features cannot give `InvalidEntity`: the library checks only the options of a
media player. The library drops an equal definition. A definition is not a state change: it does
not end the `CONNECTED_HOLD` wait of the link (`Hold::Waiting` stays).

## Risks / Trade-offs

Failure Mode Analysis (actor lifecycle, connect and reconnect):

- [A connect without MRP shows features of an unknown state] → without MRP the volume values are
  unknown and the command list is empty, so all features keep.
- [MRP closes and opens again: the values are unknown for a moment] → unknown values and an empty
  list keep the last features.
- [A new item from Companion has an empty command list] → an empty list keeps `shuffle` and
  `repeat`.
- [A panic of the actor loses `shown`] → the cell keeps it; the new actor reads it and sends it
  at its start.
- [A definition is lost in the queue when the actor or the link panics] → the new actor sends the
  features of the cell at its start.
- [After a panic, the old actor handles its queued messages before `Stop` and writes the cell
  after the new actor read it] → the new actor writes its `shown` to the cell at its next `emit`,
  so the cell differs for a short time only.
- [An input changes and sets no dirty group] → `emit` runs the check at every call (Decision 2).
- [The Apple TV reports `available` true and never sends its capabilities] → `volume`, `mute`
  and `unmute` keep their last value, and stay hidden after an earlier `available` false. ratv
  asks for the capabilities; not checked that each tvOS answers. Accepted until a device shows
  it (ADR 0019).
- [Nothing plays after a station: `shuffle` and `repeat` stay hidden until an item with a command
  list plays] → accepted (ADR 0035): while nothing plays the driver refuses them anyway and logs
  `Nothing is playing: shuffle is not available`.
- [A found name that the manager then drops (`learned.check()` fails,
  `src/driver/manager.rs:818`-`:821`)] → the media player has the new name, the other entities the
  old one. Accepted: names are cleaned to one line of at most 255 characters, so the check
  rarely fails.
- [A rename races with a feature change] → only the actor sends the media player definition
  while it runs, and it sends at each rename.
- [The link gets an error from `redefine`] → the link loop ends as for every library error: the
  device was removed or the driver stopped. A smaller feature list cannot be refused.
- [An item plays and its app never sends a command list] → `shuffle` and `repeat` keep their last
  value, also when they are hidden and ratv would send the commands. Accepted until a device
  shows such an app (ADR 0019).
- [Sleep and wake with MRP open: `available` can change] → a new definition at a sleep or a
  wake; an empty list at a sleep keeps `shuffle` and `repeat`. Not seen on a device; the device
  step logs the features across one sleep and one wake.
- [Quick changes of `shuffle` and `repeat` from one item to the next] → each change is one
  definition; the remote-sim step counts them. A hold comes only with device data (ADR 0019).
- [An open screen on the Remote does not redraw] → Remote UI fault; a report to Unfolded Circle
  is drafted.

Bounds: no new queue, timer or cache. The events go through the existing unbounded event channel
of the actor; at most one definition per update.

Allocations: one entity build per change of the features, per rename and per actor start, not per
update. The check at each `emit` compares two `Copy` values and writes a `Cell`; an `emit`
without a feature change gets an allocation test.

## Migration Plan

- No change of `config.json`, backups, entity ids or simple command names.
- A Remote that does not support the new definition event sees the new features when it reads the
  entities again (library behavior).
- Verification target: unit tests of the rules and of the rename and restart paths; remote-sim
  against a real Apple TV with the default cargo features of the driver, a new step that compares
  the feature list with what the Apple TV reports; last a short step on the Remote (the slider is
  gone under HDMI-CEC, shuffle and repeat follow a station), with the maintainer's approval.

## Open Questions

None. The maintainer decided on 2026-12-29: `mute` and `unmute` follow `MUTE`; no slider under
HDMI-CEC also with a speaker group; an empty command list keeps `shuffle` and `repeat`; change
AC3785 (`the-wake-press-follows-the-standby-end`) went to `main` first (commit `3830b34`, archived
in `5e437d6`), and this plan is measured on it.
