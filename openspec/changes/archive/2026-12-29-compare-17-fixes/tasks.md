# Tasks

Rules: run no cargo command while code is still edited; run the checks once when the edits are
done. Make no new target folder.

## 1. The error text

- [x] 1.1 `src/device/commands.rs`: `check_support` gives `No command list from the Apple TV: <name> is not available`; its doc says when the list is empty
- [x] 1.2 Unit test: the test of `check_support` expects the text for the playback speed, repeat and shuffle

## 2. Records and checks

- [x] 2.1 Run `openspec validate --changes --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.2 Run the full check set of README.md, Development, once, also for `tools/remote-sim`

## Workflow follow-up

- No device run: no step of `tools/remote-sim` reads the text.
- Archive in its own commit after the work commit.
