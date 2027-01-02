# Design

## Context

Current State Analysis, measured at commit `350dc2c` (`main`, `ucr-integration` pin `2bc9404`,
`uc_api` tag `v0.28.0`). See proposal.md - Why for the motivation.

- `Cargo.toml:21`: the own `uc_api` dependency. `Cargo.toml:25`, `:57`, `:59`: three pins of the
  library at `2bc9404`. `Cargo.lock` has one `uc_api` entry, the same version as the library.
- The uses of `uc_api` in the driver:
  - `uc_api::EntityType` in `EntityKind::entity_type` (`src/entities/mod.rs:130`). Its text is
    the entity type part of each entity id.
  - `uc_api::MediaContentType` in `media_type` (`src/entities/media_player.rs:498`), sent as the
    media type of the media player.
  - `uc_api::MediaPlayerCommand::VARIANTS` in tests (`src/entities/media_player.rs`,
    `src/entities/command/tests.rs`).
  - `uc_api::SelectCommand::VARIANTS` in the test `each_command_is_taken_with_its_name`
    (`src/entities/select.rs:919`).
- The library at `b2ee909` has `ENTITY_TYPE` on each entity kind, `MediaPlayerCommand::NAMES`,
  `RemoteCommand::NAMES`, `ucr_integration::media::MediaType` with a const `as_str`, and the
  re-export `ucr_integration::uc_api`. It has no list of the select command ids.
- The text is the same: `EntityType` of `uc_api` is snake case (`media_player`, `remote`,
  `voice_assistant`, `select`, `sensor`), the same as the `ENTITY_TYPE` constants. The media
  types `music`, `podcast`, `tv_show` and `video` are the same in both.

The library range `2bc9404..b2ee909` is one commit, `b2ee909` (pull request #264). It adds names
and changes no behavior that the driver uses.

## Goals / Non-Goals

**Goals:**

- Run on `ucr-integration` `b2ee909` with no `uc_api` dependency of the driver's own.

**Non-Goals:**

- An ask to the library for a list of the select command ids.

## Decisions

1. **The driver uses the typed names of the library, not the re-export.** The library documents
   the re-export `ucr_integration::uc_api` as an escape hatch that follows the versions of
   `uc_api` and can break with a new library version. The Denon driver of the maintainer made
   the same choice.
2. **The test of the select command ids uses the re-export.** The library has no typed list of
   them: it has no `SelectCommand::NAMES`. It is test code only: a break there fails the test
   build, not the driver. The requirement of the `driver-runtime` delta forbids an own `uc_api`
   dependency in `Cargo.toml`, not this re-export.
   - Alternative: a written list of the five command ids in the test. Rejected: the test then
     no longer finds a new command id of the Integration API.
3. **`EntityKind::entity_type` returns `&'static str`.** Its caller in the driver builds the entity
   id with `format!`, as before.

## Risks / Trade-offs

- [A new library version changes `uc_api` in a way that breaks the select test] → The test
  build fails; the driver build does not.
- [The entity type text differs from before] → Each entity id would change. Checked against the
  source of both versions: the text is the same. The test `entity_ids` in
  `src/entities/mod.rs` has the entity ids as fixed text, and `media_player_attributes` has the
  media type `music` as fixed text.

Bounds: none new.

## Migration Plan

- Verification: the unit tests with the default features, and the checks of the project
  context.
- No device run: no message to the Remote and no path to the Apple TV changes.
- Nothing to migrate: no stored data, setting or entity id changes.

## Open Questions

None.
