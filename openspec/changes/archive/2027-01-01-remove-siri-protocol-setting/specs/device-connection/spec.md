# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Commands and Siri in Auto wait at most 0.5 s for the MRP join`
- TO: `### Requirement: Commands and Siri wait at most 0.5 s for the MRP join`

## MODIFIED Requirements

### Requirement: Commands and Siri wait at most 0.5 s for the MRP join
While MRP joins after a connect with Companion only, a command, and a Siri start, SHALL wait for
MRP at most 0.5 s from the start of the join, and then run with the protocols
that are open. A failed join SHALL log a line that starts with
`[<name>] MRP did not connect: <error>.` and ends with the MRP line of
`A connection can have only one protocol`, and clear the MRP state, as a connect without MRP does.

#### Scenario: MRP is slow
- **GIVEN** Companion connected and MRP joins
- **WHEN** a command comes and MRP is still not open after 0.5 s
- **THEN** the command runs over Companion
