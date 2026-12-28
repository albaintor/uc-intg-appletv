# Spec Delta

## ADDED Requirements

### Requirement: The play/pause option is in the advanced setup
With the advanced setup, the device page and the options page SHALL show the checkbox
`When nothing plays, play/pause goes to the app on the screen` (`play_pause_key`) after the Siri
protocol. It SHALL be on for a new device. A page that does not show it SHALL keep its value.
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
