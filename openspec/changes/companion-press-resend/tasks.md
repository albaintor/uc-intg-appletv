# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The press counts as not sent

- [x] 1.1 `src/device/commands.rs`: `Call::unsent_when_closed` (a call of one message, or a press) and its use in `exec_all`; `Sender::exec` turns the `Closed` of a press into `Disconnected` when MRP was open before the press and is closed after it (design.md, Decisions 1 and 2); update the rustdoc of `Call::one_message`, `exec_all` and `not_sent`
- [x] 1.2 Unit tests in `src/device/commands.rs`: a press as the first call that fails with `Closed` is unsent, and with `Disconnected` it is not (fails without 1.1); a press as the second call is not unsent; the table of the MRP states before and after the press; `one_message` stays `false` for a press

## 2. Docs and checks

Phase 2 depends on phase 1.

- [x] 2.1 `docs/ARCHITECTURE.md`: the key press in the text about a command that is sent once more
- [x] 2.2 `CHANGELOG.md` under `## [Unreleased]`, `### Fixed`: one line in user words
- [x] 2.3 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.4 Run the full check set of README.md, Development, once, also for `tools/remote-sim`
- [x] 2.5 remote-sim on the Apple TV: no new step. The case needs a connection that closes in the same moment as a key press, which the sim cannot time (design.md, Migration Plan)

## Workflow follow-up

- Archive in its own commit, after the open changes that were made before this one.
