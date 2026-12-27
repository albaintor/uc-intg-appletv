# Spec Delta

## ADDED Requirements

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
ask for yet, and when the list changed. It SHALL NOT read them for each item or at a fixed
interval. A read that fails SHALL be logged as `[<name>] app icons failed: <reason>` and tried
again with the next app list read, at most 3 failed reads in a row.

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
