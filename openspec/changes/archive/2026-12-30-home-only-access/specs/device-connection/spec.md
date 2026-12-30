# Spec Delta

## ADDED Requirements

### Requirement: A refusal for home-only access stops the missing-protocol tries
An access refusal is an MRP connect that fails because `Allow Access` in the AirPlay settings of
the Apple TV is `Only People Sharing This Home`. After an access refusal the driver SHALL stop
the missing-protocol tries, keep the Companion connection, and mark the device (see
`setup-flow`). The status SHALL stay connected. This is an exception to the requirements
`Companion connects first and MRP joins after it` and
`Missing protocols are tried again with growing waits`.

#### Scenario: The MRP join is refused
- **GIVEN** Companion connected and MRP joins
- **WHEN** the MRP connect fails with an access refusal
- **THEN** the status stays connected, the keys and the power commands work, no missing protocol
  is tried, and the device is marked

#### Scenario: A later try is refused
- **GIVEN** a device that is connected with Companion only and tries MRP with growing waits
- **WHEN** a try fails with an access refusal
- **THEN** the tries stop, and the device is marked

### Requirement: MRP is tried again after an access refusal at a connect and when a Remote asks
After an access refusal the driver SHALL make no MRP connect until the device starts a new connect,
a Remote asks for the device, a setup stores an AirPlay password for it, or a setup or a restore
stores another AirPlay password, pairing, address or identifiers for it. Then MRP SHALL be tried
again, and an access refusal SHALL stop the tries again. A command that finds the end of a standby
counts as a Remote that asks.

#### Scenario: A Remote wakes and the setting stays
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** a Remote asks for the device, for example after its standby
- **THEN** one MRP try starts, the same refusal stops the tries again, and Companion stays
  connected

#### Scenario: The setting is changed
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the user changes the setting on the Apple TV, and a Remote asks for the device
- **THEN** MRP connects

#### Scenario: The connection is lost and comes back
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the connection is lost and the device connects again on its own
- **THEN** that connect tries MRP

#### Scenario: An AirPlay password is stored
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the user stores an AirPlay password for the device in the setup
- **THEN** one MRP try starts with that password

#### Scenario: No Remote asks
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the connection stays open and no Remote asks for the device
- **THEN** no MRP connect starts

### Requirement: An access refusal is logged once per refusal
An access refusal that stops the tries and is not the end of an MRP join SHALL log one warning
that names the device, the error, what the Remote does not show without MRP, and that
`Allow Access` in the AirPlay settings of the Apple TV must be changed. After a failed MRP join,
the warning of the join has the error, and the driver SHALL log one info line that names the
device and the setting. While no MRP connect is made, no line SHALL repeat.

#### Scenario: The MRP join is refused
- **WHEN** the MRP join fails with an access refusal
- **THEN** the log has the warning of the failed join with the error, and one info line that
  names the setting

#### Scenario: A later try is refused
- **WHEN** a missing-protocol try that is not the join fails with an access refusal
- **THEN** the log has one warning that names the error and the setting

#### Scenario: No tries
- **WHEN** the device stays connected with Companion only for an hour and no Remote asks
- **THEN** the log has no new line about the setting

### Requirement: An access refusal without Companion is a failed connect
When a connect of the device ends with an access refusal and without a Companion connection, the
driver SHALL handle it as a failed connect: the status and the wait before the next connect
follow the rules of a failed connect, and the device SHALL be marked.

#### Scenario: Only MRP can be reached
- **WHEN** Companion cannot connect and the MRP connect fails with an access refusal
- **THEN** the log has one warning that names the setting and the line of the failed connect,
  the next connect follows after its wait, and the device is marked

#### Scenario: Only the AirPlay service is known
- **GIVEN** the driver knows only the AirPlay service of the device from its last connect
- **WHEN** the connect there fails with an access refusal, and the search finds no Companion
  service
- **THEN** the connect ends as for a device that is not found, and the device is marked
