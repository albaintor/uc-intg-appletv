# Spec Delta

## MODIFIED Requirements

### Requirement: App icons are read from the Apple TV
The driver SHALL read the icons over Companion, one app per request and one request at a time,
after it read the app list: when the list has an app without a kept icon that the driver did not
ask for yet, and when the list changed. When the list changed during a read of the icons, the
driver SHALL read them again when that read ends. It SHALL NOT read them for each item or at a
fixed interval. A read that fails SHALL be tried again with the next app list read, at most 3
failed reads in a row.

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

## ADDED Requirements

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
