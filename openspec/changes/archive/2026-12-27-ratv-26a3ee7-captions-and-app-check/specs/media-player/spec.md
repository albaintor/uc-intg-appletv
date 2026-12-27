# Spec Delta

## MODIFIED Requirements

### Requirement: Simple commands
The media player SHALL list, in this order, the simple commands `APP_SWITCHER`, `SCREENSAVER`,
`CONTROL_CENTER`, `SKIP_FORWARD`, `SKIP_BACKWARD`, `FAST_FORWARD_BEGIN`, `FAST_FORWARD_END`,
`REWIND_BEGIN`, `REWIND_END`, `SWIPE_LEFT`, `SWIPE_RIGHT`, `SWIPE_UP`, `SWIPE_DOWN`, `PLAY`,
`PAUSE`, `PLAY_PAUSE_KEY`, `PLAY_PAUSE_HOLD`, `LIKE`, `DISLIKE`, `NEXT_CHAPTER`,
`PREVIOUS_CHAPTER` and `CAPTIONS_TOGGLE`. `PLAY_PAUSE_HOLD` SHALL hold the Play/Pause key for 1 s.

#### Scenario: Play/Pause hold
- **WHEN** the Remote sends the simple command `PLAY_PAUSE_HOLD`
- **THEN** the driver holds the Play/Pause key of the Apple TV for 1 s

### Requirement: Play media ids
`play_media` with `queue:<id>` SHALL play the Up Next item with that id. `play_media` with
`app:<bundle id>`, or with a bundle id without the prefix, SHALL open that app, except an app
that is not installed (see the requirement `An app that is not installed is not opened`). An
empty bundle id, or a queue id that is not in Up Next, gives the error `Empty media_id` or
`Item not in Up Next: "<id>"` after the answer (see `command-execution`).

#### Scenario: Open an app from browse
- **WHEN** the Remote sends `play_media` with `media_id: "app:com.apple.TVMusic"`
- **THEN** the Apple TV opens the Music app

## ADDED Requirements

### Requirement: Captions toggle
`CAPTIONS_TOGGLE` SHALL turn the captions of the playing item on when the Apple TV reports them
off, and off when it reports them on, as the captions button of the iPhone remote does. When the
Apple TV reports no caption state, the driver SHALL send nothing and SHALL give the error
`The Apple TV reports no caption state` after the answer (see `command-execution`).

#### Scenario: Captions are off
- **WHEN** a video plays with captions off and the Remote sends the simple command `CAPTIONS_TOGGLE`
- **THEN** the Apple TV shows captions

#### Scenario: No caption state
- **WHEN** the Apple TV has reported no caption state and the Remote sends `CAPTIONS_TOGGLE`
- **THEN** the Remote gets `OK`, nothing is sent to the Apple TV, and the log has the error `The Apple TV reports no caption state`

### Requirement: An app that is not installed is not opened
When the driver knows at least one app of the Apple TV and `play_media` names an app that is not
in the app list, the driver SHALL NOT send the launch and SHALL give the error
`App not installed: "<bundle id>"` after the answer (see `command-execution`). While the driver
knows no app, the launch SHALL be sent as given.

#### Scenario: An app that was removed
- **GIVEN** the app list has `Music` and has no app with the bundle id `com.example.gone`
- **WHEN** the Remote sends `play_media` with `media_id: "app:com.example.gone"`
- **THEN** the Remote gets `OK`, nothing is sent to the Apple TV, and the log has the error `App not installed: "com.example.gone"`

#### Scenario: No app list yet
- **WHEN** the driver knows no app of the Apple TV and the Remote sends `play_media` with `media_id: "com.example.app"`
- **THEN** the driver sends the launch of `com.example.app` to the Apple TV
