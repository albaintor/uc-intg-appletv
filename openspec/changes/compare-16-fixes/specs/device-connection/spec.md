# Spec Delta

## MODIFIED Requirements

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
  `MRP: artist, album, some images, volume state, mute, outputs, languages, chapters, Up Next, seek, stop, shuffle, repeat, playback speed, like and dislike are not available`,
  and the driver connects MRP again

#### Scenario: Companion closes
- **WHEN** Companion closes and MRP stays open
- **THEN** the power state becomes unknown, the log line ends with the Companion line,
  `Companion: power, apps, accounts, swipes, captions toggle, Control Center, Guide, channel keys and Screensaver are not available`,
  and the driver connects Companion again
