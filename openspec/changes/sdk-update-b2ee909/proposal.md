# Proposal

## Why

The driver has its own `uc_api` dependency next to `ucr-integration`. This pin must follow the
version that the library uses by hand. With an older pin, cargo builds two `uc_api` crates
without an error, and the names of the driver come from the older one. `ucr-integration` at
`b2ee909` (library `main`, pull request #264, library issue #258) has the names that the driver
takes from `uc_api`, so the own dependency can go.

## What Changes

- The `ucr-integration` and `ucr-integration-testing` pins move to
  `b2ee909974b4c72162dd0050d423b329a0e19903` in `Cargo.toml`. The `uc_api` line leaves
  `[dependencies]`. `uc_api` stays in `Cargo.lock` once, at the tag `v0.28.0`, as a dependency
  of the library. tools/remote-sim uses neither crate.
- The driver takes the names of the Integration API from `ucr-integration`: the entity types
  from `ENTITY_TYPE` of each entity kind, the media types from `ucr_integration::media::MediaType`
  and, in tests, the media player command ids from `MediaPlayerCommand::NAMES`.
- One test reads the select command ids from the re-export `ucr_integration::uc_api`, because
  the library has no typed list of them.
- The stack line of `openspec/config.yaml` names `ucr-integration` for the Integration API.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `driver-runtime`: a new requirement: the names of the Integration API come from
  `ucr-integration`, and the driver has no `uc_api` dependency of its own.

## Impact

- Integration API messages: none change. The entity types and the media types have the same
  text as before, so no entity id changes.
- Apple TV protocols: none change. No tvOS version dependency.
- Code: `Cargo.toml`, `Cargo.lock`, `src/entities/mod.rs`, `src/entities/media_player.rs`,
  `src/entities/select.rs` (a test), `src/entities/command/tests.rs`.
- Docs: `openspec/config.yaml`. No `CHANGELOG.md` line: a user notices nothing.
- Library: the pins only; pull request #264 is merged. No ratv change. No new dependencies.
