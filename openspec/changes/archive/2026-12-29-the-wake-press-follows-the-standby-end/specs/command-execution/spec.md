## ADDED Requirements

### Requirement: A command that wakes the Remote is sent in full in each order
When the driver finds a standby of the last Remote together with its end and with a command that
came after that end, it SHALL send that command in full, also while the Apple TV is connected, and
in each order in which it handles the standby and the command. It SHALL NOT end the run or the
hold of that command as one from before the standby: a command that came after the end is not
a command from before the standby (see "A standby found with its end keeps the commands that
wait").

#### Scenario: A repeat that wakes the Remote is handled before the standby
- **GIVEN** the Apple TV is connected, and the driver was suspended with the Remote
- **WHEN** the driver finds `enter_standby`, `exit_standby` and a `send_cmd` with `repeat: 5` at
  once, and handles the command first
- **THEN** all 5 presses are sent, and the log has no line `[<name>] send_cmd stopped` and no line
  `[<name>] send_cmd not sent: stopped`

#### Scenario: A sequence that wakes the Remote is handled before the standby
- **GIVEN** the Apple TV is connected, and the driver was suspended with the Remote
- **WHEN** the driver finds `enter_standby`, `exit_standby` and a `send_cmd_sequence` with 3
  presses at once, and handles the command first
- **THEN** all 3 presses are sent

#### Scenario: A held button that wakes the Remote is handled before the standby
- **GIVEN** press-and-hold is on, the Apple TV is connected, and the driver was suspended with
  the Remote
- **WHEN** the driver finds `enter_standby`, `exit_standby` and the hold of a volume button at
  once, and handles the hold first
- **THEN** the volume repeats until the release of the button

#### Scenario: A command after the standby was handled
- **GIVEN** the driver found a standby together with its end and ended the runs that send
- **WHEN** a `send_cmd` with `repeat: 5` comes
- **THEN** all 5 presses are sent
