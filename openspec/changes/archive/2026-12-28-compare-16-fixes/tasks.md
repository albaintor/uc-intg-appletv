# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder. Phases 1 to 3 share no file and can
run at the same time.

## 1. The app icons

- [x] 1.1 `src/device/actor/app_icons.rs`: `failure` decides if a failed walk counts; a lost connection does not count, except when the Companion connection closed for an answer that is too large; a walk that does not count is logged at info
- [x] 1.2 `src/device/actor/app_icons.rs`: the walk future asks the Companion client for the reason of the close after an error where `is_closed` is true
- [x] 1.3 `src/device/actor/app_icons.rs`: `app_icons_walked` starts the next walk after a walk without an error
- [x] 1.4 Unit tests: `failure_counts`; `walk_decision` (a lost connection does not count, a timeout counts; fails without 1.1); `walk_end_starts_the_walk_of_a_changed_list` (fails without 1.3)

## 2. The stored address and the log line

- [x] 2.1 `src/setup/mod.rs`: `stored_address` takes a typed address that the device has and that is not link-local; `src/device/discovery.rs`: `is_link_local` is public
- [x] 2.2 Unit tests: `stored_address_is_the_typed_address_of_the_device` (a typed IPv6 address, a typed link-local address; fails without 2.1); `a_typed_address_is_entered_only_for_its_apple_tv` uses a link-local address
- [x] 2.3 `src/device/actor/connect.rs`: `lost_features` names `artist, album, some images` for MRP

## 3. The app list read and the swipes

- [x] 3.1 A `play_media` that is refused because the app is not in the app list asks for a read of the app list, at most once in 10 s; with its unit tests
- [x] 3.2 The swipes use `swipe_direction` of ratv; no unit test: the call goes straight to ratv, task 5.2 checks it
- [x] 3.3 A run that sent nothing takes its channel keys out of the count (`channel_keys_unsent`); with its unit tests

## 4. Records and checks

Phase 4 depends on phases 1 to 3.

- [x] 4.1 `CHANGELOG.md` under `## [Unreleased]`: the entered IPv6 address
- [x] 4.2 `CHANGELOG.md` under `## [Unreleased]`: the app list read after a refused app
- [x] 4.3 Run `openspec validate --changes --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 4.4 Run the full check set of README.md, Development, once, also for `tools/remote-sim`

## 5. Device runs

Phase 5 depends on phase 4 and needs the approval of the maintainer for each run.

- [x] 5.1 remote-sim, setup with a typed global IPv6 address of an Apple TV that also has an IPv4 address: the stored address is the typed one, the device has it as its entered address, and the driver connects
- [x] 5.2 remote-sim, swipes: each swipe direction still works on the Apple TV

## Workflow follow-up

- Archive in its own commit after tasks 5.1 and 5.2.
