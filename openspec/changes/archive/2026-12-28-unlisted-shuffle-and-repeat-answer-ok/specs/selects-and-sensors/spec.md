# Spec Delta

## MODIFIED Requirements

### Requirement: Select commands
A select SHALL take `select_option`, `select_first`, `select_last`, `select_next` and
`select_previous`. `select_next` without a current option SHALL take the first option, and
`select_previous` the last. At the end of the list, they SHALL wrap around unless `cycle` is
`false`. A select command is answered as each entity command is, and the shuffle and repeat
selects are not sent when the app does not list them (see `command-execution`).

#### Scenario: Next without a current option
- **WHEN** a select has no current option and the Remote sends `select_next`
- **THEN** the driver selects the first option
