# Spec Delta

## MODIFIED Requirements

### Requirement: A new pairing, address or identifiers connect again
When a wanted device gets another pairing, credentials, address, set of identifiers or
play/pause option, the driver SHALL log `[<name>] configuration changed, reconnecting` and
connect again at once with the new values. Waiting commands and Siri starts from before are
dropped (see `command-execution`, `siri-voice`). A device that is not wanted uses the new values
at its next connect. A new play/pause option alone SHALL NOT end the pairing error status.

#### Scenario: The device is paired again
- **GIVEN** the device is connected and a Remote uses it
- **WHEN** a setup stores new credentials for it
- **THEN** the driver closes the connection and connects with the new credentials at once

#### Scenario: The play/pause option changes
- **GIVEN** the device is connected and a Remote uses it
- **WHEN** a setup stores another play/pause option for it
- **THEN** the driver logs `[<name>] configuration changed, reconnecting` and connects again at once

#### Scenario: The play/pause option changes with a pairing error
- **GIVEN** the device has the pairing error status
- **WHEN** a setup stores another play/pause option for it
- **THEN** the status stays and the driver does not connect
