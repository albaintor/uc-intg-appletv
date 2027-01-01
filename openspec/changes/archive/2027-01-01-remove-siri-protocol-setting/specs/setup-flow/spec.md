# Spec Delta

## MODIFIED Requirements

### Requirement: The device page follows the PIN of a new device
After the PIN of a new device, the page `Apple TV settings` SHALL show the checkbox
`Change volume on all connected devices` (`global_volume`, on for a new device). With the
advanced setup it SHALL also show the IP address field (`address`), filled only with an
entered address. A field that the page does not show SHALL keep its value.

#### Scenario: Normal setup
- **WHEN** a user pairs a new Apple TV without the advanced setup
- **THEN** the device page has only the volume checkbox

### Requirement: Configure a device searches and shows the options page
`Configure a device` SHALL show `Searching for Apple TV devices` during a search, and then the
page `Configure <name>`, with the dropdown `Apple TV on the network`, the volume option, and with
the advanced setup the address. Apple TVs of other configured devices SHALL be hidden. When the
user chooses another Apple TV, the device SHALL take its identifiers and keep its name and key,
and the log SHALL say `linked to`.

#### Scenario: Another Apple TV after a tvOS update
- **WHEN** the user chooses a found Apple TV that is not the one of the device
- **THEN** the device takes the identifiers of that Apple TV, keeps its name and key, and the log says `linked to`

### Requirement: A first setup and a reset keep matching devices
A first setup and a reset SHALL replace all configured devices, but only when an Apple TV is
paired; an abort SHALL keep them. A paired Apple TV of a configured device SHALL keep the key,
name, volume option and unknown fields of that device, so its entity ids stay.

#### Scenario: An aborted reset
- **WHEN** the user starts a reset and aborts at the PIN page
- **THEN** all configured devices stay

#### Scenario: A reset that pairs a configured Apple TV
- **WHEN** a reset pairs the Apple TV of a configured device
- **THEN** that device keeps its key and its options, and the other devices are removed

### Requirement: The play/pause option is in the advanced setup
With the advanced setup, the device page and the options page SHALL show the checkbox
`When nothing plays, play/pause goes to the app on the screen` (`play_pause_key`) after the volume
option. It SHALL be on for a new device. A page that does not show it SHALL keep its value.
When a setup changes the value, the device SHALL connect again, so that the new value is used.

#### Scenario: A new device
- **WHEN** a user pairs a new Apple TV without the advanced setup
- **THEN** the device is stored with the play/pause option on

#### Scenario: The option is turned off
- **GIVEN** a configured device with the play/pause option on
- **WHEN** the user unticks the checkbox on the options page of the advanced setup
- **THEN** the device is stored with the option off, and the driver connects to the Apple TV again

#### Scenario: Configure without the advanced setup
- **GIVEN** a configured device with the play/pause option off
- **WHEN** the user configures the device without the advanced setup
- **THEN** the options page has no play/pause checkbox, and the option stays off
