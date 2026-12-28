# Design

## Context

Current State Analysis, measured at commit `35f977f` (`main`). See proposal.md - Why for the
motivation.

- `Cargo.toml:21`: `uc_api` at the tag `v0.27.1`. `:25`, `:54`, `:56`: three pins of the library
  at `ae9b67e`. `Cargo.lock` has three entries for them (`uc_api`, `ucr-integration`,
  `ucr-integration-testing`). `tools/remote-sim/Cargo.toml` and its lock file have none.
- `THIRD-PARTY-LICENSES.md:435` names `uc_api 0.27.1`.
- `src/entities/media_player.rs:617`: `parse` maps a command of the library to an action. The
  enum of the library is `#[non_exhaustive]`, and the match ends with `_ => None` (`:691`), which
  gives `Refusal::NoCommand` with the command id. A new command of the library needs no arm.
- `src/entities/media_player.rs:560`: `named` maps a name without parameters. It answers the three
  names of `REMOTE_COMMANDS` (`:548`) as `Refusal::NoCommand` first, then asks the library
  (`from_name` with no parameters, `:579`). A `BadRequest` of the library, for a missing
  parameter, becomes code 400 (`:585`).
- `MAX_COMMAND_LEN` is 32 (`:551`). The longest new command id has 17 bytes.
- Tests that walk `uc_api::MediaPlayerCommand::VARIANTS`, which has 10 more names at `v0.28.0`:
  - `only_the_listed_commands_have_no_apple_tv_command` (`:1082`) and
    `command_names_are_the_command_ids` (`:1130`) parse each id with `all_params()` (`:1002`) and
    expect that the library takes it. `all_params()` has no `group_members`, which `join` and
    `set_group` need.
  - `NO_COMMAND` (`:1102`) has 22 ids and none of the new ones.
  - `commands_without_an_apple_tv_command` (`:1062`) parses each id of `NO_COMMAND` with no
    parameters.
  - `named_commands` (`:1293`) expects `Refusal::NoCommand` from `named` for exactly the ids of
    `NO_COMMAND` and `stop_send`.
  - The strategy `media_player` in `src/entities/command/tests.rs:79-103` makes a command of each
    id with a fixed set of parameters, without `group_members`; `EntityCommand::of` panics on a
    command that the library refuses.
- Not measured: how many tests fail at the new pin. No build was run for this plan.

## Goals / Non-Goals

**Goals:**

- The pin bump of the library and of `uc_api`, with every text and test true at the new pins.
- Each of the 10 new command ids is answered as a command without an Apple TV command (ADR 0028),
  as a media player command and as a name.

**Non-Goals:**

- The features `grouping`, `group_volume`, `group_mute` and `transfer_playback`, and their
  attributes. A group member of the Integration API is a media player entity of the driver; the
  AirPlay speakers of an Apple TV are not entities of the driver.
- Hubs and `EntityList::replace`: the driver has no hub.

## Decisions

- **Both pins in one step.** The library at `e04c7f8` asks for `uc_api` `v0.28.0`. With the driver
  at `v0.27.1`, `Cargo.lock` gets two versions of `uc_api`, and the types of the driver and of the
  library do not match.
- **No arm in `parse` for the new commands.** The last arm of the match gives
  `Refusal::NoCommand` with the command id for a command that the driver does not know. `unjoin`
  with and without members has the one name `unjoin`. Only the comment of that arm gets the new
  commands. Alternative: one arm for each new command. Rejected: more code for the same result.
- **`named` answers `join`, `set_group` and `group_volume` before the library parse.** A second
  list of three ids next to `REMOTE_COMMANDS`; `named` looks in both lists. Without it the library
  answers `missing parameter` (400) for a command that the Apple TV does not have, and the user
  can do nothing about that error. Alternative: keep code 400, as for `seek`. Rejected by the
  maintainer on 2026-12-28: it is an exception to ADR 0028. Con: three ids are named by hand in
  the driver. The test `named_commands` fails when the library adds a command id with a parameter
  that is in neither list and not mapped, so a later id is not missed.
- **One list `NO_COMMAND` in the tests, parsed with `all_params()`.** `all_params()` gets
  `group_members`, and `commands_without_an_apple_tv_command` parses with `all_params()`. With
  `group_members`, `unjoin` is read as `UnjoinMembers`; its name is `unjoin` too. A check of
  `unjoin` without parameters covers the other variant.

### Library changes at the new pin

Checked against the diff of the library from `ae9b67e` to `e04c7f8` and of `uc_api` from `v0.27.1`
to `v0.28.0`, read on GitHub:

- `uc_api` #62 (speaker groups): 4 features, 10 command ids and 5 attributes of the media player,
  and the type `GroupMember`. Only the command ids reach the driver, through the tests and the
  name parse.
- Library #144 (docs) and #145 (speaker groups and playback transfer): the commands `Join`,
  `Unjoin`, `UnjoinMembers`, `SetGroup`, `GroupVolume`, `GroupVolumeUp`, `GroupVolumeDown`,
  `GroupMute`, `GroupUnmute`, `GroupMuteToggle` and `TransferPlayback`, the type `GroupMember`
  and five setters of `MediaPlayerUpdate`. The library refuses `join` and `set_group` without
  `group_members`, and `group_volume` without a `volume` from 0 to 100, with code 400.
- Library #254 (`EntityList::replace` for some entities of a hub): the changes in the engine are
  for hubs. The reason of a 503 answer for missing entities is found for a hub only. No change
  for the driver.
- The manifest of the library differs only in the `uc_api` tag; the manifest of `uc_api` only in
  its version. No dependency is added or removed.

## Risks / Trade-offs

- [A Remote sends a new command id to the media player, for example from a shared activity] →
  Code 200, nothing is sent to the Apple TV, debug line in the log, as for `digit_1`.
- [A Remote sends `join` or `set_group` without `group_members`, or `group_volume` without a valid
  `volume`, as a media player command] → The library answers code 400 before the driver sees the
  command. That is a wrong request, not a missing Apple TV command.
- [The license list is stale after the bump] → `tools/third-party-licenses.sh --check` in task
  3.2 finds it; task 1.2 makes `THIRD-PARTY-LICENSES.md` again.

Bounds: none new.

## Migration Plan

- Verification: the unit tests with the default features. No device run: the driver sends nothing
  new to the Apple TV, and offers no new feature to the Remote.
- Nothing to migrate: no stored data changes.

## Open Questions

None.
