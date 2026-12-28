# Spec Delta

## MODIFIED Requirements

### Requirement: Playback commands of the media player
`play_pause`, `stop`, `next`, `previous` and `seek` SHALL go to the Apple TV as they are, with
`seek` at the position in seconds; `play_pause` can press its key instead (see the Play/Pause
key requirement). `fast_forward` and `rewind` SHALL run until the matching end command, or until
a playback command ends them (see `command-execution`). `repeat` SHALL set `OFF`, `ALL` or `ONE`,
and `shuffle` SHALL set shuffle by songs or off. An app may not list them (see
`command-execution`).

#### Scenario: Shuffle on
- **WHEN** the Remote sends `shuffle` with `shuffle: true`
- **THEN** the driver sets shuffle by songs on the Apple TV
