# Spec Delta

## MODIFIED Requirements

### Requirement: Commands and Siri in Auto wait at most 0.5 s for the MRP join
While MRP joins after a connect with Companion only, a command, and a Siri start in the Siri mode
Auto, SHALL wait for MRP at most 0.5 s from the start of the join, and then run with the protocols
that are open. A failed join SHALL log a line that starts with
`[<name>] MRP did not connect: <error>.` and ends with the MRP line of
`A connection can have only one protocol`, and clear the MRP state, as a connect without MRP does.

#### Scenario: MRP is slow
- **GIVEN** Companion connected and MRP joins
- **WHEN** a command comes and MRP is still not open after 0.5 s
- **THEN** the command runs over Companion

### Requirement: A connection can have only one protocol
A connection SHALL count as connected with only Companion or only MRP open. The driver SHALL log
what is missing, as `[<name>] not connected: <features>` at a connect, or as
`[<name>] Mrp closed. <features>` or `[<name>] Companion closed. <features>` when one protocol
closes, with `: <error>` after `closed` when the close has a reason. It SHALL clear the state that
came from the closed protocol, and connect the missing protocol again while the other stays open.

#### Scenario: MRP closes
- **GIVEN** both protocols are open
- **WHEN** MRP closes and Companion stays open
- **THEN** the status stays connected, the volume and the outputs are cleared, the log line ends
  with the MRP line,
  `MRP: volume state, mute, outputs, languages, chapters, Up Next, seek, stop, shuffle, repeat, playback speed, like and dislike are not available`,
  and the driver connects MRP again

#### Scenario: Companion closes
- **WHEN** Companion closes and MRP stays open
- **THEN** the power state becomes unknown, the log line ends with the Companion line,
  `Companion: power, apps, accounts, swipes, captions toggle, Control Center, Guide, channel keys and Screensaver are not available`,
  and the driver connects Companion again
