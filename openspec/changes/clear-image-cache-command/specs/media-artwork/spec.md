# Spec Delta

## ADDED Requirements

### Requirement: The command that forgets the images seen before
`CLEAR_IMAGE_CACHE` SHALL make the driver forget the images seen before for all items of the
Apple TV, and which item keys channels share. When the image of the current item is an image
that the driver serves, the driver SHALL drop it and ask for the image of the item again, as for
a new item. An Apple image URL, the app icons and the stored image files SHALL stay. A command
with only this name SHALL get `OK` at once and SHALL send no command to the Apple TV.

#### Scenario: A wrong image seen before
- **GIVEN** the media player shows an image seen before for a program, and the Apple TV has no
  image for the program
- **WHEN** the Remote sends the simple command `CLEAR_IMAGE_CACHE`
- **THEN** the media player shows the icon of the app, also when the program plays again

#### Scenario: An item with an image of the Apple TV
- **GIVEN** the media player shows an image that the driver fetched from the Apple TV for a song
- **WHEN** the Remote sends the simple command `CLEAR_IMAGE_CACHE`
- **THEN** the driver fetches the image of the song again, and the media player shows it

#### Scenario: An item with an image URL
- **WHEN** the media player shows an Apple image URL and the Remote sends `CLEAR_IMAGE_CACHE`
- **THEN** the media player keeps the URL

#### Scenario: The Apple TV is not connected
- **GIVEN** the Apple TV is not connected, the image of the last item is an image seen before,
  and the driver has no image data of Companion for the item
- **WHEN** the Remote sends the simple command `CLEAR_IMAGE_CACHE`
- **THEN** the Remote gets `OK`, and the driver starts no connect
- **AND** at the next connect, the driver asks for the image of the item again, and the image
  seen before does not show

#### Scenario: The name in a sequence
- **WHEN** the Remote sends `send_cmd_sequence` with `CLEAR_IMAGE_CACHE` and `HOME`
- **THEN** the driver forgets the images when the command comes, and the Apple TV gets the Home
  key as without `CLEAR_IMAGE_CACHE`

#### Scenario: The rest of a sequence is dropped
- **GIVEN** 8 commands wait for the Apple TV
- **WHEN** the Remote sends `send_cmd_sequence` with `CLEAR_IMAGE_CACHE` and `HOME`
- **THEN** the Home key is not sent, as without `CLEAR_IMAGE_CACHE`, and the images seen before
  are forgotten

#### Scenario: After a pairing error
- **GIVEN** the Apple TV rejected the pairing of the driver
- **WHEN** the Remote sends the simple command `CLEAR_IMAGE_CACHE`
- **THEN** the Remote gets `OK`
