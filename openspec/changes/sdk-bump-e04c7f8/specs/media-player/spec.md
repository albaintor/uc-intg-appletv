# Spec Delta

## MODIFIED Requirements

### Requirement: Unknown and unsupported media player commands
A simple command that the driver does not have SHALL be answered with code 501 and the text
`Unknown command: "<command>"`. The digits, the color keys, `info`, `record`, `my_recordings`,
`live`, `eject`, `open_close`, `settings`, `clear_playlist`, the speaker group commands,
`transfer_playback`, and a repeat mode that the driver does not know, SHALL be answered with
code 200, send nothing to the Apple TV and be logged at debug level (see `command-execution`).

#### Scenario: An unknown simple command
- **WHEN** the Remote sends the command id `MY_MENU` to the media player
- **THEN** it gets code 501 with the text `Unknown command: "MY_MENU"`

#### Scenario: A command without an Apple TV command
- **WHEN** the Remote sends the command id `info` to the media player
- **THEN** it gets code 200, and nothing is sent to the Apple TV

#### Scenario: A digit
- **WHEN** the Remote sends one of the command ids `digit_0` to `digit_9` to the media player
- **THEN** it gets code 200, and nothing is sent to the Apple TV

#### Scenario: A speaker group command
- **WHEN** the Remote sends `join`, `unjoin`, `set_group`, `group_volume`, `group_volume_up`,
  `group_volume_down`, `group_mute`, `group_unmute` or `group_mute_toggle` to the media player,
  with the parameters that the Integration API asks for
- **THEN** it gets code 200, and nothing is sent to the Apple TV

#### Scenario: A playback transfer
- **WHEN** the Remote sends `transfer_playback` to the media player
- **THEN** it gets code 200, and nothing is sent to the Apple TV
