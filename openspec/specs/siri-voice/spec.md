# siri-voice Specification

## Purpose

Lets a user talk to Siri on the Apple TV with the voice button of the Remote: the voice
assistant entity, how the audio reaches Siri, the limits of a session, and the errors.

## Requirements

### Requirement: Voice assistant entity
Each Apple TV SHALL have one voice assistant entity with no features and the audio format PCM,
signed 16 bit, mono, 16 kHz. The entity SHALL be `UNAVAILABLE` while the device is not available
(see `remote-presence`), `ON` while the protocol that the Siri mode needs is connected or MRP joins
in the mode MRP only, and `OFF` while connected without it. Siri off in the Apple TV settings SHALL
NOT change the state.

#### Scenario: Connected with Companion in Auto mode
- **WHEN** an Apple TV with the Siri mode Auto is connected over Companion
- **THEN** its voice assistant entity is `ON`

#### Scenario: MRP mode without MRP
- **WHEN** an Apple TV with the Siri mode MRP only is connected over Companion and MRP did not
  connect
- **THEN** its voice assistant entity is `OFF`

### Requirement: Only Siri audio is accepted
A voice session with an audio format other than PCM, signed 16 bit, mono, 16 kHz SHALL end with the
error code `INVALID_AUDIO` before Siri starts. Its text SHALL start with
`Siri needs 16 kHz mono audio with signed 16-bit samples,` and end with
`not <channels> channel(s), <rate> Hz, <sample format>`. A format that the library cannot read is
answered with code 400 before the session starts.

#### Scenario: 8 kHz audio
- **WHEN** a Remote starts a voice session with a sample rate of 8000 Hz
- **THEN** it receives an assistant error event with the code `INVALID_AUDIO` and a text that
  starts with `Siri needs 16 kHz mono audio with signed 16-bit samples,` and ends with
  `not 1 channel(s), 8000 Hz, <sample format>`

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

### Requirement: One Siri at a time
A session SHALL wait up to 15 s for the Siri session before it on the same Apple TV to end. When the
wait ends without that, the session SHALL end with the error code `UNEXPECTED_ERROR`.

#### Scenario: Two quick presses
- **WHEN** a second session starts on an Apple TV while Siri of the first session has not ended
- **THEN** the second session waits for the first one to end and then starts Siri

### Requirement: When Siri ends
Siri SHALL end at the end of the audio, when no audio comes for 10 s, when the Apple TV stops
listening (over Companion), when a Back or Menu press that the driver sends over Companion ends
Siri, and when the session is aborted. The library SHALL end a session with `TIMEOUT` at the time
limit that `voice_start` gives, 30 s when it gives none.

#### Scenario: The Remote stops sending
- **WHEN** no audio chunk arrives for 10 s during a session
- **THEN** the driver ends Siri on the Apple TV

#### Scenario: Back during a session
- **WHEN** the driver sends a Back or Menu press over Companion while a session holds Siri over
  Companion
- **THEN** Siri closes on the Apple TV, and the audio that the Remote sends after it does not
  reach Siri
- **AND** the session ends with `finished` at its next audio chunk

### Requirement: An aborted session always ends Siri
When a voice session ends on the Remote side before Siri has ended, the driver SHALL end Siri on the
Apple TV: at an abort, at an error, when the Remote disconnects, and when the library drops the
session at its time limit or 5 s after an abort. A session that has not started Siri SHALL NOT start
it. An abort SHALL be logged as `[<name>] Siri session <id> aborted`.

#### Scenario: The Remote disconnects during a session
- **WHEN** the Remote disconnects while Siri listens
- **THEN** the driver ends Siri on the Apple TV
- **AND** the log has the info line `[<name>] Siri session <id> aborted`

### Requirement: One session per voice entity
A new voice session of the same Remote SHALL replace the running session of the entity, which is
aborted. From the moment the abort arrives, audio of the old session that still waits SHALL be
dropped. When the new session reaches the driver first, the log SHALL say
`[<name>] Siri session <old> replaced by <new>`. A `voice_start` from another Remote while a
session runs SHALL be answered with code 503.

#### Scenario: A new session of the same Remote
- **WHEN** the same Remote starts a new voice session while a session of the entity runs
- **THEN** the old session is aborted, and the log has the info line
  `[<name>] Siri session <old> aborted`, or `[<name>] Siri session <old> replaced by <new>` when
  the new session reaches the driver first

#### Scenario: A second Remote
- **WHEN** a second Remote sends `voice_start` for the same voice entity while a session of the
  first Remote runs
- **THEN** the second Remote receives code 503

### Requirement: A session needs a connection
A voice session SHALL start a connect when the Apple TV is not connected, and Siri SHALL start when
the connect has ended. When no connect runs and the protocol that the Siri mode needs is not
connected, the session SHALL end at once with the code `SERVICE_UNAVAILABLE`. It SHALL also end
with this code when that protocol is not connected after the connect. A pairing that is not valid
SHALL give its error text (see `command-execution`).

#### Scenario: The voice button while the Remote is in standby
- **WHEN** the user presses the voice button and the Remote leaves standby
- **THEN** the driver connects and starts Siri when the connect has ended

### Requirement: A session without its protocol has fixed texts
When no connect runs and the protocol of the Siri mode is missing, the text SHALL be
`Siri needs MRP (Siri mode: MRP only)` or `Siri needs Companion or MRP`. After a connect without MRP
in the mode MRP only, it SHALL be `MRP is not connected`. After a pairing error, the text SHALL be
the pairing text (see `command-execution`). When the connect that the session waits for fails, the
text SHALL be that of a missing connection, and the log SHALL warn `[<name>] Siri failed: <error>`.

#### Scenario: MRP only without MRP
- **WHEN** a session starts for an Apple TV in the Siri mode MRP only that is connected without MRP
  and no connect runs
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text
  `Siri needs MRP (Siri mode: MRP only)`

#### Scenario: Auto without a protocol
- **WHEN** a session starts for an Apple TV in the Siri mode Auto that has a connection without
  Companion and without MRP, and no connect runs
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text `Siri needs Companion or MRP`

#### Scenario: No connection
- **WHEN** a session starts while a pairing error keeps a connect from starting, or the connect
  that the session waits for fails
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the pairing text after a pairing error
  (see `command-execution`), else the text of a missing connection
- **AND** when the connect failed, the log has the warning `[<name>] Siri failed: <error>`

### Requirement: Siri mode
Each Apple TV SHALL have the Siri mode Auto or MRP only, shown in the setup as
`Siri protocol (change only to find errors)`, Auto by default. Auto SHALL start Siri over Companion,
as the iPhone remote does, and over MRP only when Companion is not connected. MRP only SHALL use MRP
and wait for the MRP connect, at most 10 s. Auto SHALL wait for the MRP join as a command does (see
`device-connection`).

#### Scenario: Auto with Companion
- **WHEN** a session starts for an Apple TV in the Siri mode Auto that is connected over Companion
- **THEN** Siri starts over Companion

### Requirement: Error texts of a session
A session SHALL end with `SERVICE_UNAVAILABLE` when Siri is off on the Apple TV, when the Apple TV
does not start to listen, when the connection closes while the session waits for the connect (also
for a requested disconnect or a new configuration) or before audio went to Siri, and when the
device has stopped. A session without audio SHALL end with `UNEXPECTED_ERROR` and
`No audio from the Remote`, unless it was replaced or aborted. Siri errors with no own text SHALL
give `UNEXPECTED_ERROR`.

#### Scenario: A stopped device
- **WHEN** the device of the voice entity stops during a session
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text of a device that has
  stopped (see `command-execution`)

#### Scenario: A close during the start of Siri
- **WHEN** the connection closes while Siri starts, or after the start and before the first audio
  chunk of the session was sent to Siri, also in a session that ends without audio
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text
  `The connection to the Apple TV closed before Siri started`
- **AND** the log has the warning `[<name>] Siri failed: <error>`

#### Scenario: A close after the start of Siri
- **WHEN** the connection closes after an audio chunk of the session was sent to Siri, while more
  audio is sent or Siri ends, also when the Apple TV had not answered the start yet
- **THEN** the session ends with `UNEXPECTED_ERROR` and the text of the error
- **AND** the log has the warning `[<name>] Siri failed: <error>`

### Requirement: Siri off and a Siri that does not listen have their own texts
When Siri is off on the Apple TV, the session SHALL end with
`Siri is off on the Apple TV: Settings > General > Siri` and the log SHALL warn
`[<name>] Siri failed: <error>`. When the Apple TV does not start to record, the text SHALL be
`Apple TV did not start listening, check that Siri is on: Settings > General > Siri` and the
warning `[<name>] Siri failed: <error>. Is Siri on in the Apple TV settings?`

#### Scenario: Siri is off
- **WHEN** a session starts while Siri is off in the settings of the Apple TV
- **THEN** it ends with `SERVICE_UNAVAILABLE` and the text
  `Siri is off on the Apple TV: Settings > General > Siri`
- **AND** the log has the warning `[<name>] Siri failed: <error>`

#### Scenario: The Apple TV does not listen
- **WHEN** Siri starts, but the Apple TV does not start to record
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text
  `Apple TV did not start listening, check that Siri is on: Settings > General > Siri`
- **AND** the log has the warning
  `[<name>] Siri failed: <error>. Is Siri on in the Apple TV settings?`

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

### Requirement: A close before the Siri start has its own text
When the connection closes while a session waits for the connect, the session SHALL end with
`The connection to the Apple TV closed before Siri started` and the log SHALL have
`[<name>] Siri session <id> not started: connection closed`. A close while Siri starts, or before
audio of the session was sent to Siri, SHALL end the session with the same text. While the Apple
TV is connected, a connect that comes in the wait of a requested disconnect keeps the connection:
the session SHALL go on.

#### Scenario: A disconnect before the start
- **WHEN** the Remote asks to disconnect, or a new configuration needs a reconnect, while a session
  waits for the connect, and no connect comes in the wait of the disconnect
- **THEN** the session ends with `The connection to the Apple TV closed before Siri started`
- **AND** the log has the info line `[<name>] Siri session <id> not started: connection closed`

#### Scenario: A connect in the wait of a disconnect
- **GIVEN** the Apple TV is connected and a session waits to start Siri
- **WHEN** the Remote asks to disconnect and then to connect, within the wait of the disconnect
- **THEN** the connection stays, and the session goes on to the start of Siri

### Requirement: Siri answers on the TV
The driver SHALL send no text and no speech back to the Remote. Siri SHALL show its answer on the
TV. A session that ends without an error SHALL end with the assistant event `finished`.

#### Scenario: A question
- **WHEN** a user asks Siri a question through the Remote
- **THEN** the answer shows on the TV and the Remote gets no transcript

### Requirement: Log of a session
At the end of the audio of a session, the driver SHALL write the info line
`[<entity_id>] Siri session <id>: <chunks> chunks, <bytes> bytes, <seconds> s of audio`.

#### Scenario: The log line
- **WHEN** a session with 50 chunks of 640 bytes ends its audio
- **THEN** the log has the line
  `[<entity_id>] Siri session <id>: 50 chunks, 32000 bytes, 1.00 s of audio`

### Requirement: A session waits for the connect that follows at once
A connect that the driver retries at once is one that fails, not for the pairing or a network
that is not ready, after a Remote asked for the device during it. A voice session that waits for
it SHALL start Siri after the next connect. So SHALL a session when a press, or a Remote that
asks for the device, starts a new connect before the session has seen the failed connect. Only
the last connect counts; the failed connect SHALL NOT end the session. The wait SHALL take at most
10 s.

#### Scenario: The next connect works
- **GIVEN** a voice session waits for a connect that the driver retries at once, for example
  because the Remote left standby while it ran
- **WHEN** the next connect works within 10 s of the voice start
- **THEN** the session starts Siri when that connect has ended
- **AND** the audio that the Remote sends after `ready` reaches Siri, and the session does not end
  with `No audio from the Remote`

#### Scenario: The failed connect does not end the session
- **GIVEN** a voice session waits for a connect that the driver retries at once
- **WHEN** that connect fails
- **THEN** the session does not end with
  `The connection to the Apple TV closed before Siri started` and does not end with the text of a
  missing connection, but waits for the next connect

#### Scenario: The Apple TV sleeps
- **GIVEN** a voice session waits for a connect that the driver retries at once, and the Apple TV
  is asleep
- **WHEN** the next connect works within 10 s of the voice start
- **THEN** the driver wakes the Apple TV and starts Siri, as for a session that did not wait

#### Scenario: The next connect fails too
- **GIVEN** a voice session waits for a connect that the driver retries at once
- **WHEN** the next connect fails within 10 s of the voice start, not for the pairing and not
  because the network is not ready, no Remote asked for the device during it, and no press or
  Remote starts a new connect before the session has seen that failure
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text of a missing connection

#### Scenario: An abort during the next connect
- **GIVEN** a voice session waits for a connect that the driver retries at once
- **WHEN** the Remote aborts the session while the next connect runs
- **THEN** the driver does not start Siri, and the session ends without an error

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

### Requirement: A session that ends during the wake does not start Siri
While the driver wakes a sleeping Apple TV for a session, an abort and a new session of the same
Remote SHALL end the wait at once, and a disconnect or a lost connection SHALL end it when the
connection or its Companion part closes. The session SHALL NOT start Siri then. After an abort or
a new session it SHALL end without an error. After a close it SHALL end with `SERVICE_UNAVAILABLE`
and `The connection to the Apple TV closed before Siri started`.

#### Scenario: An abort during the wake
- **GIVEN** a session waits for a sleeping Apple TV to wake
- **WHEN** the Remote aborts the session
- **THEN** the driver does not start Siri
- **AND** the log has the info line `[<name>] Siri session <id> aborted`

#### Scenario: A disconnect during the wake
- **GIVEN** a session waits for a sleeping Apple TV to wake
- **WHEN** the Remote asks to disconnect and the driver closes the connection
- **THEN** the session ends with `SERVICE_UNAVAILABLE` and the text
  `The connection to the Apple TV closed before Siri started`
- **AND** the log has the info line `[<name>] Siri session <id> not started: connection closed`

#### Scenario: Companion closes during the wake
- **GIVEN** a session waits for a sleeping Apple TV to wake
- **WHEN** the Companion connection closes and the MRP connection stays open
- **THEN** the driver does not start Siri over MRP
- **AND** the session ends with `SERVICE_UNAVAILABLE` and the text
  `The connection to the Apple TV closed before Siri started`

### Requirement: A session ends when the Apple TV stops listening
Over Companion, when the Apple TV tells that it stopped listening after the first audio chunk of
the session was sent to Siri, the driver SHALL send no more audio of the session, end Siri on the
Apple TV and end the session with the assistant event `finished`. Audio of the session that still
waits SHALL be dropped. A signal that comes before the first audio chunk SHALL be ignored. A Siri
session over MRP SHALL NOT end on this signal.

#### Scenario: The user holds the voice button after the question
- **WHEN** the Remote still sends audio after the Apple TV stopped listening
- **THEN** the driver ends Siri on the Apple TV at once and does not wait for the end of the audio
- **AND** the Remote receives the assistant event `finished`

#### Scenario: A late signal of the session before
- **WHEN** the Apple TV tells that it stopped listening before the first audio chunk of a new
  session was sent to Siri
- **THEN** the session goes on, and its audio reaches Siri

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
