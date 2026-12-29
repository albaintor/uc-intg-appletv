# Spec Delta

## MODIFIED Requirements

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
