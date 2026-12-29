# Proposal

## Why

`ucr-integration` at `2bc9404` (library `main`) has two commits after the pinned `e04c7f8`. Both
change what a user of the driver sees. With press-and-hold on, a held button whose release got
lost ends after 500 ms without a request, not after 300 ms (library issue #255). And a log at
the level trace for the whole log no longer holds every WebSocket message in full: the WebSocket
crates log at most at info unless `RUST_LOG` names them (library issue #252). The texts of the
driver that name the old behavior become wrong with the pin.

## What Changes

- The `ucr-integration` and `ucr-integration-testing` pins move to
  `2bc94049f4853166fbf059e7f90e504ee112868a` in `Cargo.toml`. Two entries of `Cargo.lock`
  change. `uc_api` stays at the tag `v0.28.0`. tools/remote-sim uses neither crate.
- Brought by the pin without driver code: the hold timeout of the library is 500 ms. The driver
  does not call `IntegrationBuilder::hold_timeout` and uses this default. The maintainer chose
  this on 2026-12-29.
- Brought by the pin without driver code: `tungstenite` and `tokio_tungstenite` log at most at
  info unless `RUST_LOG` has a level for them.
- Comments of tests in `src/driver/handlers.rs` and `src/driver/link.rs`, and comments of
  `tools/remote-sim/src/checks.rs`, name the 500 ms hold timeout of the library.
- `README.md`: the paragraph on the trace level, the sentence on the backup data in a trace log
  and the sentence on the mDNS lines follow the new log levels of the WebSocket crates.
- `CHANGELOG.md`: one line for each of the two changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `press-and-hold`: "The library releases a hold that the Remote no longer sends" names 500 ms.
- `logging-and-diagnostics`: a new requirement for the lines of the WebSocket crates, next to the
  one for the mDNS crate.

## Impact

- Integration API messages: none new. `entity_command` with `send_cmd` and `stop_send` of the
  remote entity, and the held commands of the media player, are the messages of a hold; their
  form does not change.
- Apple TV protocols: none change. No tvOS version dependency.
- Code: `Cargo.toml`, `Cargo.lock`. Comments only in `src/driver/handlers.rs`,
  `src/driver/link.rs` and `tools/remote-sim/src/checks.rs`.
- Docs: `README.md`, `CHANGELOG.md`.
- Library: the pins only; no library work needed (library pull requests #256 and #257 are
  merged). No ratv change. No new dependencies.
