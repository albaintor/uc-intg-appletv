# Spec Delta

## MODIFIED Requirements

### Requirement: A command starts a connect
A command for an Apple TV that is not connected SHALL start a connect, also when no Remote uses
the device, and its run SHALL wait for the connect. After a pairing error it starts no connect (see
`device-connection`). A command with only the name `CLEAR_IMAGE_CACHE` sends no command to the
Apple TV and SHALL start no connect (see `media-artwork`).

#### Scenario: A command while disconnected
- **WHEN** a command comes for an Apple TV that is disconnected
- **THEN** the driver starts a connect, answers with code 200, and runs the command when the
  connect has ended

### Requirement: A new command ends long remote runs
A long run is a `send_cmd` or `send_cmd_sequence` with more than one press or with a hold. A new
command for the device SHALL end each long run that runs or waits, and then run. A new command
SHALL NOT end a single command. A command that is refused before the answer, a command with only
the name `CLEAR_IMAGE_CACHE`, and a voice session, SHALL NOT end a run. A run that a new command
ends SHALL log `[<name>] <command> stopped`.

#### Scenario: A sequence and a new command
- **WHEN** a `send_cmd_sequence` with 10 presses runs and a Remote sends `play_pause`
- **THEN** the sequence ends with the info line `[<name>] send_cmd_sequence stopped` in the log,
  and `play_pause` runs

### Requirement: A command wakes the Apple TV first
Each command other than `on`, `off`, `toggle` and `CLEAR_IMAGE_CACHE` SHALL first wake the Apple
TV when it is asleep. A playback command SHALL first end a fast forward or rewind that runs.

#### Scenario: A key press while the Apple TV is asleep
- **WHEN** a Remote sends `cursor_up` while the Apple TV is asleep
- **THEN** the driver wakes the Apple TV and then sends the key

#### Scenario: Play after rewind
- **WHEN** a Remote sends `rewind` and then `play_pause`
- **THEN** the driver ends the rewind before it sends play/pause
