# Spec Delta

## ADDED Requirements

### Requirement: A refused app makes the driver read the app list again
When the driver refuses a `play_media` because the app is not in the app list (see "An app that
is not installed is not opened"), it SHALL read the app list of the Apple TV again, at most once
in 10 s. The refused command SHALL stay refused: the driver SHALL NOT send its launch after the
read.

#### Scenario: An app that was installed a minute ago
- **GIVEN** an app was installed on the Apple TV after the last read of the app list
- **WHEN** the Remote sends `play_media` for that app, and sends it again after the driver has read the app list
- **THEN** the first command gives the error `App not installed: "<bundle id>"`, and the second one opens the app

#### Scenario: Many refused commands
- **WHEN** the Remote sends 5 `play_media` commands for an app that is not installed within 10 s
- **THEN** the driver reads the app list once
