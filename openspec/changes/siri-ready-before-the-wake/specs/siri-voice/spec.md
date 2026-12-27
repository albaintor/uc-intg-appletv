# Spec Delta

## MODIFIED Requirements

### Requirement: The Remote records only after the Siri start
The driver SHALL tell the Remote that it is ready (assistant event `ready`) only after the Siri
start was sent to the Apple TV, or after the driver found the Apple TV asleep at that start. Over
Companion the answer of the Apple TV to the start can come after `ready`; over MRP the audio
waits until the Apple TV records. Each audio chunk SHALL go to Siri in its order. An empty audio
chunk SHALL be skipped.

#### Scenario: A normal session
- **WHEN** a Remote starts a voice session, sends audio after `ready` and ends the audio
- **THEN** Siri gets the audio, and the Remote receives the assistant event `finished` when Siri has
  ended

#### Scenario: The Apple TV refuses the start after ready
- **WHEN** the Apple TV answers the Siri start over Companion with an error after the Remote
  received `ready`, or has not answered it after 5 s while the session still runs
- **THEN** the session ends with an assistant error event with the code `UNEXPECTED_ERROR` and
  the text of the error
- **AND** the log has the warning `[<name>] Siri failed: <error>`

### Requirement: Siri wakes a sleeping Apple TV
When the Apple TV is asleep at the Siri start over Companion, the driver SHALL send `ready` at
once, wake the Apple TV and start Siri one more time in the same session when it is awake. The
wake and the wait for the awake state SHALL take at most 25 s together. When the Apple TV is not
awake in time, or is asleep again at that start, the session SHALL end with `SERVICE_UNAVAILABLE`
and the text `Apple TV did not wake up in time for Siri`.

#### Scenario: The voice button while the Apple TV sleeps
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session
- **THEN** the Remote receives `ready` before the Apple TV is awake, and the Apple TV wakes
- **AND** the audio that the Remote sends after `ready` reaches Siri when Siri has started
- **AND** the log has the info lines `[<name>] Siri session <id>: Apple TV is asleep, waking it`
  and `[<name>] Siri session <id>: Apple TV is awake after <ms> ms`

#### Scenario: The Apple TV ignores the first wake
- **GIVEN** the Apple TV went to sleep 5 s ago and the driver has a new connection to it
- **WHEN** a Remote starts a voice session with a time limit of 30 s and the Apple TV wakes only
  at the second wake
- **THEN** Siri starts when the Apple TV is awake, and the audio reaches Siri

#### Scenario: The Apple TV does not wake
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session with a time limit of 30 s and the Apple TV is not
  awake 25 s after the driver started to wake it
- **THEN** the session ends, after its `ready` event, with `SERVICE_UNAVAILABLE` and the text
  `Apple TV did not wake up in time for Siri`
- **AND** the log has the warning `[<name>] Siri failed: <error>`

### Requirement: No audio is dropped
The driver SHALL send all audio of a session to Siri until Siri ends, the Apple TV stops
listening, the session is aborted, or the session ends before Siri has started. Up to 256 chunks
SHALL wait to be sent to Siri. While these are full, the driver SHALL wait and SHALL NOT drop a
chunk; the audio queue of the library (64 chunks) then fills, and when it is full the library ends
the session with an error.

#### Scenario: A slow Apple TV
- **WHEN** Siri takes the audio slower than the Remote sends it
- **THEN** each chunk reaches Siri in order, or the session ends with an error when both queues are
  full

### Requirement: Siri failures are logged
An error of Siri that has no text of its own SHALL be logged as `[<name>] Siri failed: <error>`,
and a session without audio as `[<name>] Siri session <id>: no audio from the Remote`.

#### Scenario: No audio
- **WHEN** the audio of a session ends with no chunk, and the Apple TV is awake or wakes in time
- **THEN** the session ends with `UNEXPECTED_ERROR` and the text `No audio from the Remote`
- **AND** the log has the warning `[<name>] Siri session <id>: no audio from the Remote`

#### Scenario: Another error of Siri
- **WHEN** Siri fails for a reason that has no text of its own, while the protocols are connected
- **THEN** the session ends with `UNEXPECTED_ERROR` and the text of the error
- **AND** the log has the warning `[<name>] Siri failed: <error>`

## ADDED Requirements

### Requirement: Audio that comes during the wake is kept
While the driver wakes a sleeping Apple TV for a session, it SHALL keep the audio of the session in
the 256 chunks that wait for Siri, and SHALL send it to Siri in its order after the Siri start, at
the pace of speech. An end of the audio during the wake SHALL NOT end the wake. When the Apple TV is
awake and the audio has ended with no chunk, the driver SHALL NOT start Siri. Kept audio of a
session that ends before the Siri start SHALL be dropped.

#### Scenario: The button is let go during the wake
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session, sends a question and the end of the audio before the
  Apple TV is awake, and the question is sent to Siri before the time limit of the session
- **THEN** Siri starts when the Apple TV is awake and gets the whole question in its order
- **AND** the Remote receives the assistant event `finished` when Siri has ended

#### Scenario: A long question and a slow wake
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** the kept audio of a session is not all sent to Siri at the time limit of the session
- **THEN** the session ends with `TIMEOUT`, and Siri gets only the first part of the question

#### Scenario: The button is held during the wake
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session and sends audio until after the Apple TV is awake
- **THEN** Siri gets the kept audio first and then the audio that comes after it, with no gap

#### Scenario: No audio before the end
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session and ends the audio with no chunk before the Apple TV
  is awake
- **THEN** the driver does not start Siri when the Apple TV is awake
- **AND** the session ends with `UNEXPECTED_ERROR` and the text `No audio from the Remote`

#### Scenario: An abort with kept audio
- **GIVEN** a session waits for a sleeping Apple TV to wake and has kept audio
- **WHEN** the Remote aborts the session
- **THEN** the driver does not start Siri, and the kept audio reaches no Siri session

### Requirement: The wake ends before the time limit of the session
The wait for a sleeping Apple TV SHALL also end 2 s before the time limit of the voice session,
counted from the time at which the driver gets the session. The time limit is the `timeout` of
`voice_start`, 30 s when it gives none. The session SHALL then end with `SERVICE_UNAVAILABLE` and
the text `Apple TV did not wake up in time for Siri`, before the library ends it with `TIMEOUT`.

#### Scenario: The time limit of the Remote
- **GIVEN** the Apple TV is asleep and connected over Companion
- **WHEN** a Remote starts a voice session with a `timeout` of 15 s, the driver gets the session
  at once, and the Apple TV is not awake 13 s later
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text
  `Apple TV did not wake up in time for Siri`
- **AND** the Remote receives no error with the code `TIMEOUT` for the session
