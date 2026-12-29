# Spec Delta

## MODIFIED Requirements

### Requirement: Media player features
The media player SHALL have up to 35 features, in this order: the playback and media features
`on_off`, `toggle`, `play_pause`, `stop`, `next`, `previous`, `fast_forward`, `rewind`, `seek`,
`repeat`, `shuffle`, `media_duration`, `media_position`, `media_title`, `media_artist`,
`media_album`, `media_image_url` and `media_type`, then the control features, then the volume
features. `on`, `off` and `toggle` SHALL work as for the remote entity (see `remote-entity`).
Press-and-hold can add one more.

#### Scenario: Definition of the media player
- **WHEN** a Remote reads the available entities at the start of the driver, with press-and-hold
  off
- **THEN** the media player has the 35 features, starting with `on_off` and ending with `unmute`,
  and no `search_media` feature

### Requirement: Media player control features
After the playback and media features, the media player SHALL have the control features `home`,
`menu`, `context_menu`, `guide`, `dpad`, `channel_switcher`, `select_source`,
`select_sound_mode`, `audio_track`, `subtitle`, `play_media` and `browse_media`, and last the
volume features that it lists, in the order `volume`, `volume_up_down`, `mute_toggle`, `mute` and
`unmute`.

#### Scenario: Browse is offered
- **WHEN** a Remote reads the definition of the media player
- **THEN** its features include `browse_media` and `play_media`

### Requirement: The press-and-hold feature of the media player
With press-and-hold on (see `press-and-hold`), the media player SHALL have the feature
`press_and_hold` as the last feature, after all the features that it lists. With it off, the
media player SHALL NOT have this feature.

#### Scenario: Press-and-hold on
- **WHEN** the driver starts with press-and-hold on
- **THEN** the media player has its 35 features and then, as the last feature, `press_and_hold`

#### Scenario: Press-and-hold on without volume control
- **GIVEN** press-and-hold is on
- **WHEN** the Apple TV reports that it cannot change the volume
- **THEN** the media player has no volume features, and `press_and_hold` is its last feature

#### Scenario: Press-and-hold off
- **WHEN** the driver starts without `UC_PRESS_AND_HOLD`
- **THEN** the media player has no `press_and_hold` feature

## REMOVED Requirements

### Requirement: Volume features are always listed
**Reason**: The Remote showed volume and mute controls that do nothing (ADR 0035).

**Migration**: The volume features follow the volume control of the Apple TV (see "The volume
features follow the volume control of the Apple TV"). The error log of a volume command without
volume control moves to "A volume command without volume control is accepted". The volume control
sensor does not change.

## ADDED Requirements

### Requirement: The volume features follow the volume control of the Apple TV
The media player SHALL list `volume_up_down` and `mute_toggle` while the Apple TV reports that it
can change the volume, and `volume` only while it also reports the `ABSOLUTE` volume capability.
While the Apple TV reports that it cannot change the volume, the media player SHALL list none of
the five volume features. While a value is not known, the features keep it (see the requirement
on values that the Apple TV does not report).

#### Scenario: HDMI without volume control
- **WHEN** the Apple TV reports that it cannot change the volume of the TV or receiver
- **THEN** the media player has no `volume`, `volume_up_down`, `mute_toggle`, `mute` and `unmute`
  features, and the volume control sensor shows `off`

#### Scenario: HDMI-CEC without a volume level
- **WHEN** the Apple TV reports that it can change the volume, with capabilities without
  `ABSOLUTE`
- **THEN** the media player has the `volume_up_down` and `mute_toggle` features and no `volume`
  feature

#### Scenario: A level that can be set
- **WHEN** the Apple TV reports that it can change the volume, with the capabilities `ABSOLUTE`
  and `MUTE`
- **THEN** the media player has the five volume features

### Requirement: The mute and unmute features follow the mute capability
The media player SHALL list `mute` and `unmute` while the Apple TV reports that it can change the
volume and reports the `MUTE` volume capability. It SHALL NOT list them while the Apple TV reports
that it cannot change the volume, or reports capabilities without `MUTE`.

#### Scenario: HDMI-CEC without the mute capability
- **WHEN** the Apple TV reports that it can change the volume, with the capabilities `RELATIVE`
  only
- **THEN** the media player has the `mute_toggle` feature and no `mute` and `unmute` features

### Requirement: The shuffle and repeat features follow the app
When the app lists commands, the media player SHALL list `shuffle` while the list has the command
to set the shuffle mode, and `repeat` while it has the command to set the repeat mode. While the
app lists no commands, for example while nothing plays, `shuffle` and `repeat` SHALL keep their
value.

#### Scenario: A station in the Music app
- **WHEN** a station plays whose app lists neither shuffle nor repeat
- **THEN** the media player has no `shuffle` and no `repeat` feature

#### Scenario: An album after the station
- **WHEN** an album plays after the station, and the app lists both commands
- **THEN** the media player has the `shuffle` and `repeat` features again

#### Scenario: Nothing plays after the station
- **GIVEN** the media player has no `shuffle` and no `repeat` feature after a station
- **WHEN** the user goes to the Home Screen, nothing plays, and the app lists no commands
- **THEN** the media player still has no `shuffle` and no `repeat` feature

### Requirement: The features keep their last value while the Apple TV does not report them
The media player SHALL keep the features it has while the Apple TV is not connected, while MRP is
not connected, and while the Apple TV has not reported the value that a feature depends on. When
the driver adds the Apple TV, the media player SHALL have all features.

#### Scenario: A connect without MRP
- **GIVEN** the media player has no `volume` feature
- **WHEN** the Apple TV connects with Companion only
- **THEN** the media player keeps its features, and the Remote gets no new definition

#### Scenario: The Apple TV goes away
- **GIVEN** the media player has no `shuffle` feature
- **WHEN** the Apple TV disconnects
- **THEN** the media player keeps its features while it is `UNAVAILABLE`

### Requirement: A change of the features keeps the entity
When the features change, the driver SHALL give the media player the new definition with the same
id and the current name. The media player SHALL keep its attributes and the subscriptions of the
Remotes, and Remotes that support it SHALL get the new definition. A rename, by a setup or by a
name found on the network, and a restart of the device after a panic SHALL keep the features that
the Apple TV reported last.

#### Scenario: A rename after a feature change
- **GIVEN** the media player has no `volume` feature
- **WHEN** the driver finds a new name of the Apple TV on the network
- **THEN** the media player has the new name and still has no `volume` feature

#### Scenario: A change while a Remote is subscribed
- **GIVEN** a Remote subscribed to the media player
- **WHEN** the Apple TV reports that it cannot change the volume
- **THEN** the Remote stays subscribed, and the media player keeps its id and attributes

### Requirement: A volume command without volume control is accepted
A volume command that comes while the Apple TV cannot change the volume, for example from an
activity, SHALL be answered with `OK`. `volume` and a command that sets mute SHALL then give the
error `Volume control is not available on this Apple TV` after the answer, and a command that
presses a volume key or the Mute key SHALL send the key.

#### Scenario: A volume command without volume control
- **WHEN** the Remote sends `volume` with `volume: 30` and the Apple TV cannot change the volume
- **THEN** the Remote gets `OK`, and the log has the error
  `Volume control is not available on this Apple TV`
