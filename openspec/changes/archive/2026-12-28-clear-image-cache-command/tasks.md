# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits are done. Make no new target folder.

## 1. The command name

- [x] 1.1 `src/entities/media_player.rs`: `SimpleCommand::ClearImageCache` last in the list, `Action::ClearImageCache`, its arm in `simple_command`, and `Action::needs_power` is false for it
- [x] 1.2 `src/device/commands.rs`: `Planner::plan` adds no call for the action
- [x] 1.3 Unit tests: `named("CLEAR_IMAGE_CACHE")` gives the action (`media_player.rs`, `named_commands`); the remote entity lists the name and maps it (`remote.rs`, `advertised_commands_are_known`); `clear_image_cache_plans_no_call` (`commands.rs`)
- [x] 1.4 `tools/remote-sim/src/checks.rs`: `SIMPLE_COMMANDS` has `CLEAR_IMAGE_CACHE`

## 2. The clear (needs phase 1)

- [x] 2.1 `src/device/actor/artwork.rs`: `clear_image_cache` empties the images seen before and the shared keys, drops an image of the artwork store that is the image of the current item, asks for it again, and sets the fetch state to wait when there is no connection
- [x] 2.2 `src/device/actor/run.rs`: `AppleTvActor::command` runs the action when the command comes; a command with only this action returns `OK` without a connect and without a run
- [x] 2.3 Unit tests: `clear_image_cache_forgets_the_images_seen_before` (artwork: an image of the item, a URL, an image of the item before under a hold); `clear_image_cache_needs_no_connection` (run: both entities, no connect, the name in a sequence)

## 3. Records

- [x] 3.1 `CHANGELOG.md` under `## [Unreleased]`, `### Added`
- [x] 3.2 `docs/ARCHITECTURE.md`: one sentence at `Planner`
- [x] 3.3 Run `openspec validate --changes --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 3.4 The owner checks on the Remote, after the entities are added again: `CLEAR_IMAGE_CACHE` is in the command lists of both entities; with a wrong image seen before on the screen, the command removes it, and it does not come back when the item plays again
- [x] 3.5 `README.md`: name the command where the features are listed
- [x] 3.6 Run the full check set of README.md, Development, once, also for `tools/remote-sim`

## Workflow follow-up

- Archive after task 3.4, in its own commit. The open changes
  `channel-change-drops-the-short-item-image` and
  `same-title-after-a-channel-key-is-a-new-item` also change `media-artwork`; this change only
  adds a requirement there. Archive it after `same-title-after-a-channel-key-is-a-new-item`: its
  requirement names the item keys that channels share, a rule of that change. No remote-sim test: the
  command sends no command to an Apple TV.
