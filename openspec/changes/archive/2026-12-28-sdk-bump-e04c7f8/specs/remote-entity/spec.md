# Spec Delta

## MODIFIED Requirements

### Requirement: Command names in send_cmd
A command name in `send_cmd` or `send_cmd_sequence` SHALL be a simple command of the driver, written
exactly, or a media player command id without a parameter, in any case. A name with the prefix
`remote.`, and a media player command that needs a parameter and that the Apple TV has a command
for, SHALL each be answered with code 400. For the prefix the text SHALL be
`Unsupported command: "<command>"`.

#### Scenario: A media player command id
- **WHEN** a Remote sends `send_cmd` with the command `Play_Pause`
- **THEN** the driver runs the media player command `play_pause`

#### Scenario: A command that needs a parameter
- **WHEN** a Remote sends `send_cmd` with the command `seek`
- **THEN** it receives code 400

#### Scenario: A command that needs a parameter and has no Apple TV command
- **WHEN** a Remote sends `send_cmd` with the command `join`, `set_group` or `group_volume`, in
  any case
- **THEN** it receives code 200, and nothing is sent to the Apple TV
