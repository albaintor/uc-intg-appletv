# Spec Delta

## MODIFIED Requirements

### Requirement: The backup is the device list with the pairing keys
The backup is an item of the advanced setup menu (see `setup-flow`). The backup page SHALL show the
configured devices in a text field as the JSON list of `config.json`, with the pairing keys, the
AirPlay passwords and the options of each device, and with the note
`To back up, copy the text in the field below and keep it safe: it holds the pairing keys and the AirPlay passwords.`
Confirming the page SHALL change nothing. The log level SHALL NOT be part of the backup.

#### Scenario: A backup
- **WHEN** the user chooses the backup in the menu and confirms the page
- **THEN** the page showed the devices with their `id`, `key`, `credentials` and `siri_mode`, and the configured devices are unchanged

#### Scenario: A device with an AirPlay password
- **WHEN** the user opens the backup page and a device has a stored AirPlay password
- **THEN** the device in the text field has `airplay_password`, and a restore of that text stores
  the password again
