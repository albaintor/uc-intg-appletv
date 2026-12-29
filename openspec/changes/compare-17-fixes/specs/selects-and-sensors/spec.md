# Spec Delta

## MODIFIED Requirements

### Requirement: Errors of a select command
After the answer, an option that is not in the list, and `select_next` or `select_previous` at the
end of the list with `cycle` set to `false`, SHALL give the error `Invalid option`. A command for a
select without options SHALL give `No options available`, and a chapter for which the Apple TV
reports no start time `Chapter has no start`. The repeat and shuffle selects and the audio output
select SHALL give the errors of the matching media player commands (see `media-player`).

#### Scenario: Next at the end with cycle false
- **WHEN** the current option is the last and the Remote sends `select_next` with `cycle: false`
- **THEN** the Remote gets `OK`, nothing changes, and the log has the error `Invalid option`

#### Scenario: An option that is not in the list
- **WHEN** the Remote sends `select_option` with an option that the select does not have
- **THEN** the Remote gets `OK`, nothing changes, and the log has the error `Invalid option`

#### Scenario: A select without options
- **WHEN** the Remote sends `select_first` to a select with no options
- **THEN** the Remote gets `OK`, nothing changes, and the log has the error `No options available`

#### Scenario: Repeat while nothing plays
- **WHEN** nothing plays and the Remote sends `select_option` with `All` to the repeat select
- **THEN** the Remote gets `OK`, nothing changes, and the log has the error `No command list from the Apple TV: repeat is not available`

#### Scenario: An output group before the output id is known
- **WHEN** the Apple TV has not reported its own output id yet, and the Remote selects an entry of the audio output select
- **THEN** the Remote gets `OK`, nothing changes, and the log has the error `Output id of the Apple TV is not known`

#### Scenario: A chapter without a start
- **WHEN** the Remote selects a chapter for which the Apple TV reports no start time
- **THEN** the Remote gets `OK`, nothing changes, and the log has the error `Chapter has no start`
