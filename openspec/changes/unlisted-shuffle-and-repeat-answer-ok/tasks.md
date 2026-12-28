# Tasks

Rules for all phases: run no cargo command while code is still edited. Make no new target folder.

## 1. Driver

- [x] 1.1 Remove `check_listed` and `listed_command` from `src/device/commands.rs` and `refuse_unlisted` from `src/device/actor/run.rs`, with their tests and the imports that they alone used; update the doc comment of `check_support`
- [x] 1.2 Update `docs/ARCHITECTURE.md` (command rules) and add the `CHANGELOG.md` entry
- [x] 1.3 Add ADR 0033 and its row in `docs/adr/README.md`; update the rows of ADR 0011 and ADR 0028
- [x] 1.4 Write the `command-execution`, `media-player` and `selects-and-sensors` deltas and run `openspec validate --changes --strict`

## 2. Test tool

- [x] 2.1 In `tools/remote-sim`, the step `unlisted` expects code 200 in less than 500 ms and the log line `not run: Not supported: The app does not support <command>`; update its README text

## 3. Checks

- [x] 3.1 Run the full check set of README.md, Development, once, with the checks of tools/remote-sim
- [ ] 3.2 remote-sim `--only unlisted` with an app that does not list shuffle or repeat: the answer is OK, the log has the line, and the modes do not change (needs the maintainer's approval)
- [ ] 3.3 Real Remote with the new driver: a press of shuffle and of repeat while a station plays shows no error. If one shows, read the driver log for the line `<command> for <entity_id> not done: <error>` of the press (needs the maintainer's approval)
