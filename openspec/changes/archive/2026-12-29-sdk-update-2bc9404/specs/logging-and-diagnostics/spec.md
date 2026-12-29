# Spec Delta

## ADDED Requirements

### Requirement: WebSocket lines below info need RUST_LOG
Lines of the WebSocket crates `tungstenite` and `tokio_tungstenite` below info SHALL be logged
only when `RUST_LOG` has a level for the crate, whatever the level of the driver. At trace,
`tungstenite` logs each message between the Remote and the driver in full, with the PIN and the
backup in clear text.

#### Scenario: Trace for the whole log
- **WHEN** the level trace is chosen for the whole log and `RUST_LOG` is not set
- **THEN** the driver logs its own trace lines and no debug or trace lines of `tungstenite` or
  `tokio_tungstenite`

#### Scenario: RUST_LOG names the crate
- **WHEN** the driver runs with `RUST_LOG=info,tungstenite=trace`
- **THEN** the log has the trace lines of `tungstenite`
