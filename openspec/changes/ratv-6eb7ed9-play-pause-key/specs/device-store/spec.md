# Spec Delta

## ADDED Requirements

### Requirement: A device without the play/pause option has it on
A device in `config.json` or in a backup without the field `play_pause_key` SHALL load with the
play/pause option on, without a warning. A value of the field that is not `true` or `false`
SHALL take the default, on, and SHALL be logged as a replaced value. The driver SHALL write the
field for every device.

#### Scenario: A file of an older version
- **WHEN** a device in `config.json` has no `play_pause_key`
- **THEN** the device loads with the play/pause option on and no warning is logged

#### Scenario: A value that cannot be used
- **WHEN** a device in `config.json` has `"play_pause_key": "no"`
- **THEN** the device loads with the play/pause option on and the log warns `[<name>] stored values that cannot be used were replaced or dropped: play_pause_key`
