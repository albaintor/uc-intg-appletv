# Spec Delta

## MODIFIED Requirements

### Requirement: An image seen before for the item
The driver SHALL remember the image of the last 32 items, by title, artist and album. It SHALL
remember only images that it serves itself, never Apple image URLs. Items without title, artist
and album SHALL get no image seen before. When an item key gets another image, the newest image
SHALL be the image seen before for it. An item key that channels share SHALL get no image seen
before.

#### Scenario: One title with different images
- **GIVEN** a program with a title and no artist or album showed a program image, and later a
  channel logo, that the driver served
- **WHEN** the program plays again while only Companion is connected and no image data comes
- **THEN** the media player shows the channel logo

#### Scenario: A title that channels share
- **GIVEN** a program with a title and no artist or album showed an image that the driver served,
  and a channel change showed that channels share the title
- **WHEN** a program with this title plays again and the fetch finds no image
- **THEN** the media player shows no image seen before for the program

## ADDED Requirements

### Requirement: The same title after a channel key is a new item
While a channel key that the driver sent is counted, a now playing value over MRP with the title,
artist and album of the item and a position more than 1 s away from the last known position,
counted on at normal speed also for a paused item, SHALL start a new item on another channel. It
uses the counted key, and its image is asked for like for any new item after a channel key. The
item key SHALL count as shared by channels from then on.

#### Scenario: Two channels with the same title
- **GIVEN** a TV app plays a program with the title "No program information" at 50 s, and the
  media player shows an image seen before for this title
- **WHEN** the Remote sends channel up, the app reports the same title at 46 s, and the fetch finds
  no image
- **THEN** the media player shows the icon of the app, also on later plays of this title

#### Scenario: A channel key that changes nothing
- **WHEN** the Remote sends channel up in an app without channels, and the position of the item
  goes on
- **THEN** the item stays, and its image stays

#### Scenario: The position jumps without a channel key
- **WHEN** the position of the item jumps, and the driver sent no channel key in the 10 s before
- **THEN** the item stays, and its image stays
