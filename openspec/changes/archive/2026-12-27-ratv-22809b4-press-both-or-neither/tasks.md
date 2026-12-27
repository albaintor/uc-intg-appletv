# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The pin and the rule

- [x] 1.1 Move `ratv` and `ratv-hap` in `Cargo.toml` and `ratv` in `tools/remote-sim/Cargo.toml` to `22809b49ce536fc18ad04aac8f20caf9993645d3`, and update both lock files (no new crate)
- [x] 1.2 `src/device/commands.rs`: `Sender::exec` sends a press with `AppleTv::press` alone; remove `press_half_sent` and its test; update the rustdoc of `Call::unsent_when_closed` and `exec_all`
- [x] 1.3 Check each entry of `Call::one_message` and of the test helper `sends_one_message` against the ratv calls at `22809b4`
- [x] 1.4 Unit tests in `src/device/commands.rs` that stay and cover the rule: a press as the first call that fails with `Closed` is unsent, with `Disconnected` it is not, and a press as the second call is not unsent

## 2. Docs and checks

Phase 2 depends on phase 1.

- [x] 2.1 `docs/ARCHITECTURE.md`: the text about a key press that is sent once more names no MRP exception
- [x] 2.2 `CHANGELOG.md`: no new line; the line of `companion-press-resend` under `## [Unreleased]`, `### Fixed` covers it
- [x] 2.3 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.4 Run the full check set of README.md, Development, once, also for `tools/remote-sim`, with `tools/third-party-licenses.sh --check`, `cargo audit` and `cargo deny --locked check` for both lock files
- [x] 2.5 remote-sim on the Apple TV: no new step; the case cannot be timed on a real Apple TV. The next full sim run (task 4.5 of `ratv-26a3ee7-captions-and-app-check`) runs on this pin

## Workflow follow-up

- Archive in its own commit, after `companion-press-resend`: the MODIFIED requirement is in the
  living specs only after that archive.
