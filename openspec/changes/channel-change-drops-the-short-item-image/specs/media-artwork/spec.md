# Spec Delta

## MODIFIED Requirements

### Requirement: An image seen before for the item
The driver SHALL remember the image of the last 32 items, by title, artist and album. It SHALL
remember only images that it serves itself, never Apple image URLs. Items without title, artist
and album SHALL get no image seen before. When an item key gets another image, the newest image
SHALL be the image seen before for it.

#### Scenario: One title with different images
- **GIVEN** a program with a title and no artist or album showed a program image, and later a
  channel logo, that the driver served
- **WHEN** the program plays again while only Companion is connected and no image data comes
- **THEN** the media player shows the channel logo

### Requirement: A fetch that finds no image
When a fetch finds no image, the driver SHALL show the first of these that exists: the image that
this item showed already; the image of the item before, if that item lasted less than 2 s, counted
from its last new artwork id when it got one; the image seen before for the item; no image. Some
apps send a channel logo with a short first item, then the program without an image. The image of
the item before SHALL NOT be remembered for this item.

#### Scenario: A channel logo before the program
- **WHEN** a TV app shows an item with a channel logo for 1 s, then the program, and the fetch
  for the program finds no image
- **THEN** the program shows the channel logo

#### Scenario: No image and a long item before
- **WHEN** the fetch for a new item finds no image, the item showed no image yet, the item before
  lasted 1 min, and no image was seen before for the item
- **THEN** `media_image_url` is empty

#### Scenario: A channel logo before a program with an image seen before
- **GIVEN** a program with a title and no artist or album showed an image that the driver served
- **WHEN** a TV app shows an item with a channel logo for 1 s, then the program, and the fetch for
  the program finds no image
- **THEN** the program shows the channel logo, and the image seen before for the program stays
  remembered

#### Scenario: The program plays again after a long item
- **GIVEN** a program without an image showed the channel logo of a short item before it, and no
  image was seen before for the program
- **WHEN** the program plays again after an item that lasted 1 min, and the fetch finds no image
- **THEN** the media player does not show the channel logo

## ADDED Requirements

### Requirement: A channel key ends the stay of the image of the item before
Each channel up or channel down key that the driver sends SHALL count for the next item change,
one key for one change, for 10 s after the last key. An item without an image that starts with
such a change SHALL NOT keep the image of the item before, also when that item lasted less than
2 s, after a fetch that finds no image and while it waits for MRP. The image seen before for the
item, or else no image, SHALL show.

#### Scenario: A channel change in a short item
- **GIVEN** a TV app shows a program with an image
- **WHEN** the Remote sends channel down 1 s after the program started, and the fetch for the
  program of the next channel finds no image
- **THEN** the image of the program before does not stay, and it is not shown when the program of
  the next channel plays again

#### Scenario: Two fast channel changes
- **GIVEN** a TV app shows a program with an image
- **WHEN** the Remote sends channel down twice within 1 s, the app shows the program of the next
  channel for 1 s and then the program of the channel after it, and no fetch finds an image
- **THEN** none of the two programs shows the image of the program before it

#### Scenario: A channel key that changes nothing
- **WHEN** the Remote sends channel down, the item does not change for 10 s, then a TV app shows
  an item with a channel logo for 1 s, then a program, and the fetch for the program finds no image
- **THEN** the program shows the channel logo

#### Scenario: A channel logo after a channel change
- **WHEN** the Remote sends channel down, then the TV app shows an item with a channel logo for
  1 s, then the program, and the fetch for the program finds no image
- **THEN** the program shows the channel logo
