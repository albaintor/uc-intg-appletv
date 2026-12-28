# Spec Delta

## MODIFIED Requirements

### Requirement: Playback commands of the media player
`play_pause`, `stop`, `next`, `previous` and `seek` SHALL go to the Apple TV as they are, with
`seek` at the position in seconds; `play_pause` can press its key instead (see the Play/Pause
key requirement). `fast_forward` and `rewind` SHALL run until the matching end command, or until
a playback command ends them (see `command-execution`). `repeat` SHALL set `OFF`, `ALL` or `ONE`,
and `shuffle` SHALL set shuffle by songs or off. Both can be refused (see `command-execution`).

#### Scenario: Shuffle on
- **WHEN** the Remote sends `shuffle` with `shuffle: true`
- **THEN** the driver sets shuffle by songs on the Apple TV

## ADDED Requirements

### Requirement: play_pause presses the Play/Pause key when nothing plays
With the play/pause option of the device on, while the Apple TV reports that nothing plays (no
playback state, no title and no command of an app), `play_pause` of the media player and
`PLAY_PAUSE` of the remote entity SHALL press the Play/Pause key one time and SHALL NOT send the
play/pause media command. In every other case, and with the option off, they SHALL send the
media command.

#### Scenario: Nothing plays
- **GIVEN** the option is on and the Apple TV reported that nothing plays
- **WHEN** the Remote sends `play_pause`
- **THEN** the Apple TV gets one press of the Play/Pause key and no play/pause media command

#### Scenario: A paused item
- **GIVEN** the option is on and the Apple TV reported a paused item
- **WHEN** the Remote sends `play_pause`
- **THEN** the Apple TV gets the play/pause media command, and the Play/Pause key is not pressed

#### Scenario: The option is off
- **GIVEN** the option is off and the Apple TV reported that nothing plays
- **WHEN** the Remote sends `play_pause`
- **THEN** the Apple TV gets the play/pause media command

#### Scenario: The remote entity
- **GIVEN** the option is on and the Apple TV reported that nothing plays
- **WHEN** the Remote sends `send_cmd` with `PLAY_PAUSE` to the remote entity
- **THEN** the Apple TV gets one press of the Play/Pause key
