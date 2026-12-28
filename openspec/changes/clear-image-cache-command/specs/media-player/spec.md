# Spec Delta

## MODIFIED Requirements

### Requirement: Simple commands
The media player SHALL list, in this order, the simple commands `APP_SWITCHER`, `SCREENSAVER`,
`CONTROL_CENTER`, `SKIP_FORWARD`, `SKIP_BACKWARD`, `FAST_FORWARD_BEGIN`, `FAST_FORWARD_END`,
`REWIND_BEGIN`, `REWIND_END`, `SWIPE_LEFT`, `SWIPE_RIGHT`, `SWIPE_UP`, `SWIPE_DOWN`, `PLAY`,
`PAUSE`, `PLAY_PAUSE_KEY`, `PLAY_PAUSE_HOLD`, `LIKE`, `DISLIKE`, `NEXT_CHAPTER`,
`PREVIOUS_CHAPTER`, `CAPTIONS_TOGGLE` and `CLEAR_IMAGE_CACHE`. `PLAY_PAUSE_HOLD` SHALL hold the
Play/Pause key for 1 s.

#### Scenario: Play/Pause hold
- **WHEN** the Remote sends the simple command `PLAY_PAUSE_HOLD`
- **THEN** the driver holds the Play/Pause key of the Apple TV for 1 s
