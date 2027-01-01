# device-state-sync Specification

## Purpose

Brings the state of each Apple TV to the Remote: what changes are sent and when, when the driver
reads the state again, how the lists of apps, accounts and AirPlay devices are kept fresh, and how
an old item is cleared when the Apple TV shows the Home Screen.

## Requirements

### Requirement: The Apple TV pushes its changes
The driver SHALL take playback, volume, power and screen changes from what the Apple TV sends over
MRP and Companion, and SHALL NOT ask the Apple TV for now playing at a fixed interval. Each change
SHALL reach the Remote without a fixed poll interval; the only waits are those named in this
capability and in `remote-presence`.

#### Scenario: The user pauses on the Apple TV remote
- **WHEN** the user pauses the video with the Siri Remote of the Apple TV
- **THEN** the media player on the Remote shows paused as soon as the Apple TV reports it

### Requirement: Only changed attributes are sent
The driver SHALL send an update only for the entities whose attributes can have changed, and the
library SHALL send each Remote only the attributes that differ from the last ones it kept. The
updates of the entities of one change SHALL be sent together.

#### Scenario: A new track
- **WHEN** the next track starts
- **THEN** the Remote gets `entity_change` for the media player and the entities that show the item,
  and no event for the remote entity

### Requirement: A Remote in standby gets the changes when it leaves standby
The library SHALL NOT send `entity_change` to a Remote in standby. It SHALL keep which subscribed
entities changed and send their state when the Remote leaves standby.

#### Scenario: A track changes while the Remote is in standby
- **GIVEN** the Remote is in standby and the driver stays connected for another Remote
- **WHEN** the track changes and the Remote leaves standby
- **THEN** the Remote gets the state of the changed entities

### Requirement: Empty values after a connect are not shown
After a connect, the driver SHALL use now playing and the volume only when the Apple TV has sent
them, or 1 s after the connect. Until then, the channels hold empty values that would clear what
the Remote shows. Until the first now playing value over MRP comes (at most 1 s after the connect),
and while MRP joins, the driver SHALL use only the now playing values that Companion sends.

#### Scenario: A connect after the Remote leaves standby
- **GIVEN** the Remote shows the paused item from before its standby
- **WHEN** the driver connects and the first now playing value comes 300 ms later
- **THEN** the item is not cleared in between

### Requirement: The state is read again for a new Remote or when the Apple TV wakes
The driver SHALL read the state again when a Remote starts to use a device that is connected,
because the open connection can have missed changes while the Remote was in standby, and when the
Apple TV wakes after the same Companion connection reported it asleep. The read SHALL ask the Apple
TV again for its media control flags, and for now playing unless it did not answer that request at
the connect (MRP always asks). One such read SHALL run at a time.

#### Scenario: A second Remote starts to use the device
- **GIVEN** the device is connected
- **WHEN** a Remote starts to use it
- **THEN** the driver asks the Apple TV again for its media control flags and for now playing

#### Scenario: The Apple TV wakes
- **GIVEN** the Companion connection reported the Apple TV asleep
- **WHEN** it reports the Apple TV awake
- **THEN** the driver asks the Apple TV again for its media control flags and for now playing

### Requirement: The power state is read at each Companion connect
At each new Companion connection, the driver SHALL use the power state that ratv knows, and ask the
Apple TV only when it is not known. A failed request SHALL be asked again after 2, 5 and 10 s, then
logged as `[<name>] power state failed: <error>`. When Companion events were lost, the driver SHALL
read the power state again.

#### Scenario: The Apple TV is not ready right after a connect
- **WHEN** the power request fails right after a connect
- **THEN** the driver asks again after 2 s

### Requirement: The lists are read at a connect and every 5 minutes
After the power state at a Companion connect, and then every 5 minutes while connected, the driver
SHALL read the accounts, and the apps when the last app list is 4.5 minutes old or older, one
request at a time. A failed read SHALL be tried again after 2, 5 and 10 s, then logged as
`[<name>] app list failed: <error>` or `[<name>] account list failed: <error>`.

#### Scenario: A new app is installed
- **WHEN** an app is installed on the Apple TV
- **THEN** it shows in the app list of the Remote within about 5 minutes

### Requirement: The AirPlay scan runs only when the list is old
At a connect and every 5 minutes, the driver SHALL scan the network for AirPlay devices that can
join the audio group, only while MRP is open, no scan runs and the last scan that found all known
devices is 4.5 minutes old or older. The scan SHALL take 5 s and leave out the Apple TV itself. A
failed scan SHALL be logged as `[<name>] AirPlay scan failed: <error>`.

#### Scenario: Two connects in a minute
- **GIVEN** the AirPlay scan of a connect has found all known devices
- **WHEN** the device connects again within one minute
- **THEN** no new AirPlay scan runs

### Requirement: A lost connection keeps the attributes
When a lost connection makes the entities unavailable (see `remote-presence`), the driver SHALL keep
the other attributes of each entity, also the options and the current option of each select and the
value of each sensor, so the Remote shows the media info again at once when the device is back,
until the Apple TV sends new values.

#### Scenario: The connection drops for a short time
- **WHEN** the connection is lost and the next connect works
- **THEN** the media player shows its title and artwork from before, until the Apple TV sends new
  ones

### Requirement: An old paused item is cleared when the Apple TV wakes
tvOS wakes to the Home Screen, but the app that owns now playing keeps its paused item. When the
Apple TV wakes after the same Companion connection reported it asleep, and the item has a
playback state other than playing, the driver SHALL clear now playing. The same item SHALL keep the
clear until it plays or seeks, or until new media control flags show another player.

#### Scenario: Wake after a paused movie
- **GIVEN** a movie was paused and the Apple TV went to sleep
- **WHEN** the Apple TV wakes to the Home Screen
- **THEN** the media player shows no item, also when the Apple TV sends the paused movie again

#### Scenario: The movie plays again
- **WHEN** the user plays the movie after the wake
- **THEN** the media player shows the movie again

### Requirement: The Home Screen clears now playing
When the screen of the Apple TV changes, the driver SHALL wait until the screen settles, which is
when no screen event came for 1.5 s, and then clear now playing when nothing plays and no app has
media controls. The driver SHALL run the same check at each new connection when the Apple TV reports
no player. A now playing change in the first second after the clear SHALL be shown only if something
plays.

#### Scenario: Home after a paused video
- **GIVEN** a video is paused
- **WHEN** the user presses Home and the app closes its player
- **THEN** after about 1.5 s the media player shows no item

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

### Requirement: A speaker that misses a scan stays in the list
A known AirPlay device that does not answer a scan SHALL stay in the audio output list until it
misses 3 scans in a row. A failed scan SHALL NOT count as a miss. While a known device misses, the
next scan SHALL come 15 s after the last one, also after a failed scan, or at the next connect.

#### Scenario: One lost answer
- **GIVEN** the speaker `Kitchen` is in the audio output list
- **WHEN** `Kitchen` does not answer one scan and answers the next one
- **THEN** `Kitchen` stays in the list the whole time

#### Scenario: A speaker that is gone
- **GIVEN** the speaker `Kitchen` is in the audio output list and not in the group
- **WHEN** `Kitchen` does not answer 3 scans in a row
- **THEN** the groups with `Kitchen` leave the audio output select and the sound mode list

### Requirement: A new speaker in the group starts a scan
When the group of the Apple TV gets a speaker that is not known from a scan, the driver SHALL scan
again, unless the last scan that found all known devices ended less than 15 s ago. A group with
known speakers only SHALL NOT start a scan.

#### Scenario: A new speaker is chosen on the TV
- **GIVEN** the last scan was 1 minute ago, and the speaker `Office` was plugged in after it
- **WHEN** the user adds `Office` to the group on the TV
- **THEN** the driver scans, and `Office` stays in the audio output list after it leaves the group

#### Scenario: An output is chosen on the Remote
- **WHEN** the Remote selects a group of speakers that are known from a scan
- **THEN** no AirPlay scan starts because of it
