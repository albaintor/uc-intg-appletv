# Spec Delta

## REMOVED Requirements

### Requirement: Other bad values of a device are replaced
**Reason**: Its text and its only scenario name the Siri mode, which is removed (ADR 0038).
**Migration**: See the requirement "Other values that cannot be used take their default". The
behavior for the other values stays.

## ADDED Requirements

### Requirement: Other values that cannot be used take their default
When the driver reads a device, a name that is missing, not a text, longer than 255 characters
or not on one line SHALL be replaced by the identifier, and such a known identifier SHALL be
dropped. Any other value that cannot be used SHALL take its default: no address, no manual
address, the volume option on. A manual address without an address SHALL be turned off.

#### Scenario: A volume option that is not a boolean
- **WHEN** a device in `config.json` has the volume option `global_volume` with a text as value
- **THEN** the device loads with the volume option on and the log warns `[<name>] stored values that cannot be used were replaced or dropped: global_volume`

### Requirement: A stored Siri value of an earlier version is dropped
A device in `config.json` or in a backup can have the value `siri_mode` of an earlier version.
When the driver reads such a device, it SHALL drop the value, whatever it is, and SHALL NOT warn
about it. The next write of `config.json` SHALL have no `siri_mode`.

#### Scenario: A config.json of an earlier version
- **WHEN** a device in `config.json` has `siri_mode` with the value `mrp`
- **THEN** the device loads, the log has no warning for it, and the next write of `config.json`
  has no `siri_mode` for the device

#### Scenario: A backup of an earlier version
- **WHEN** the user restores a backup in which a device has `siri_mode`
- **THEN** the device is restored, and the stored device has no `siri_mode`
