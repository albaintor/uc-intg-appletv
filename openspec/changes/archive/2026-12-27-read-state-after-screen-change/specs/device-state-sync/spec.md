# Spec Delta

## ADDED Requirements

### Requirement: The state is read again when the screen settles with an item that does not play
When the screen settles (see `The Home Screen clears now playing`) and the media player shows an
item that does not play and that the Home Screen check did not clear, the driver SHALL ask the
Apple TV again for now playing and its media control flags, and SHALL show what it answers. The
driver SHALL NOT ask at a fixed interval, while the item plays, or after the Apple TV reported
that it sleeps and before it wakes. One such read SHALL run at a time.

#### Scenario: The Apple TV no longer has the paused item
- **GIVEN** a video of an app is paused and the app keeps its media controls
- **WHEN** the user presses Home and the Apple TV no longer has an item for the app
- **THEN** about 1.5 s after the last screen event the media player shows no item

#### Scenario: The app keeps its paused item
- **GIVEN** a track of the Music app is paused
- **WHEN** the user presses Home
- **THEN** the media player keeps the track, and Play resumes it

#### Scenario: The screen changes while an item plays
- **WHEN** the screen changes while music plays
- **THEN** the driver does not ask the Apple TV again

### Requirement: A Home press of the driver counts as a screen change
A short press of Home that the driver sent SHALL count as a screen change of the Apple TV: the
driver SHALL wait until the screen settles and run the checks of a settled screen (see `The Home
Screen clears now playing`, and `App select after a screen change` in `selects-and-sensors`), also
when the Apple TV sends no screen event. A Home command with a hold time SHALL NOT count.

#### Scenario: Home from the Remote
- **GIVEN** a video of an app is paused and the Apple TV drops its item after Home
- **WHEN** the Remote sends Home
- **THEN** about 1.5 s after the last screen event, or after the press when no screen event
  comes, the media player shows no item
