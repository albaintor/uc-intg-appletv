# Spec Delta

## MODIFIED Requirements

### Requirement: Volume features are always listed
The media player SHALL list its five volume features for every Apple TV, also one that reports that
it cannot change the volume. The list SHALL NOT change while the driver runs. Whether volume
control works shows in the volume control sensor (see `selects-and-sensors`). While it does not
work, `volume` and a command that sets mute SHALL give the error
`Volume control is not available on this Apple TV` after the answer, and a command that presses
a volume key or the Mute key SHALL send the key.

#### Scenario: HDMI without volume control
- **WHEN** the Apple TV reports that it cannot change the volume of the TV or receiver
- **THEN** the media player keeps its volume features

#### Scenario: A volume command without volume control
- **WHEN** the Remote sends `volume` with `volume: 30` and the Apple TV cannot change the volume
- **THEN** the Remote gets `OK`, and the log has the error `Volume control is not available on this Apple TV`

### Requirement: Volume commands of the media player
`volume` SHALL set the volume of the Apple TV in percent. With the device option to change the
volume on all connected devices, it SHALL also set each other AirPlay output of the group to the
same level. `volume_up` and `volume_down` SHALL press the volume keys. `mute` and `unmute` SHALL
set mute. `mute_toggle` SHALL unmute when the last known mute state is on, and mute otherwise,
except when it presses the Mute key (see the Mute key requirement).

#### Scenario: Volume with a speaker group
- **GIVEN** the option to change the volume on all connected devices is on, and a speaker plays with the Apple TV
- **WHEN** the Remote sends `volume` with `volume: 40`
- **THEN** the Apple TV and the speaker are set to 40 percent

## ADDED Requirements

### Requirement: mute_toggle presses the Mute key when the Apple TV cannot set mute
While the Apple TV has reported volume capabilities that do not include mute, for example with
audio over HDMI-CEC, `mute_toggle` of the media player and `MUTE_TOGGLE` of the remote entity
SHALL press the Mute key one time and SHALL NOT set mute. `mute` and `unmute` SHALL still set
mute. On a new connection without known capabilities, `mute_toggle` SHALL first wait at most 1 s
for them. Without capabilities after that, or with mute in them, it SHALL set mute.

#### Scenario: Mute toggle with HDMI-CEC
- **GIVEN** the Apple TV reported volume capabilities without mute
- **WHEN** the Remote sends `mute_toggle`
- **THEN** the Apple TV gets one press of the Mute key and no set mute

#### Scenario: Two toggles in one command
- **GIVEN** the Apple TV reported volume capabilities without mute
- **WHEN** the Remote sends a sequence with `MUTE_TOGGLE` two times to the remote entity
- **THEN** the Apple TV gets two presses of the Mute key

#### Scenario: Mute with HDMI-CEC
- **GIVEN** the Apple TV reported volume capabilities without mute
- **WHEN** the Remote sends `mute`
- **THEN** the driver sets mute, and the Mute key is not pressed

#### Scenario: The capabilities are not known
- **WHEN** the Apple TV has not reported its volume capabilities, the connection is older than 1 s, and the Remote sends `mute_toggle`
- **THEN** the driver sets mute at once, and the Mute key is not pressed

#### Scenario: The capabilities come during the wait
- **GIVEN** a new connection on which the Apple TV has not reported its volume capabilities
- **WHEN** the Remote sends `mute_toggle`, and the Apple TV reports capabilities without mute 300 ms later
- **THEN** the Apple TV gets one press of the Mute key after that report, and no set mute

#### Scenario: No capabilities during the wait
- **GIVEN** a new connection on which the Apple TV has not reported its volume capabilities
- **WHEN** the Remote sends `mute_toggle`, and the Apple TV reports no capabilities for 1 s
- **THEN** the driver sets mute after 1 s, and the Mute key is not pressed

#### Scenario: The Apple TV can set mute
- **GIVEN** the Apple TV reported volume capabilities with mute
- **WHEN** the Remote sends `mute_toggle`
- **THEN** the driver sets mute, and the Mute key is not pressed

### Requirement: No muted attribute while the Apple TV does not report mute
While the Apple TV has reported volume capabilities that do not include mute, the media player
SHALL leave the `muted` attribute out of its updates, so the Remote keeps what it has. A press
of the Mute key SHALL NOT change `muted`. The driver SHALL NOT guess the mute state. When the
Apple TV reports capabilities that include mute, `muted` SHALL be the value that the Apple TV
reports.

#### Scenario: A toggle with HDMI-CEC
- **GIVEN** the Apple TV reported volume capabilities without mute
- **WHEN** the Remote sends `mute_toggle` and the key press succeeds
- **THEN** the driver sends no `muted` attribute

#### Scenario: The Apple TV reports a mute value with HDMI-CEC
- **GIVEN** the Apple TV reported volume capabilities without mute
- **WHEN** the Apple TV reports `muted` false with a volume change
- **THEN** the media player update has no `muted` attribute

#### Scenario: The capabilities get mute
- **GIVEN** the Apple TV reported volume capabilities without mute
- **WHEN** the Apple TV reports capabilities with mute and `muted` false
- **THEN** the media player update has `muted` false
