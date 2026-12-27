# Spec Delta

## MODIFIED Requirements

### Requirement: A key press on a closed connection is sent once more
A key press that is the first call of a command and fails because the connection has closed
SHALL count as not sent and SHALL be sent once more (see `A command that was not sent is sent
once more`). This SHALL hold for a press over Companion and for a press over MRP.

#### Scenario: The connection closed just before a key press
- **WHEN** a Remote sends a key press, the connection to the Apple TV has closed and the driver
  has not handled the close yet, and the device is still in use
- **THEN** the log has the info line `[<name>] <command> not sent, sending again`
- **AND** the key press is sent one time after the reconnect

#### Scenario: MRP closes just before a key press over MRP
- **WHEN** only MRP is connected, it has closed and the driver has not handled the close yet,
  a Remote sends a key press, and the device is still in use
- **THEN** the key press is sent one time after the reconnect
