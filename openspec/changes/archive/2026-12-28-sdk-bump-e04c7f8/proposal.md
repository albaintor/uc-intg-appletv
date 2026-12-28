# Proposal

## Why

The driver moves its `ucr-integration` pin from `ae9b67e` to `e04c7f8` (library `main`, 3 commits
newer) and its `uc_api` pin from `v0.27.1` to `v0.28.0`. The library at `e04c7f8` uses `uc_api`
`v0.28.0`, so both pins move together: with two versions of `uc_api` the driver does not build.

The new pin adds speaker groups and playback transfer to the media player (10 new command ids), for
an Integration API that is in preparation. The Apple TV has no command for them. The driver must
answer them as it answers each command id without an Apple TV command (ADR 0028), and its tests
that walk all command ids must know them.

## What Changes

- The `ucr-integration` and `ucr-integration-testing` pins move to
  `e04c7f87a9c9382f7a08ab9b131dc1f96f2c9a4e`, and `uc_api` to the tag `v0.28.0`
  (`efa62221cc98a18415aa3f9c1f446f9653e2871f`). Three entries of `Cargo.lock` change. No other
  crate changes: the manifests of both repositories differ only in the `uc_api` version.
  tools/remote-sim uses neither crate.
- The command ids `join`, `unjoin`, `set_group`, `group_volume`, `group_volume_up`,
  `group_volume_down`, `group_mute`, `group_unmute`, `group_mute_toggle` and `transfer_playback`
  are answered with code 200, are not run and are logged at debug level. The command parse does
  this already for a command of the library that it does not know; no code changes for it.
- `join`, `set_group` and `group_volume` need a parameter. As a name in `send_cmd` or
  `send_cmd_sequence` they have none, and the library refuses them with code 400. The name check
  of the driver answers these three names with code 200 before the library sees them, so that
  ADR 0028 holds for all 10 ids. The maintainer chose this on 2026-12-28.
- The driver does not offer the new features (`grouping`, `group_volume`, `group_mute`,
  `transfer_playback`) and sets none of the new attributes.
- The library changes that need no driver code, see design.md, "Library changes at the new pin".

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `media-player`: the speaker group commands and `transfer_playback` are commands without an Apple
  TV command.
- `remote-entity`: a name of a media player command that needs a parameter is answered with code
  400 only when the Apple TV has a command for it.

## Impact

- Integration API messages: `entity_command` for the media player with one of the 10 new command
  ids, and `send_cmd` and `send_cmd_sequence` of the remote entity with one of them as a name. A
  Remote sends the new command ids only to a player with the matching feature, which the driver
  does not offer.
- Apple TV protocols: none change. No tvOS version dependency.
- Code: `Cargo.toml`, `Cargo.lock`, `THIRD-PARTY-LICENSES.md`, `src/entities/media_player.rs` (the
  name check of `named`, a comment of `parse`, tests), `src/entities/command/tests.rs`.
- Docs: `docs/ARCHITECTURE.md` (the names that give `BAD_REQUEST`). `CHANGELOG.md` gets no entry:
  users notice nothing.
- Library: the pins only; no library work needed. No ratv change. No new dependencies; the
  license of `uc_api` stays Apache-2.0.
