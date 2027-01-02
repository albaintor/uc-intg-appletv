# Tasks

Rules for all phases: run no cargo command while files are still edited. Make no new target
folder. The phases run in order, on one branch. No device run.

## 1. Pin move

- [x] 1.1 In `Cargo.toml`, move the three library pins to `b2ee909974b4c72162dd0050d423b329a0e19903` and remove the `uc_api` dependency; update with `cargo update -p ucr-integration -p ucr-integration-testing`; `uc_api` stays in `Cargo.lock` once, as a dependency of the library

## 2. Names

Phase 2 depends on phase 1.

- [x] 2.1 `EntityKind::entity_type` in `src/entities/mod.rs` returns the `ENTITY_TYPE` of each entity kind of the library
- [x] 2.2 `media_type` in `src/entities/media_player.rs` returns `ucr_integration::media::MediaType`
- [x] 2.3 The tests in `src/entities/media_player.rs` and `src/entities/command/tests.rs` use `MediaPlayerCommand::NAMES`; the test `each_command_is_taken_with_its_name` in `src/entities/select.rs` uses `ucr_integration::uc_api::SelectCommand::VARIANTS`
- [x] 2.4 No new unit test: the text of each name is the same, and `entity_ids` and `media_player_attributes` in `src/entities/mod.rs` have the entity ids and the media type `music` as fixed text

## 3. Docs

- [x] 3.1 The stack line of `openspec/config.yaml` names `ucr-integration` for the Integration API
- [x] 3.2 No `CHANGELOG.md` line: a user notices nothing
- [x] 3.3 Run `openspec validate --changes --strict`; the archive merges the `driver-runtime` delta into `openspec/specs/`

## 4. Checks

Phase 4 depends on phases 1 to 3.

- [x] 4.1 Run the full check set of docs/development.md, Development, once, with the checks of tools/remote-sim
- [x] 4.2 Run `tools/third-party-licenses.sh --check`, `cargo audit` and `cargo deny check`, because the lock file changed
