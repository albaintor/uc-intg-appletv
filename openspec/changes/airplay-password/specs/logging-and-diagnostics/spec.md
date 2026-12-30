# Spec Delta

## ADDED Requirements

### Requirement: The driver does not log the AirPlay password
The driver SHALL NOT log an AirPlay password in its own lines, at any log level. Message tracing
with `UC_API_MSG_TRACING` SHALL show `***` in place of the value of the password field of the
setup pages. A log line about a password that is missing or not accepted, in a connect or in a
pairing, or about a locked password check SHALL name the device and the error, not the password.
The trace lines of `tungstenite` are the one exception (see
`WebSocket lines below info need RUST_LOG`).

#### Scenario: The password page with message tracing on
- **WHEN** the user enters the AirPlay password while `UC_API_MSG_TRACING=all` and the debug level
  are on
- **THEN** the traced setup message shows `***` in place of the password

#### Scenario: A password that is not accepted
- **WHEN** the Apple TV does not accept the stored password
- **THEN** the warning names the device and the error, and no log line has the password

#### Scenario: A wrong password in a pairing
- **WHEN** the Apple TV does not accept the password that the user entered on the password page
- **THEN** the log line of the wrong password has the error, and no log line has the password

## MODIFIED Requirements

### Requirement: WebSocket lines below info need RUST_LOG
Lines of the WebSocket crates `tungstenite` and `tokio_tungstenite` below info SHALL be logged
only when `RUST_LOG` has a level for the crate, whatever the level of the driver. At trace,
`tungstenite` logs each message between the Remote and the driver in full, with the PIN, the
AirPlay password and the backup in clear text.

#### Scenario: Trace for the whole log
- **WHEN** the level trace is chosen for the whole log and `RUST_LOG` is not set
- **THEN** the driver logs its own trace lines and no debug or trace lines of `tungstenite` or
  `tokio_tungstenite`

#### Scenario: RUST_LOG names the crate
- **WHEN** the driver runs with `RUST_LOG=info,tungstenite=trace`
- **THEN** the log has the trace lines of `tungstenite`
