# Spec Delta

## REMOVED Requirements

### Requirement: Shuffle and repeat that the app does not list are refused
**Reason**: The Remote shows the 501 answer as an error that the user must close, and the user
can do nothing about it (ADR 0033).
**Migration**: See the requirement "Shuffle and repeat that the app does not list are accepted".

## ADDED Requirements

### Requirement: Shuffle and repeat that the app does not list are accepted
Shuffle and repeat, from the media player or from their selects, SHALL be answered with code 200
when the app does not list the command. The driver SHALL NOT send such a command to the Apple TV,
and the log SHALL have the info line
`[<name>] <command> not run: Not supported: The app does not support shuffle`, or with `repeat`
at its end. `<command>` is the command of the Remote, for example `select_option` for a select.

#### Scenario: A station without repeat
- **WHEN** a Remote sends `repeat` with `ALL` while an item plays whose app does not list repeat
- **THEN** it receives code 200, and the repeat mode of the Apple TV does not change
- **AND** the log has the info line
  `[<name>] repeat not run: Not supported: The app does not support repeat`

#### Scenario: The shuffle select
- **WHEN** a Remote sends `select_option` with `Songs` to the shuffle select while an item plays
  whose app does not list shuffle
- **THEN** it receives code 200, and the shuffle mode of the Apple TV does not change
