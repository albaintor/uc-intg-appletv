# Spec Delta

## ADDED Requirements

### Requirement: A pairing is not started with an Apple TV that allows only its home
When the found Apple TV announces that `Allow Access` in its AirPlay settings is
`Only People Sharing This Home`, a pairing SHALL NOT start. The setup SHALL end with
`AUTHORIZATION_ERROR` and the text
`The Apple TV allows only people of its home. Change "Allow Access" in its AirPlay settings and try again.`
The page `Connecting to <name>` SHALL NOT show, and nothing SHALL be stored. The log SHALL warn
`pairing not started: <name> allows only people of its home`.

#### Scenario: A new Apple TV announces the setting
- **WHEN** the user chooses a found Apple TV that announces the setting
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and the text, no PIN page and no password
  page shows, and nothing is stored

#### Scenario: Pair a device again
- **WHEN** the user starts `Pair a device again` for a device whose Apple TV announces the
  setting in the search of that action
- **THEN** the setup ends with the same kind and text, and the device keeps its stored pairing

#### Scenario: The setting was changed and the setup starts again
- **GIVEN** a setup ended with this text
- **WHEN** the user changes the setting on the Apple TV and starts the setup again
- **THEN** the new search reads the value again, and the pairing starts

### Requirement: A pairing that is refused for home-only access has the same text
When the start of a pairing fails because the Apple TV allows only people of its home, for an
Apple TV that did not announce the setting, the setup SHALL end with `AUTHORIZATION_ERROR` and
the text of the requirement
`A pairing is not started with an Apple TV that allows only its home`. The driver SHALL NOT try
the start again. The log SHALL warn `pairing failed: <error>`. This is an exception to the
requirement `Other pairing failures have their own texts`.

#### Scenario: The setting is on and was not announced
- **WHEN** the Apple TV refuses the start of the pairing because of the setting
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and the text, and nothing is stored

#### Scenario: After a wrong PIN
- **GIVEN** the user entered a wrong PIN in this setup
- **WHEN** the start of the next pairing is refused because of the setting
- **THEN** the setup ends with the text at once, and the start is not tried again

### Requirement: A device whose Apple TV allows only its home is marked
The list of configured devices in the setup SHALL show a device as
`! <name> (<key>): Change Allow Access on the Apple TV` when the Apple TV refused the last MRP
connect of the device because it allows only people of its home. A device that also has the mark
`Pair again` or `AirPlay password needed` SHALL show that mark, not this one. An own action
SHALL have the first marked device selected.

#### Scenario: The setting is turned on after the setup
- **GIVEN** two configured devices
- **WHEN** the Apple TV of one refuses the MRP connect because of the setting
- **THEN** the device list of `Configure a device` shows
  `! <name> (<key>): Change Allow Access on the Apple TV` with that device selected

#### Scenario: Two marks
- **WHEN** a device has this mark and the mark `AirPlay password needed`
- **THEN** the device list shows `! <name> (<key>): AirPlay password needed`

### Requirement: The mark for home-only access ends
The mark SHALL end when MRP connects, when an MRP connect ends with an AirPlay password error,
when a setup or a restore stores another pairing, address or identifiers for the device, when
the device is removed, and after a panic of the device. A disconnect and a new MRP try SHALL
keep the mark.

#### Scenario: The setting is changed
- **WHEN** the user changes the setting on the Apple TV, a Remote asks for the marked device,
  and MRP connects
- **THEN** the mark is gone

#### Scenario: The setting stays
- **WHEN** a Remote asks for the marked device and the Apple TV refuses the MRP connect again
- **THEN** the mark stays the whole time

#### Scenario: The device is removed
- **WHEN** the marked device is removed
- **THEN** the mark is gone

### Requirement: The configure page says that Allow Access blocks the media info
While the device has the mark `Change Allow Access on the Apple TV`, the page `Configure <name>`
SHALL show the text
`The Apple TV allows only people of its home. Change "Allow Access" in its AirPlay settings to get media info, volume and outputs.`
as its first field. A device without the mark SHALL NOT show it, and a device that also has the
mark `AirPlay password needed` SHALL show only the text of that mark.

#### Scenario: Only one configured device
- **WHEN** only one device is configured, it is marked, and the user opens `Configure a device`
- **THEN** the page `Configure <name>` shows the text

#### Scenario: Not marked
- **WHEN** the user opens `Configure a device` for a device without the mark
- **THEN** the page does not show the text

#### Scenario: Two marks
- **WHEN** the user opens `Configure a device` for a device with both marks
- **THEN** the page shows `The Apple TV asks for an AirPlay password.` and not this text
