# Spec Delta

## ADDED Requirements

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
