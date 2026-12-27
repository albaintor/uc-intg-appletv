# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The texts

- [x] 1.1 `src/device/actor/connect.rs`: `lost_features` returns the two texts of design.md, Decisions, 1
- [x] 1.2 Check each name in the two texts against the ratv calls at `22809b4` and against `Sender::exec` in `src/device/commands.rs`

## 2. Checks

Phase 2 depends on phase 1.

- [x] 2.1 `CHANGELOG.md`: no new line; only the text of two log lines changes
- [x] 2.2 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.3 Run the full check set of README.md, Development, once
- [x] 2.4 remote-sim on the Apple TV: no step; the texts follow the ratv source

## Workflow follow-up

- Archive in its own commit after the work commit.
