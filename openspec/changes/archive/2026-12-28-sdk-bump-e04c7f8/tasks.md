# Tasks

Rules for all phases: run no cargo command while code is still edited. Make no new target folder.
The phases run in order, on one branch: phase 2 needs the pins of phase 1. No device run.

## 1. Pin bump

- [x] 1.1 In `Cargo.toml`, move `uc_api` to the tag `v0.28.0` and the three library pins to `e04c7f87a9c9382f7a08ab9b131dc1f96f2c9a4e`; update with `cargo update -p uc_api -p ucr-integration -p ucr-integration-testing`; only these three entries of `Cargo.lock` change, and `uc_api` has one version in it
- [x] 1.2 Make `THIRD-PARTY-LICENSES.md` again with `tools/third-party-licenses.sh`

## 2. New command ids

Phase 2 depends on phase 1.

- [x] 2.1 In `src/entities/media_player.rs`, add a list of the command ids that need a parameter and that the Apple TV has no command for (`join`, `set_group`, `group_volume`) next to `REMOTE_COMMANDS`; `named` answers a name of either list with `Refusal::NoCommand`; update the doc comment of `named`, the comment of the last arm of `parse` and the names that give `BAD_REQUEST` in `docs/ARCHITECTURE.md`
- [x] 2.2 Tests in `src/entities/media_player.rs`: `all_params()` gets `group_members`; `NO_COMMAND` gets the 10 new ids; `commands_without_an_apple_tv_command` parses with `all_params()` and also checks `unjoin` without parameters; `named_commands` checks `join`, `set_group` and `group_volume` in upper case (fails without 2.1)
- [x] 2.3 In `src/entities/command/tests.rs`, the strategy `media_player` gives `group_members`
- [x] 2.4 Run `openspec validate --changes --strict`; the archive merges the `media-player` and `remote-entity` deltas into `openspec/specs/`

## 3. Checks

Phase 3 depends on phase 2.

- [x] 3.1 Run the full check set of README.md, Development, once, with the checks of tools/remote-sim
- [x] 3.2 Run `tools/third-party-licenses.sh --check`, `cargo audit` and `cargo deny check`, because the lock file changed
