# Design

## Context

Current State Analysis, measured at commit `96af283` (`main`, `ucr-integration` pin `e04c7f8`,
`uc_api` tag `v0.28.0`). See proposal.md - Why for the motivation.

- `Cargo.toml:25`, `:54`, `:56`: three pins of the library at `e04c7f8`. `Cargo.lock` has two
  entries for them (`ucr-integration`, `ucr-integration-testing`). `tools/remote-sim/Cargo.toml`
  and its lock file have none.
- The driver sets no hold timeout: it has no code for it, and the library at `e04c7f8` has a
  fixed 300 ms (`HOLD_KEEP_ALIVE` in `crates/ucr-integration/src/engine/core.rs:61`).
- Two test docs name the 300 ms: `src/driver/handlers.rs:559` and `:643`. A test comment names
  the "keep-alive time" of the library without a number: `src/driver/link.rs:1064`.
- No test of the driver needs a hold to end within a fixed time. The tests of
  `src/driver/handlers.rs` take both orders of the release and the `stop_send`, and wait for the
  release with `WAIT_LIMIT` (15 s, `src/test_support.rs:38`). The test
  `standby_ended_comes_before_the_hold_of_the_wake` (`src/driver/link.rs:1053`) allows a queued
  release after its quiet wait of 300 ms (`QUIET`, `src/driver/link.rs:345`).
- `tools/remote-sim/src/checks.rs:1972`, `:2006` and `:2007` name the 300 ms. The sim sends the
  request of a held button every 150 ms (`HOLD_EVERY_MS`, `:2008`).
- The living spec `press-and-hold` names 300 ms in "The library releases a hold that the Remote
  no longer sends" (`openspec/specs/press-and-hold/spec.md:137` and `:143`).
- `README.md:386-390` says that at the level trace for the whole log, and with
  `UC_LOG_LEVEL=trace`, `tungstenite` logs every message in full. `README.md:405-407` says that
  the level trace for the whole log writes the backup data to the log. `README.md:227-228` says
  how the mDNS lines follow the level.
- The living spec `logging-and-diagnostics` has the requirement "mDNS lines below info need
  RUST_LOG" and none for the WebSocket crates.

Each commit of the library from `e04c7f8` to `2bc9404`, read in the pinned checkouts of both
commits, and what it means for the driver:

| Library change | Effect on the driver | Where it is handled |
| --- | --- | --- |
| `28ec025` `IntegrationBuilder::hold_timeout`, 500 ms by default (pull request #256) | A held button whose release got lost ends 500 ms after its last request, not 300 ms | Decision 1, `press-and-hold` delta, comments, CHANGELOG |
| `2bc9404` the WebSocket crates log at most at info (pull request #257) | A log at trace for the whole log has no `tungstenite` lines with the full messages. `RUST_LOG` with a level for `tungstenite` still gives them | `logging-and-diagnostics` delta, README, CHANGELOG |

The other differences of the range are doc comments, the book and the tests of the library. The
constant `HOLD_KEEP_ALIVE` is gone; it was private to the library. Not measured: a build at the
new pin. No build was run for this plan.

## Goals / Non-Goals

**Goals:**

- Run on `ucr-integration` `2bc9404`, with every text of the driver true at the new pin.

**Non-Goals:**

- A setting of the driver for the hold timeout.
- A change of `HOLD_EVERY_MS` of tools/remote-sim: 150 ms is below both timeouts.

## Decisions

1. **The driver uses the default hold timeout of the library, 500 ms.** The driver adds no code.
   A request of the Remote that comes late, between 300 ms and 500 ms after the one before, no
   longer splits a hold into two. The Denon driver of the maintainer made the same choice.
   - Alternative: set 300 ms with `hold_timeout`, the value before. Rejected by the maintainer
     on 2026-12-29: no device run shows that 300 ms is better, and a shorter timeout can end a
     hold too early.
2. **Comments and the spec name the 500 ms.** The library has no public constant for its
   default, so the texts name the value. A later change of the default needs a new edit of
   them; the spec names the number in any case.
   - Alternative: say "the hold timeout of the library" without a number. Rejected by the
     maintainer on 2026-12-29: the reader then has to look up the value.
3. **The test `standby_ended_comes_before_the_hold_of_the_wake` keeps its check for one queued
   release.** With 500 ms the release normally comes after the quiet wait of 300 ms. On a slow
   machine the wait can take longer, so the release can still be queued.
4. **No test waits change.** No test needs a hold that ends within a fixed time, see the Current
   State Analysis.

## Risks / Trade-offs

Failure Mode Analysis (standby and wake, and the keys held on the Apple TV):

- [A release of the Remote gets lost] → A held key stays down, or a volume or skip repeat goes
  on, up to 200 ms longer than before. Then the library releases the hold and the driver sends
  the key up, as before.
- [A request of a held button comes more than 300 ms but less than 500 ms after the one before]
  → The hold goes on. Before, it ended and the next request started a new hold.
- [The Remote goes to standby during a hold] → No change: the library releases the hold at the
  standby, not at the timeout.
- [A user needs the WebSocket messages in a log] → `RUST_LOG` with `tungstenite=trace` gives
  them; the README says so. Message tracing with `UC_API_MSG_TRACING` still shows the messages
  with the secrets as `***`.
- [The license list is stale after the pin move] → `tools/third-party-licenses.sh --check` in
  task 4.2 finds it.

Bounds: none new in the driver. The library has the hold timeout of 500 ms; past it, the hold
ends as if released.

## Migration Plan

- Verification: the unit tests with the default features, and the checks of the project
  context. The limit of the WebSocket crates has its unit test in the library.
- No device run. The maintainer chose this on 2026-12-29: the change is the pin and texts, and
  the sim sends a held button every 150 ms, so the timeout does not end a hold in it.
- Nothing to migrate: no stored data or setting changes.

## Open Questions

None.
