# Spec Delta

## REMOVED Requirements

### Requirement: Voice assistant entity
**Reason**: The state of the entity depended on the Siri mode, which is removed (ADR 0038).
**Migration**: See the requirement "State of the voice assistant entity".

### Requirement: A session without its protocol has fixed texts
**Reason**: Two of its texts were for the Siri mode MRP only, which is removed (ADR 0038).
**Migration**: See the requirement "A session without a protocol has fixed texts".

### Requirement: Siri mode
**Reason**: Each Apple TV had the setting `Siri protocol` with a second value, MRP only, to find
errors. The value is not needed anymore (ADR 0038).
**Migration**: Siri starts as the value Auto did, see the requirement "Siri starts over
Companion". A device that was set to MRP only needs no step in the setup.

## ADDED Requirements

### Requirement: State of the voice assistant entity
Each Apple TV SHALL have one voice assistant entity with no features and the audio format PCM,
signed 16 bit, mono, 16 kHz. The entity SHALL be `UNAVAILABLE` while the device is not available
(see `remote-presence`), `ON` while Companion or MRP is connected, and `OFF` while connected with
neither of them. Siri off in the Apple TV settings SHALL NOT change the state.

#### Scenario: Connected with Companion
- **WHEN** an Apple TV is connected over Companion
- **THEN** its voice assistant entity is `ON`

#### Scenario: Connected with MRP only
- **WHEN** an Apple TV is connected over MRP and Companion did not connect
- **THEN** its voice assistant entity is `ON`

#### Scenario: Connected without a protocol
- **WHEN** an Apple TV has a connection without Companion and without MRP
- **THEN** its voice assistant entity is `OFF`

### Requirement: A session without a protocol has fixed texts
When no connect runs and neither Companion nor MRP is connected, the text SHALL be
`Siri needs Companion or MRP`. After a pairing error, the text SHALL be the pairing text (see
`command-execution`). When the connect that the session waits for fails, the text SHALL be that
of a missing connection, and the log SHALL warn `[<name>] Siri failed: <error>`.

#### Scenario: No protocol
- **WHEN** a session starts for an Apple TV that has a connection without Companion and without
  MRP, and no connect runs
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text `Siri needs Companion or MRP`

#### Scenario: No connection
- **WHEN** a session starts while a pairing error keeps a connect from starting, or the connect
  that the session waits for fails
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the pairing text after a pairing error
  (see `command-execution`), else the text of a missing connection
- **AND** when the connect failed, the log has the warning `[<name>] Siri failed: <error>`

### Requirement: Siri starts over Companion
Siri SHALL start over Companion, as the iPhone remote does, and over MRP only when Companion is
not connected. A Siri start SHALL wait for the MRP join as a command does (see
`device-connection`). The setup SHALL have no option for the protocol of Siri.

#### Scenario: With Companion
- **WHEN** a session starts for an Apple TV that is connected over Companion
- **THEN** Siri starts over Companion

#### Scenario: Without Companion
- **WHEN** a session starts for an Apple TV that is connected over MRP and not over Companion
- **THEN** Siri starts over MRP

## MODIFIED Requirements

### Requirement: A session needs a connection
A voice session SHALL start a connect when the Apple TV is not connected, and Siri SHALL start when
the connect has ended. When no connect runs and neither Companion nor MRP is connected, the
session SHALL end at once with the code `SERVICE_UNAVAILABLE`. It SHALL also end with this code
when neither of them is connected after the connect. A pairing that is not valid SHALL give its
error text (see `command-execution`).

#### Scenario: The voice button while the Remote is in standby
- **WHEN** the user presses the voice button and the Remote leaves standby
- **THEN** the driver connects and starts Siri when the connect has ended
