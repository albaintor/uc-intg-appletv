# Tasks

Rules for all phases: run no cargo command while code is still edited. Make no new target folder.
Phase 1 has no dependency and compiles alone; `MediaFeatures::next` and the new `Snapshot` field
have no caller outside tests until task 2.2, so clippy with `-D warnings` runs after phase 2. Do
not add `allow(dead_code)` for them. Phase 2 depends on 1. Phase 3 (docs) shares no
file with 1 and 2 and can run next to them. Phase 4 depends on 1, 2 and 3. Phase 5 needs an Apple
TV and comes last.

## 1. Feature rules

- [x] 1.1 `src/device/state.rs`: `Snapshot` keeps the volume capabilities of the last volume
  update
- [x] 1.2 `src/entities/media_player.rs`: `MediaFeatures` (`ALL`, `next`) and `entity` with a
  `MediaFeatures` argument that filters `FEATURES` in its order (Decision 1 and 2 of design.md).
  `shuffle` is on when the list has `ChangeShuffleMode`, `repeat` is on when it has
  `ChangeRepeatMode`. Every caller of `media_player::entity` passes `MediaFeatures::ALL`:
  `add_entities` (`src/driver/manager.rs:863`) and `redefine` (`:928`), `src/driver/handlers.rs`
  (`:335`), `src/driver/link.rs` (`:355`), `src/entities/mod.rs` (`:242`), and the
  press-and-hold test in `src/entities/media_player.rs` (`:1196`-`:1197`)
- [x] 1.3 Tests in `src/entities/media_player.rs`: `features_filter_the_list_in_order` (each
  switch removes exactly its features; with press-and-hold on, `press_and_hold` stays last, also
  without the volume features), `volume_features_follow_the_volume_control` (the three
  rows of the table in ADR 0035, and `mute` from `MUTE`), `unknown_volume_values_keep_the_features`
  (`available` unknown, capabilities unknown), `shuffle_and_repeat_follow_the_commands` (station,
  album, only the advance commands, only `ChangeShuffleMode`: shuffle on and repeat off, only
  `ChangeRepeatMode`: repeat on and shuffle off),
  `an_empty_command_list_keeps_shuffle_and_repeat` (after a station and after an album, with and
  without a playing item), `alloc_features_next` (no allocation)
- [x] 1.4 Test in `src/device/state.rs`: `the_volume_update_keeps_the_capabilities`

## 2. Actor, link and manager (depends on 1)

- [x] 2.1 `src/device/mod.rs`: `DeviceEvent::MediaPlayer(Box<Entity<MediaPlayer>>)`; the shared
  features cell (`Rc<Cell<MediaFeatures>>`) in `ActorStart`
- [x] 2.2 `src/device/actor/mod.rs`: `shown` from the cell, and one definition at the start of
  the actor; `emit` runs the check at every call, before its early return on no dirty group,
  writes `shown` to the cell, and sends the definition before the changes when
  `MediaFeatures::next` differs, with one info line; check that each caller of
  `Snapshot::update_volume`, `Snapshot::update_now_playing` and
  `Snapshot::update_companion_now_playing` listed in design.md ends in an `emit`; `set_config`
  sends the definition with the new name when the name changes; each definition is
  `media_player::entity(&self.cfg, self.ctx.press_and_hold, shown)` (Decision 2 and 3 of
  design.md)
- [x] 2.3 `src/driver/link.rs`: `DeviceEvent::MediaPlayer` goes to `redefine`; the module docs
  (`:1`-`:25`), which list each `DeviceEvent`, name it
- [x] 2.4 `src/driver/manager.rs`: `add_entities` makes the cell with `MediaFeatures::ALL` and
  builds the media player with it; the cell is kept in `Device`, not in `Entities`, and passed to
  `ActorStart`; the manager never reads it. Its callers get the cell: `Manager::add` (`:637`) and
  the link test helper `handled_device` (`src/driver/link.rs:948`). `redefine` always leaves out
  the media player, with a `debug_assert!` on `run` at its calls
- [x] 2.5 Tests in `src/device/actor/tests.rs`. Actor tests have no fake Apple TV and cannot
  drive the real connect paths (`connect_device` runs mDNS discovery). The tests drive the actor
  with `DeviceMsg::Run` closures (the `Run` and `RunCtx` helpers, `src/device/actor/tests.rs:577`, `:606`)
  that do the Snapshot updates (`update_volume`, `update_now_playing` with a `NowPlaying` value),
  `clear_protocol_state(Protocol::Mrp)`, `set_config` and `emit`, as the artwork tests do
  (`src/device/actor/artwork.rs:1206`-`:1213`, the `NoMrp` event):
  `a_volume_change_sends_one_definition`,
  `the_definition_comes_before_the_changes_of_its_update`,
  `a_command_list_change_alone_sends_the_definition` (a new item from Companion, then MRP sends
  only the commands, so no dirty group), `a_connect_without_mrp_sends_no_definition`,
  `a_disconnect_keeps_the_features`,
  `a_new_actor_sends_the_features_of_the_cell` (fails with the test build's reset to all
  features), `a_found_name_sends_the_definition_with_the_new_name` (calls `set_config` with a new
  name inside `DeviceMsg::Run`, as `connect.rs` does for a found name),
  `start_and_rename_keep_press_and_hold` (with press-and-hold on in the `DeviceContext`: the start
  definition and the rename definition have `press_and_hold` as their last feature),
  `alloc_emit_without_a_feature_change` (`emit(Dirty::NONE)` with no feature change: no event
  goes out, so 0 allocations; `alloc_position_emit` at `:75` already covers the check in a
  position emit)
- [x] 2.6 Tests in `src/driver/manager.rs`, with features that differ from `MediaFeatures::ALL`
  before the rename; each test checks every `entity_available` that the Remote gets, not only the
  end state: `a_rename_keeps_the_features` (a setup rename with `real_actors`: the media player
  gets the new name and keeps its features; a found name with fake actors and `send_config`, as
  at `:1666`-`:1672`: the manager sends no media player definition),
  `a_setup_of_a_device_without_an_actor_gets_the_new_name` (the `start_again` path, with
  `real_actors`), `a_restart_after_a_panic_keeps_the_features` (with `real_actors`: set the
  features by a Snapshot volume update and `emit` inside `DeviceMsg::Run`, never by a write of
  `shown` or of the cell, make the actor panic; then wait for a later ordered event of the new
  actor, for example an `entity_change` that it sends after its start, and check that no
  `entity_available` came after the restart and that `get_available_entities` still has the set
  features: the library drops an equal definition, so success shows as no event). The manager
  tests reach the actor through `#[cfg(test)] pub(crate) fn ... -> DeviceMsg` helpers next to the
  actor, as `save_cache_now` (`src/device/actor/playing.rs:804`) and `panic_msg`
  (`src/device/actor/tests.rs:114`) do; the fields of the actor stay private
- [x] 2.7 Test in `src/driver/link.rs`: `a_media_player_event_redefines_the_entity` (the link
  gives `DeviceEvent::MediaPlayer` to the library, and the Remote gets the new features; a
  definition during `CONNECTED_HOLD` does not end the hold). It does not test again that the
  library keeps the attributes and the subscriptions
- [x] 2.8 Update the matches on `DeviceEvent` and all actor tests that read every event in
  `src/device/actor/tests.rs` (for example `take_seen` at `:156`: the start definition is a new
  event), the `ActorStart` built in `src/device/actor/tests.rs:395`, and the fake `Started` in
  `src/driver/manager.rs:1018`, so that tests can reach the cell
- [x] 2.9 Change the manager tests that expect the manager to rename the media player, with fake
  actors: `startup_loads_the_cache_and_a_restore_keeps_the_actor` (`src/driver/manager.rs:1297`),
  `a_new_name_keeps_the_press_and_hold_feature` (`:1362`) and `config_of_an_old_version_is_dropped`
  (`:1638`). They check the new name of the other entities and that the manager sends no media
  player definition. A check of the media player name goes to the `real_actors` tests of 2.6. Do
  not put the media player back into `redefine` to make them pass

## 3. Docs

- [x] 3.1 ADR 0035 and its row in `docs/adr/README.md`; the rows of ADR 0032 and ADR 0033 name
  the parts superseded by 0035 (written with the plan, after the row of ADR 0034)
- [x] 3.2 `README.md`: replace the Known limits items at `:291`-`:299` (the controls that stay
  on the Remote, mute and unmute under HDMI-CEC, the slider with speakers under HDMI-CEC): the
  volume controls are hidden without volume control; under HDMI-CEC only the volume keys and
  mute toggle are shown; under HDMI-CEC the Remote does not show whether the sound is muted, and
  `mute` or `unmute` from an activity do nothing and write no log line; shuffle and repeat are
  hidden while the app does not have them; an open media player screen shows the change after it
  is opened again. Update the option text at
  `:132`-`:134`: the slider changes all AirPlay outputs while it is shown. Update the
  troubleshooting item "Volume does nothing" (`:353`): without HDMI CEC the volume controls are
  not shown. Update `:126`-`:127` (the Remote keeps the lists of the time the entity was added):
  the volume, mute, shuffle and repeat features change while the driver runs. Update the compare
  item at `:60`-`:61` ("Mute and unmute as separate commands, and the mute state is shown"):
  under HDMI-CEC they are hidden
- [x] 3.3 `docs/ARCHITECTURE.md`: update the `media_player.rs` item (`:459`-`:462`, the
  features), the Mute key item (`:481`-`:485`), the shuffle and repeat item (`:728`-`:730`), the
  link items and the diagram at `:43` (the new event), the rename text at `:66`-`:67` (the actor
  names the media player), and the "State changes" text about `emit` (`:870`-`:872`: the feature
  check at each call and the definition before the changes)
- [x] 3.4 `CHANGELOG.md`, `## [Unreleased]`, `### Changed`: the media player shows only the
  volume, mute, shuffle and repeat controls that the Apple TV supports at the moment

## 4. Test tool and checks (depends on 1, 2 and 3)

- [x] 4.1 `tools/remote-sim`: step `features` that reads the available entities and compares the
  features of the media player with the volume control, the volume capabilities and the command
  list that the oracle reads; again after a next track; it logs each change of the features with
  its time and counts the definitions per item; add its item to `tools/remote-sim/README.md`, next
  to `unlisted` and `volume`
- [x] 4.2 Break checks in one run, each as its own break: a `next` that changes on an unknown
  `available` (`unknown_volume_values_keep_the_features` fails); an empty command list that turns
  `shuffle` and `repeat` on (`an_empty_command_list_keeps_shuffle_and_repeat` fails); `shuffle`
  and `repeat` both on when either command is listed (`shuffle_and_repeat_follow_the_commands`
  fails); an actor that builds its definitions with press-and-hold `false`
  (`start_and_rename_keep_press_and_hold` fails); a new actor that starts with `MediaFeatures::ALL`
  (`a_new_actor_sends_the_features_of_the_cell` fails); a manager `redefine` that rebuilds the
  media player with `MediaFeatures::ALL` (`a_rename_keeps_the_features` fails); a rename send
  only in `update_config`, not in `set_config`
  (`a_found_name_sends_the_definition_with_the_new_name` fails); the check after the early return
  of `emit` (`a_command_list_change_alone_sends_the_definition` fails); no definition at the start
  of an actor (`a_setup_of_a_device_without_an_actor_gets_the_new_name` fails); an
  `emit` that does not write the cell (`a_restart_after_a_panic_keeps_the_features` fails)
- [x] 4.3 `tools/fmt-comments.sh --check` and `OPENSPEC_TELEMETRY=0 npx --yes --ignore-scripts @fission-ai/openspec@2.4.1 validate --changes --strict --no-interactive`
- [x] 4.4 Run the full check set of README.md, Development, once, with the checks of
  tools/remote-sim

## 5. Device tests (depends on 4)

- [x] 5.1 remote-sim `--only features` with a real Apple TV, with HDMI-CEC audio: the step
  passes, and the log has no change of the features at the connect; the step logs the features
  across one sleep and one wake that it sends itself (needs the maintainer's approval). Result
  2026-12-29: passed, 0 failed. One feature change after the connect (all features to the
  HDMI-CEC set), no undo. In the wake the Apple TV reported no volume control for 1.6 s, about
  8 s after the wake command: the volume keys were removed and listed again, two definitions.
  Next and the sleep changed nothing
- [x] 5.2 On the Remote, with HDMI-CEC audio, after the maintainer's approval: the media player
  has no volume slider and no mute and unmute, and the volume keys and mute toggle work; a station
  in the Music app hides shuffle and repeat after the screen is opened again, and an album shows
  them again. Result 2026-12-29, Remote 3: passed. Volume keys and mute toggle work; mute and
  unmute have no button. The hardware volume slider of the Remote 3 stays and does nothing (no
  volume level under HDMI-CEC). Shuffle and repeat follow the station and the album, and keep
  their value on the Home Screen
