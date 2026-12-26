# Spec Delta

## MODIFIED Requirements

### Requirement: Features and simple commands of the remote entity
The remote entity SHALL have the features `send_cmd`, `on_off` and `toggle`. Its simple commands
SHALL be 21 media player command names in upper case, followed by the 22 simple commands of the
media player (see `media-player`). With press-and-hold on, the entity SHALL also have the feature
`press_and_hold`.

#### Scenario: Press-and-hold on
- **WHEN** the driver starts with press-and-hold on
- **THEN** the remote entity has the features `send_cmd`, `on_off`, `toggle` and `press_and_hold`

### Requirement: The media player command names of the remote entity
The 21 media player command names of the remote entity SHALL be, in this order, `BACK`, `HOME`,
`VOLUME_UP`, `VOLUME_DOWN`, `MUTE`, `UNMUTE`, `MUTE_TOGGLE`, `CURSOR_UP`, `CURSOR_DOWN`,
`CURSOR_LEFT`, `CURSOR_RIGHT`, `CURSOR_ENTER`, `CHANNEL_UP`, `CHANNEL_DOWN`, `PREVIOUS`,
`PLAY_PAUSE`, `NEXT`, `MENU`, `STOP`, `GUIDE` and `CONTEXT_MENU`.

#### Scenario: The definition
- **WHEN** a Remote reads the entity definitions
- **THEN** the remote entity lists the simple commands `BACK`, `HOME`, `VOLUME_UP`,
  `VOLUME_DOWN`, `MUTE`, `UNMUTE`, `MUTE_TOGGLE`, `CURSOR_UP`, `CURSOR_DOWN`, `CURSOR_LEFT`,
  `CURSOR_RIGHT`, `CURSOR_ENTER`, `CHANNEL_UP`, `CHANNEL_DOWN`, `PREVIOUS`, `PLAY_PAUSE`, `NEXT`,
  `MENU`, `STOP`, `GUIDE`, `CONTEXT_MENU`
- **AND** then the 22 simple commands of the media player, in its order (see `media-player`)
