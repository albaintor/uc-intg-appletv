# Spec Delta

## MODIFIED Requirements

### Requirement: Siri wakes a sleeping Apple TV
When the Apple TV is asleep at the Siri start over Companion, the driver SHALL wake it and start
Siri one more time in the same session when it is awake. The wake and the wait for the awake state
SHALL take at most 25 s together. The Remote SHALL get `ready` only after that start. When the
Apple TV is not awake in time, or is asleep again at that start, the session SHALL end with
`SERVICE_UNAVAILABLE` and the text `Apple TV did not wake up in time for Siri`.

#### Scenario: The voice button while the Apple TV sleeps
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session
- **THEN** the Apple TV wakes, and the Remote receives `ready` after the Apple TV is awake
- **AND** the audio that the Remote sends after `ready` reaches Siri
- **AND** the log has the info lines `[<name>] Siri session <id>: Apple TV is asleep, waking it`
  and `[<name>] Siri session <id>: Apple TV is awake after <ms> ms`

#### Scenario: The Apple TV ignores the first wake
- **GIVEN** the Apple TV went to sleep 5 s ago and the driver has a new connection to it
- **WHEN** a Remote starts a voice session and the Apple TV wakes only at the second wake
- **THEN** the Remote receives `ready` after the Apple TV is awake, and the audio reaches Siri

#### Scenario: The Apple TV does not wake
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session and the Apple TV is not awake 25 s after the driver
  started to wake it, before the time limit of the session
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text
  `Apple TV did not wake up in time for Siri`, with no `ready` event
- **AND** the log has the warning `[<name>] Siri failed: <error>`
