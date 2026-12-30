# Spec Delta

## ADDED Requirements

### Requirement: A device can have an AirPlay password
A device in `config.json` SHALL have the optional text field `airplay_password`. A device without
a password SHALL have no such field. The text SHALL be stored unchanged, with every character
that the user entered. A password that is not a text, is empty or is longer than 255 characters
SHALL be dropped, and the log line of replaced values SHALL name the field `airplay_password` and
never its value. A `null` value SHALL give no password, without a warning.

#### Scenario: A file of an earlier version
- **WHEN** a device in `config.json` has no `airplay_password`
- **THEN** the device loads without a password, and a later write adds no such field

#### Scenario: A stored password
- **WHEN** the setup stores a device with an AirPlay password
- **THEN** `config.json` has the password in `airplay_password` of that device

#### Scenario: A value that is not a text
- **WHEN** a device in `config.json` has `"airplay_password": 12`
- **THEN** the device loads without a password and the log warns
  `[<name>] stored values that cannot be used were replaced or dropped: airplay_password`

#### Scenario: A null value
- **WHEN** a device has `"airplay_password": null`
- **THEN** the device loads without a password and no warning is logged

### Requirement: The check of a device covers the AirPlay password
Before the driver stores a device that a setup or the network gave, it SHALL also check that an
AirPlay password of the device has 1 to 255 characters. A failed check SHALL give the reason
`the AirPlay password is empty or longer than 255 characters`, never the value.

#### Scenario: A password that is too long
- **WHEN** a setup gives a device whose AirPlay password has 256 characters
- **THEN** the check fails with `the AirPlay password is empty or longer than 255 characters`

### Requirement: Values found on the network keep the AirPlay password
When the driver stores values that it found on the network for a device, the device SHALL keep
its AirPlay password.

#### Scenario: A new address is found
- **WHEN** a connect finds a new address for a device with a stored AirPlay password
- **THEN** `config.json` has the new address and the same password
