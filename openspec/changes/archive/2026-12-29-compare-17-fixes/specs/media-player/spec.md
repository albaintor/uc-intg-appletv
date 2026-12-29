# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Repeat and shuffle need something that plays`
- TO: `### Requirement: Repeat and shuffle need a command list`

## MODIFIED Requirements

### Requirement: Repeat and shuffle need a command list
While the driver has no command list from the Apple TV, `repeat` and `shuffle` SHALL give the
error `No command list from the Apple TV: repeat is not available` or
`No command list from the Apple TV: shuffle is not available` after the answer (see
`command-execution`), and the driver SHALL NOT send them. The driver has no list while nothing
plays, for a short time after the item changed, for an app that sends no list, and while MRP has
sent no list (not connected, or before its first update).

#### Scenario: Repeat while nothing plays
- **WHEN** nothing plays and the Remote sends `repeat` with `repeat: ALL`
- **THEN** the Remote gets `OK`, and the log has the error `No command list from the Apple TV: repeat is not available`

#### Scenario: Shuffle while nothing plays
- **WHEN** nothing plays and the Remote sends `shuffle` with `shuffle: true`
- **THEN** the Remote gets `OK`, and the log has the error `No command list from the Apple TV: shuffle is not available`

#### Scenario: Shuffle while the app of the item sends no command list
- **WHEN** an item plays, the driver has no command list for it, and the Remote sends `shuffle` with `shuffle: true`
- **THEN** the Remote gets `OK`, and the log has the error `No command list from the Apple TV: shuffle is not available`
