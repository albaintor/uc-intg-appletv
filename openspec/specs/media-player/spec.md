# media-player Specification

## Purpose

Defines the media player entity of an Apple TV: its features and simple commands, the attributes
it reports, how its commands map to the Apple TV, and media browsing and play media.

## Requirements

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

### Requirement: Skip commands use the interval of the app
`SKIP_FORWARD` and `SKIP_BACKWARD` SHALL skip by the skip interval of the app, or by 10 s when the
app gives no usable interval.

#### Scenario: Skip
- **WHEN** the Remote sends `SKIP_FORWARD`
- **THEN** the driver skips forward by the skip interval of the app, or 10 s when the app gives no
  usable interval

### Requirement: Unknown and unsupported media player commands
A simple command that the driver does not have SHALL be answered with code 501 and the text
`Unknown command: "<command>"`. The digits, the color keys, `info`, `record`, `my_recordings`,
`live`, `eject`, `open_close`, `settings`, `clear_playlist`, the speaker group commands,
`transfer_playback`, and a repeat mode that the driver does not know, SHALL be answered with
code 200, send nothing to the Apple TV and be logged at debug level (see `command-execution`).

#### Scenario: An unknown simple command
- **WHEN** the Remote sends the command id `MY_MENU` to the media player
- **THEN** it gets code 501 with the text `Unknown command: "MY_MENU"`

#### Scenario: A command without an Apple TV command
- **WHEN** the Remote sends the command id `info` to the media player
- **THEN** it gets code 200, and nothing is sent to the Apple TV

#### Scenario: A digit
- **WHEN** the Remote sends one of the command ids `digit_0` to `digit_9` to the media player
- **THEN** it gets code 200, and nothing is sent to the Apple TV

#### Scenario: A speaker group command
- **WHEN** the Remote sends `join`, `unjoin`, `set_group`, `group_volume`, `group_volume_up`,
  `group_volume_down`, `group_mute`, `group_unmute` or `group_mute_toggle` to the media player,
  with the parameters that the Integration API asks for
- **THEN** it gets code 200, and nothing is sent to the Apple TV

#### Scenario: A playback transfer
- **WHEN** the Remote sends `transfer_playback` to the media player
- **THEN** it gets code 200, and nothing is sent to the Apple TV

### Requirement: Navigation commands of the media player
The cursor commands SHALL press the arrow keys, `cursor_enter` the Select key, `back` the Back
(Menu) key, `home` the Home key, `guide` the Guide key, and `channel_up` and `channel_down` the
channel keys. `menu` SHALL open Control Center and `context_menu` the context menu.

#### Scenario: The menu command
- **WHEN** the Remote sends `menu` to the media player
- **THEN** the Apple TV opens Control Center

### Requirement: Playback commands of the media player
`play_pause`, `stop`, `next`, `previous` and `seek` SHALL go to the Apple TV as they are, with
`seek` at the position in seconds; `play_pause` can press its key instead (see the Play/Pause
key requirement). `fast_forward` and `rewind` SHALL run until the matching end command, or until
a playback command ends them (see `command-execution`). `repeat` SHALL set `OFF`, `ALL` or `ONE`,
and `shuffle` SHALL set shuffle by songs or off. An app may not list them (see
`command-execution`).

#### Scenario: Shuffle on
- **WHEN** the Remote sends `shuffle` with `shuffle: true`
- **THEN** the driver sets shuffle by songs on the Apple TV

### Requirement: Repeat and shuffle need a command list
While the driver has no command list from the Apple TV, `repeat` and `shuffle` SHALL give the
error `No command list from the Apple TV: repeat is not available` or
`No command list from the Apple TV: shuffle is not available` after the answer (see
`command-execution`), and the driver SHALL NOT send them. The driver has no list while nothing
plays, for a short time after the item changed, for an app that sends no list, and while MRP has
sent no list (not connected, or before its first update).

#### Scenario: Repeat while nothing plays
- **WHEN** nothing plays and the Remote sends `repeat` with `repeat: ALL`
- **THEN** the Remote gets `OK`, and the log has the error `No command list from the Apple TV: repeat is not available`

#### Scenario: Shuffle while nothing plays
- **WHEN** nothing plays and the Remote sends `shuffle` with `shuffle: true`
- **THEN** the Remote gets `OK`, and the log has the error `No command list from the Apple TV: shuffle is not available`

#### Scenario: Shuffle while the app of the item sends no command list
- **WHEN** an item plays, the driver has no command list for it, and the Remote sends `shuffle` with `shuffle: true`
- **THEN** the Remote gets `OK`, and the log has the error `No command list from the Apple TV: shuffle is not available`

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

### Requirement: Source and sound mode commands
`select_source` SHALL open the app with that name in the source list, and `select_sound_mode`
SHALL set the output group with that name in the sound mode list. A name that is not in the
list gives the error `Unknown source: "<name>"` or `Unknown sound mode: "<name>"` after the answer
(see `command-execution`). Before the Apple TV reports its own output id, `select_sound_mode` SHALL
give the error `Output id of the Apple TV is not known`.

#### Scenario: A second app with the same name
- **WHEN** the Remote sends `select_source` with `source: "TV (2)"`
- **THEN** the driver opens the second app named `TV`

#### Scenario: A sound mode before the output id is known
- **WHEN** the Apple TV has not reported its own output id yet, and the Remote sends `select_sound_mode`
- **THEN** the Remote gets `OK`, and the log has the error `Output id of the Apple TV is not known`

### Requirement: Audio track and subtitle commands
`audio_track` SHALL turn on the next audio track of the item, after the last the first. `subtitle`
SHALL step from off to the first subtitle track, then to each next track, and from the last
track to off. Without tracks, the command gives the error `No audio tracks` or `No subtitles`
after the answer (see `command-execution`).

#### Scenario: Subtitles from the last track
- **WHEN** the last subtitle track is on and the Remote sends `subtitle`
- **THEN** the driver turns subtitles off

### Requirement: Media player state
The entity SHALL be `UNAVAILABLE` while the device is not available (see `remote-presence`).
Otherwise the media player state SHALL be `OFF` while the Apple TV is asleep, `PLAYING` while it
plays, `PAUSED` while it is paused or interrupted, `BUFFERING` while it seeks, and `STANDBY`
while it is awake and nothing plays.

#### Scenario: The Apple TV goes to sleep
- **WHEN** the Apple TV reports that it is asleep
- **THEN** the media player state is `OFF`

### Requirement: Volume and mute attributes
The `volume` attribute SHALL be the volume of the Apple TV in percent, rounded. With the option to
change the volume on all connected devices, it SHALL be the average of the outputs of the group that
report a volume, or the Apple TV volume when no output reports one. While the volume or the mute
state is not known, the driver SHALL leave the attribute out, so the Remote keeps its last value.

#### Scenario: The volume is not known
- **WHEN** the Apple TV is connected and has not reported a volume yet
- **THEN** the media player update has no `volume` and no `muted` attribute

### Requirement: Media text attributes while the Apple TV is awake
While the Apple TV is awake, the driver SHALL send `media_title`, `media_artist`, `media_album` and
`media_type`, with an empty text for a value that the Apple TV does not report. For a TV episode,
`media_title` SHALL be the episode title and `media_artist` the series name, when the app gives
no artist.

#### Scenario: A TV episode
- **WHEN** an episode with the episode title `Pilot` of the series `Show` plays
- **THEN** `media_title` is `Pilot`, `media_artist` is `Show` and `media_type` is `tv_show`

### Requirement: Media type values
`media_type` SHALL be `music` for audio, `podcast` for an audio podcast, `tv_show` for a video with
a series name or an episode number, `video` for another video, and empty when the Apple TV does not
know the type.

#### Scenario: A song
- **WHEN** a song plays in the Music app
- **THEN** `media_type` is `music`

### Requirement: The app name is the title when nothing plays
When the item has no title, `media_title` SHALL be the name of the current app, the same text as
`source`, and empty without an app. A change of the app SHALL send the new title while there is
no media title. While the Apple TV is asleep, the title SHALL be `null`.

#### Scenario: An app is current and nothing plays
- **WHEN** the app `Music` is current and nothing plays
- **THEN** `media_title` is `Music`

### Requirement: Media attributes are cleared while the Apple TV is asleep
While the Apple TV is asleep, the driver SHALL send `null` for `media_title`, `media_artist`,
`media_album`, `media_type`, `media_image_url`, `media_duration`, `media_position` and
`media_position_updated_at`, in the same update as the state `OFF`.

#### Scenario: The Apple TV goes to sleep while a song plays
- **WHEN** the Apple TV reports that it is asleep
- **THEN** the Remote gets the state `OFF` and `null` for the title, artist, album, type, image, duration and position

### Requirement: Source and sound mode attributes
`source_list` and `source` SHALL be the options and the current option of the app select, and
`sound_mode_list` and `sound_mode` those of the audio output select, with an empty current option
sent as empty (see `selects-and-sensors`). These SHALL also be sent while the Apple TV is asleep.

#### Scenario: The output group changes
- **WHEN** a speaker joins the AirPlay group of the Apple TV named `Den`
- **THEN** `sound_mode` becomes `Den, <speaker name>`

### Requirement: Repeat and shuffle attributes
`repeat` SHALL be `ALL` or `ONE` when the Apple TV reports this mode, and `OFF` otherwise.
`shuffle` SHALL be true when the Apple TV shuffles by songs or by albums, and false otherwise.

#### Scenario: Shuffle by albums
- **WHEN** the Apple TV reports shuffle by albums
- **THEN** `shuffle` is true

### Requirement: Browse the apps and Up Next
`browse_media` without a media id SHALL return the directory `Apple TV` (id `root`) with the
directories `Apps` (id `apps`) and `Up Next` (id `up_next`). `apps` SHALL list the installed apps
in the order of the app select, each with the id `app:<bundle id>`, the class `app` and playable.

#### Scenario: The top level
- **WHEN** the Remote sends `browse_media` without a media id
- **THEN** it gets `Apple TV` with the two browsable directories `Apps` and `Up Next`, and the total 2

### Requirement: Browse Up Next
`up_next` SHALL list the items of the Up Next queue that have an id, each with the id
`queue:<id>`, the class `track`, playable, the title or `Unknown`, and the artist and the
duration in whole seconds when known. Queue items without an id SHALL be left out.

#### Scenario: A queue item without an id
- **WHEN** the queue has three items and one has no id
- **THEN** `up_next` lists two items and the total 2

### Requirement: Browse answers from the last known state
The driver SHALL answer `browse_media` from the last known state of the Apple TV, with no request
to it, also while it is not connected. A page uses the page and limit of the request (page 1 and
limit 10 by default, at most 100), and the answer has the total. Another media id SHALL be
answered with code 404 and the text `Unknown media_id: "<id>"`. A failed browse SHALL be logged
as `browse for <entity_id> not done: <error>`.

#### Scenario: An unknown media id
- **WHEN** the Remote sends `browse_media` with `media_id: "movies"`
- **THEN** it gets code 404 with the text `Unknown media_id: "movies"`
- **AND** the log has the line
  `browse for media_player.<key> not done: Not found: Unknown media_id: "movies"`

### Requirement: Play media ids
`play_media` with `queue:<id>` SHALL play the Up Next item with that id. `play_media` with
`app:<bundle id>`, or with a bundle id without the prefix, SHALL open that app, except an app
that is not installed (see the requirement `An app that is not installed is not opened`). An
empty bundle id, or a queue id that is not in Up Next, gives the error `Empty media_id` or
`Item not in Up Next: "<id>"` after the answer (see `command-execution`).

#### Scenario: Open an app from browse
- **WHEN** the Remote sends `play_media` with `media_id: "app:com.apple.TVMusic"`
- **THEN** the Apple TV opens the Music app

### Requirement: Stable media ids and no search
The media player SHALL tell the Remote that the ids of browse are stable. It SHALL NOT offer
search: `search_media` SHALL be answered with code 501.

#### Scenario: A search request
- **WHEN** the Remote sends `search_media` to the media player
- **THEN** it gets code 501

### Requirement: A skip while paused moves the position
While the item is paused, its position is known, MRP is open and the app lists the seek
command, `SKIP_FORWARD` and `SKIP_BACKWARD` SHALL move the position by the skip interval of the
app with a seek, at least to 0 and at most to a known length, unless ratv keeps the app on the
skip. A skip shortly after the last seek SHALL build on its target while the reported position
has not moved away. Otherwise the skip SHALL be sent as a skip. The app can start playback.

#### Scenario: Skip while paused
- **GIVEN** a paused video at 30 s with a skip interval of 10 s
- **WHEN** the Remote sends `SKIP_FORWARD`
- **THEN** the position moves to 40 s

#### Scenario: Held skip while paused
- **GIVEN** a paused video at 30 s with a skip interval of 10 s
- **WHEN** the Remote sends `SKIP_FORWARD` three times, each before the position of the last one
  shows
- **THEN** the position moves to 60 s

#### Scenario: Skip back near the start
- **GIVEN** a paused video at 5 s with a skip interval of 10 s
- **WHEN** the Remote sends `SKIP_BACKWARD`
- **THEN** the position moves to 0 s

#### Scenario: Skip while playing
- **GIVEN** a video that plays
- **WHEN** the Remote sends `SKIP_FORWARD`
- **THEN** the driver sends a skip, as the requirement "Skip commands use the interval of the
  app" says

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

### Requirement: The album artist or the composer fills an empty artist place
`media_artist` SHALL show the artist, or the series name when the artist is empty. When both are
empty and the item is not a video, it SHALL show the album artist, or the composer when the album
artist is empty. A video SHALL never show the album artist or the composer. An item is not a
video when the Apple TV reports audio, an unknown media type or no media type. The driver SHALL
compare and remember items by the artist, the album artist or the composer that it shows.

#### Scenario: A song with an artist
- **WHEN** a song with the artist `Band` and the album artist `Various` plays
- **THEN** `media_artist` is `Band`

#### Scenario: A song with an album artist and no artist
- **WHEN** a song with no artist, no series name, the album artist `Orchestra` and the composer `Writer` plays
- **THEN** `media_artist` is `Orchestra`

#### Scenario: A song with only a composer
- **WHEN** a song with no artist, no series name, no album artist and the composer `Writer` plays
- **THEN** `media_artist` is `Writer`

#### Scenario: A song with none of the three
- **WHEN** a song with no artist, no album artist, no composer and no series name plays
- **THEN** `media_artist` is empty

#### Scenario: Audio with a series name and an album artist
- **WHEN** an audio item with the series name `Show`, no artist and the album artist `Orchestra` plays
- **THEN** `media_artist` is `Show`

#### Scenario: A TV episode with a composer
- **WHEN** a video of the series `Show` with no artist and the composer `Writer` plays
- **THEN** `media_artist` is `Show`

#### Scenario: A movie with a composer
- **WHEN** a video with no series name, no artist and the composer `Writer` plays
- **THEN** `media_artist` is empty

#### Scenario: An unknown media type with a series name
- **WHEN** an item with no media type, the series name `Show`, no artist and the album artist `Orchestra` plays
- **THEN** `media_artist` is `Show`

#### Scenario: An unknown media type without a series name
- **WHEN** an item with no media type, no series name, no artist and the album artist `Orchestra` plays
- **THEN** `media_artist` is `Orchestra`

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

### Requirement: play_pause presses the Play/Pause key when nothing plays
With the play/pause option of the device on, while the Apple TV reports that nothing plays (no
playback state, no title and no command of an app), `play_pause` of the media player and
`PLAY_PAUSE` of the remote entity SHALL press the Play/Pause key one time and SHALL NOT send the
play/pause media command. In every other case, and with the option off, they SHALL send the
media command.

#### Scenario: Nothing plays
- **GIVEN** the option is on and the Apple TV reported that nothing plays
- **WHEN** the Remote sends `play_pause`
- **THEN** the Apple TV gets one press of the Play/Pause key and no play/pause media command

#### Scenario: A paused item
- **GIVEN** the option is on and the Apple TV reported a paused item
- **WHEN** the Remote sends `play_pause`
- **THEN** the Apple TV gets the play/pause media command, and the Play/Pause key is not pressed

#### Scenario: The option is off
- **GIVEN** the option is off and the Apple TV reported that nothing plays
- **WHEN** the Remote sends `play_pause`
- **THEN** the Apple TV gets the play/pause media command

#### Scenario: The remote entity
- **GIVEN** the option is on and the Apple TV reported that nothing plays
- **WHEN** the Remote sends `send_cmd` with `PLAY_PAUSE` to the remote entity
- **THEN** the Apple TV gets one press of the Play/Pause key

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
