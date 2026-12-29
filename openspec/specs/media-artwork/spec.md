# media-artwork Specification

## Purpose

Defines which image the media player shows for the current item, where the image comes from, and
how the driver keeps and serves images that the Apple TV sends without a URL.

## Requirements

### Requirement: Apple image URLs are sent as they are
When the app gives an image URL, the driver SHALL send it in `media_image_url` as it is, with no
download. A URL template with a size SHALL get the size 480 x 480.

#### Scenario: A song with a CDN image
- **WHEN** the Music app gives an image URL template for the song
- **THEN** `media_image_url` is that URL with the size 480 x 480

### Requirement: Image bytes are served by the driver
When the app gives no image URL, the driver SHALL use the image that Companion sends with the
item, or else fetch the image over MRP at a width of 480. It SHALL scale and keep the image, serve
it on the WebSocket port as `/artwork/<name>/normal`, and send that URL in `media_image_url`.
Each Remote SHALL get the URL with the address that it is connected to, unless
`UC_ARTWORK_BASE_URL` sets the start of the URLs.

#### Scenario: An app without an image URL
- **GIVEN** `UC_ARTWORK_BASE_URL` is not set
- **WHEN** an app plays an item with no image URL, and Companion sends a JPEG image for it
- **THEN** `media_image_url` is a URL of the driver with the address that the Remote uses, and a
  GET of it returns the image

### Requirement: The same artwork id keeps its URL
The driver SHALL name a kept image by the artwork id of the Apple TV, so the same image keeps the
same URL and is not stored twice. An image without an artwork id SHALL be named by its data.

#### Scenario: An item plays again
- **WHEN** an item with no image URL plays again with the same artwork id as before
- **THEN** `media_image_url` is the same URL as before

### Requirement: Image cache size limit
The kept images SHALL be in the folder `artwork` of the data folder, at most 16 MB (16,000,000
bytes) by default. `UC_ARTWORK_CACHE_SIZE_MB` SHALL set another limit; by a rule of the library,
`0` keeps at most 8 MiB in memory only, and a value that cannot be read stops the start (see
`driver-runtime`). At the limit, the images not used for the longest time SHALL be removed. An
image that cannot be kept SHALL be sent in the message, and is not shown when it is too large.

#### Scenario: The cache is full
- **WHEN** the default limit applies and a new image would make the kept images larger than
  16 MB
- **THEN** the driver removes the images that were not used for the longest time

#### Scenario: A cache size that cannot be used
- **WHEN** the driver starts with `UC_ARTWORK_CACHE_SIZE_MB` set to `abc`
- **THEN** the driver does not start (see `driver-runtime`)

### Requirement: Image formats
Only JPEG, PNG, WebP and GIF images SHALL be shown. An image in another format, for example
HEIC, SHALL NOT be shown: the rule for a failed fetch or load applies.

#### Scenario: A HEIC image
- **WHEN** the Apple TV sends a HEIC image for the item
- **THEN** the driver logs the warning `[<name>] artwork failed: <reason>` and does not show
  the image

### Requirement: No image while nothing is known to play
The driver SHALL show an image only while a playback state is known. Without an image, it SHALL
send an empty `media_image_url` while the Apple TV is awake. While it is asleep, the clear of the
media attributes applies (see `media-player`).

#### Scenario: Nothing plays any more
- **WHEN** the Apple TV is awake and reports no playback state any more
- **THEN** `media_image_url` is empty

### Requirement: The image of the item before stays while the new one loads
When a new item starts and its image is fetched or loaded, the image that showed before SHALL stay
while the fetch or load runs. When Companion sent the image and the item has an image seen before,
that image SHALL show during the load. A result for an item that no longer plays, or one
that started before a newer image update, SHALL NOT be used.

#### Scenario: The next song
- **GIVEN** the image of a song shows
- **WHEN** the next song starts and the fetch of its image runs
- **THEN** the image of the song before stays while the fetch runs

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

### Requirement: A fetch that finds an image
When a fetch over MRP finds an image, the driver SHALL load it, remember it for the item, and show
it. When the load fails, the rule for a failed fetch or load applies.

#### Scenario: An image from MRP
- **WHEN** an app plays an item with no image URL and no image data, and the fetch finds a JPEG
  image
- **THEN** `media_image_url` is a URL of the driver for that image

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

### Requirement: A fetch or load that fails
When a fetch fails, other than by a closed connection or the answer that no app plays, or a load
fails, other than at the removal of the device or the stop of the driver, the driver SHALL log the
warning `[<name>] artwork failed: <reason>`. It SHALL then show the first of these that exists: the
image that this item showed already; the image seen before for the item; no image. The image of the
item before SHALL NOT stay, also when that item lasted less than 2 s.

#### Scenario: A failed fetch after a short item
- **WHEN** the fetch for a new item fails, the item showed no image yet, the item before lasted
  1 s, and no image was seen before for the item
- **THEN** the driver logs the warning `[<name>] artwork failed: <reason>` and `media_image_url`
  is empty

### Requirement: The answer that no app plays
When the Apple TV answers a fetch that no app plays, the shown image SHALL stay, also when it is
the image of the item before.

#### Scenario: No app plays
- **WHEN** a new item starts while the image of the item before shows, its fetch starts at once,
  and the Apple TV answers the fetch that no app plays
- **THEN** the image of the item before stays

### Requirement: An item that waits for MRP
An item whose image must be fetched SHALL wait while MRP is not connected or the first now playing
value over MRP is not used yet (see `device-state-sync`). While it waits, the driver SHALL show the
first of these that exists, as after a fetch that finds no image: the image that this item showed
already; the image of the item before, if that item lasted less than 2 s; the image seen before for
the item; no image. It SHALL NOT remember the image of the item before for this item.

#### Scenario: MRP is not connected yet
- **GIVEN** a program with a title and no artist or album showed an image that the driver served
- **WHEN** the program plays again after an item that lasted 1 min, while only Companion is
  connected and no image data comes
- **THEN** the media player shows the image seen before for the program until MRP can fetch it

#### Scenario: A channel logo before a program that waits for MRP
- **GIVEN** a program with a title and no artist or album showed an image that the driver served
- **WHEN** a TV app shows an item with a channel logo for 1 s, then the program, while only
  Companion is connected and no image data comes
- **THEN** the media player shows the channel logo until MRP can fetch the image of the program

### Requirement: An item with no metadata gets no image
An item without title, subtitle, artist, album, series name and artwork id, and with no image URL
or image data, SHALL get no image, and the image of the item before SHALL NOT stay. Some apps send
such an item when they close their player.

#### Scenario: An app closes its player
- **WHEN** the Apple TV reports an item with no metadata, no artwork id, no image URL and no image
  data
- **THEN** the driver clears the image

### Requirement: A fetch over a connection that closes
When MRP closes during a fetch and the connection stays open, the fetch SHALL NOT count as failed:
the item waits for MRP, and the fetch SHALL be made again over the next MRP connection. When the
whole connection closes during a fetch, the driver SHALL start the fetch again at the next
connect, or the item waits for MRP.

#### Scenario: MRP closes during a fetch
- **WHEN** MRP closes while the image of the current item is fetched, and MRP connects again
- **THEN** the driver fetches the image again and logs no warning

### Requirement: Images of a removed device are deleted
When a device is removed, the driver SHALL delete its kept images. The images of other devices
SHALL stay. When the images cannot be deleted, the driver SHALL log
`[<name>] cannot remove the artwork: <reason>` and still remove the device.

#### Scenario: Remove one of two devices
- **WHEN** the setup removes one of two configured Apple TVs
- **THEN** the kept images of that Apple TV are deleted and the images of the other stay

#### Scenario: The images cannot be deleted
- **WHEN** the setup removes an Apple TV and its kept images cannot be deleted
- **THEN** the driver logs the warning `[<name>] cannot remove the artwork: <reason>`, and the
  Apple TV is still removed

### Requirement: An item without an image shows the icon of its app
When a playback state is known and the rules of this capability give no image for the item, the
media player SHALL show the kept icon of the app that plays the item. Where another requirement
says "no image" or an empty `media_image_url` for an item, this rule applies after it. Without a
known app or a kept icon for it, `media_image_url` SHALL be empty. An image of the item SHALL
replace the icon. The icon SHALL NOT be remembered as an image of the item.

#### Scenario: A live TV app without images
- **GIVEN** the driver has the icon of a TV app
- **WHEN** the app plays a program and the fetch finds no image
- **THEN** `media_image_url` is a URL of the driver for the icon of the app

#### Scenario: The next item has an image
- **GIVEN** the media player shows the icon of an app for an item without an image
- **WHEN** the next item of the app has an image
- **THEN** the media player shows the image of the item

#### Scenario: No icon for the app
- **WHEN** an item without an image plays in an app that the driver has no icon for
- **THEN** `media_image_url` is empty

#### Scenario: Nothing plays
- **WHEN** the Apple TV is awake and reports no playback state
- **THEN** `media_image_url` is empty, also when the driver has the icon of the current app

### Requirement: App icons are read from the Apple TV
The driver SHALL read the icons over Companion, one app per request and one request at a time,
after it read the app list: when the list has an app without a kept icon that the driver did not
ask for yet, and when the list changed. When the list changed during a read that ends
without an error, the driver SHALL read them again at once. It SHALL NOT read them for each item
or at a fixed interval. A read that fails SHALL be tried again with the next app list read, at
most 3 failed reads in a row.

#### Scenario: The first connect
- **WHEN** the driver connects to an Apple TV for the first time and reads its app list
- **THEN** the driver reads the icon of each app once

#### Scenario: A restart
- **GIVEN** the driver has a kept icon for each app of the Apple TV
- **WHEN** the driver starts again and the app list is the same
- **THEN** the driver sends no icon request

#### Scenario: The Apple TV does not answer the icon request
- **WHEN** the Apple TV answers each icon request with an error
- **THEN** the driver logs the warning 3 times, sends no more icon requests until the app list
  changes or the driver starts again, and items without an image show no image

#### Scenario: The app list changes during a read
- **WHEN** the driver reads a new app list while it reads the icons, and that read of the icons ends without an error
- **THEN** the driver reads the icons again at once

### Requirement: App icons are kept apart from the item images
The driver SHALL keep the icons on disk in the artwork folder, apart from the item images and
their size limit, so that a new item image never removes an icon and a restart keeps the icons.
All kept icons SHALL take at most 10 MB, on disk also when `UC_ARTWORK_CACHE_SIZE_MB` is `0`; an
icon above the limit SHALL NOT be kept. When an app
is no longer in the app list, the driver SHALL delete its icon. The icons of a removed device
SHALL be deleted with its other images.

#### Scenario: An app is removed from the Apple TV
- **WHEN** the app list no longer has an app that the driver has an icon for
- **THEN** the driver deletes the icon of that app

#### Scenario: The image cache is full
- **WHEN** new item images make the driver remove the item images not used for the longest time
- **THEN** the app icons stay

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

### Requirement: A lost connection is not a failed read of the app icons
A read of the icons that fails SHALL be logged as `[<name>] app icons failed: <reason>`. A read
that fails because the connection is closed or not open SHALL be logged at info and SHALL NOT
count as one of the 3 failed reads in a row. Each other failed read SHALL count and be logged as
a warning, also a read whose answer was above the size limit, so that the connection closed.

#### Scenario: The connection closes during the reads
- **WHEN** the connection to the Apple TV closes during 4 reads of the icons in a row
- **THEN** the log has no warning for these reads, and the driver reads the icons again with the next app list read

#### Scenario: An answer above the size limit
- **WHEN** an answer to an icon request is above the size limit and the Companion connection closes for it, 3 times in a row
- **THEN** the driver logs the warning 3 times and sends no more icon requests until the app list changes or the driver starts again
