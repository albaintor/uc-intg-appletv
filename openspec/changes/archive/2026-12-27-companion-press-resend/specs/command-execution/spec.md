# Spec Delta

## ADDED Requirements

### Requirement: A key press on a closed connection is sent once more
A key press that is the first call of a command and fails because the connection has closed
SHALL count as not sent and SHALL be sent once more (see `A command that was not sent is sent
once more`), unless MRP was open before the press and is closed after it. Then the Apple TV can
have the key down event: the press SHALL NOT be sent once more.

#### Scenario: The connection closed just before a key press
- **WHEN** a Remote sends a key press, the connection to the Apple TV has closed and the driver
  has not handled the close yet, and the device is still in use
- **THEN** the log has the info line `[<name>] <command> not sent, sending again`
- **AND** the key press is sent one time after the reconnect

#### Scenario: MRP closes while a key press is sent
- **WHEN** MRP is open before a key press and closed after it, and the press fails because the
  connection has closed
- **THEN** the key press is not sent once more
