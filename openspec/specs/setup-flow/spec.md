# setup-flow Specification

## Purpose

Lets a Remote user add, pair, configure, pair again and remove Apple TVs through the setup pages
of the Remote, with clear texts at each failure, and stores nothing until the last page.

## Requirements

### Requirement: The intro page offers the advanced setup
The first page of the setup SHALL be the page of the driver metadata: an English note on what the
setup needs (Apple TV HD or 4K, the PIN on the TV, AirPlay access for anyone on the same network,
Siri on for voice) and the checkbox `Advanced setup` (`uc.expert`), off by default. The ids of the
own fields of the driver SHALL NOT start with `uc.`.

#### Scenario: The intro page
- **WHEN** a user starts the setup of the driver
- **THEN** the page has the note with the id `info` and the unticked checkbox `uc.expert`

### Requirement: A normal first setup searches at once
Without the advanced setup, a first setup SHALL search the network at once, without an address
field. When nothing is found, the page `No device found` SHALL be shown, and _Next_ SHALL search
again. When Apple TVs are found, the page `Choose your Apple TV` SHALL list them.

#### Scenario: Nothing found
- **WHEN** a first setup without the advanced setup finds no Apple TV
- **THEN** the page `No device found` is shown and _Next_ starts a new search

### Requirement: The advanced setup can enter an address or restore a backup
With the advanced setup, a first setup, a reset and an add SHALL first show a page with the
choice to search the network or to enter an address, and, except for an add, to restore a
backup. An address typed on the address page SHALL become the entered address only of the found
Apple TV that has it and stores it (see `device-discovery`).

#### Scenario: An IPv6 address of an Apple TV that also has IPv4
- **WHEN** the user enters an IPv6 address, which is not link-local, of an Apple TV that also has an IPv4 address
- **THEN** the device stores the IPv6 address as its entered address

#### Scenario: A link-local IPv6 address of an Apple TV that also has IPv4
- **WHEN** the user enters a link-local IPv6 address of an Apple TV that also has an IPv4 address
- **THEN** the device stores the IPv4 address and has no entered address

### Requirement: The address page checks the address
An empty address SHALL show the address page again with `Enter the IP address of the Apple TV.`,
and a text that is not an IP address with `Invalid IP address`. When one Apple TV answers at the
address, its pairing SHALL start without the choice page.

#### Scenario: An empty address
- **WHEN** the user leaves the address field empty on the address page
- **THEN** the address page is shown again with the error `Enter the IP address of the Apple TV.`

#### Scenario: A text that is not an address
- **WHEN** the user enters `living-room` on the address page
- **THEN** the address page is shown again with the error `Invalid IP address`

#### Scenario: One Apple TV at the address
- **WHEN** the user enters an address where one Apple TV answers
- **THEN** the pairing of that Apple TV starts without the choice page

### Requirement: A failed search ends the setup with a text
When the scan of a setup search fails, the driver SHALL log `discovery failed: <error>`. A first
setup, a reset, an add and `Pair a device again` SHALL then end with the text
`The search for Apple TV devices failed. Try again.` The error kind SHALL be `TIMEOUT` for a scan
that fails with a timeout, `CONNECTION_REFUSED` for a network error, else `OTHER`.
`Configure a device` SHALL show its page without the dropdown.

#### Scenario: The network is down
- **WHEN** a first setup searches and the scan fails with a network error
- **THEN** the setup ends with `CONNECTION_REFUSED` and
  `The search for Apple TV devices failed. Try again.`

#### Scenario: A scan that fails with a timeout
- **WHEN** `Pair a device again` searches and the scan fails with a timeout
- **THEN** the setup ends with `TIMEOUT` and `The search for Apple TV devices failed. Try again.`

#### Scenario: Configure a device after a failed scan
- **WHEN** the scan of `Configure a device` fails
- **THEN** the options page has no dropdown, and the options of the page are stored

### Requirement: A page shows that the pairing starts
While the driver connects to the chosen Apple TV to start the pairing, the setup SHALL show the
page `Connecting to <name>`. A start that takes longer than 30 s SHALL end the setup with the
error kind `TIMEOUT` and the text `The Apple TV did not answer in time. Make sure it is on.`, and
the log SHALL warn `pairing did not start within 30s`.

#### Scenario: An Apple TV that does not answer
- **WHEN** the start of a pairing takes more than 30 s
- **THEN** the setup ends with `The Apple TV did not answer in time. Make sure it is on.`, the log warns `pairing did not start within 30s`, and nothing is stored

### Requirement: The PIN page asks until the PIN has only digits
After the pairing started, the page `Enter the PIN` SHALL ask for the PIN shown on the Apple TV.
The field asks the Remote for 4 digits (`^[0-9]{4}$`). The PIN SHALL be trimmed and kept as text,
so a leading zero stays. An empty PIN SHALL show the page again with `Missing PIN`, and a PIN
with a character that is not a digit with `The PIN must have only digits`, without a new
pairing.

#### Scenario: A typing error
- **WHEN** the user enters `12a4` on the PIN page
- **THEN** the PIN page is shown again with `The PIN must have only digits` and the Apple TV keeps its PIN

#### Scenario: A PIN with a leading zero
- **WHEN** the user enters `0123`
- **THEN** the driver sends `0123` to the Apple TV

### Requirement: A failed pairing ends the setup with a kind and a text
A failed pairing SHALL end the setup with an error kind and an English text: the third wrong PIN of
a setup with `AUTHORIZATION_ERROR` and `The Apple TV did not accept the PIN.`, and a socket error
(for example a refused connect, a reset connection or a network that is down) with
`CONNECTION_REFUSED` and
`The Apple TV could not be reached. Make sure it is on and on the same network.` Nothing SHALL be
stored. The log SHALL warn `pairing failed: <error>`.

#### Scenario: A wrong PIN
- **GIVEN** the user entered two wrong PINs in this setup
- **WHEN** the user enters a third PIN that the Apple TV does not accept
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and `The Apple TV did not accept the PIN.`,
  the log warns `pairing failed: <error>`, and nothing is stored

#### Scenario: An Apple TV that cannot be reached
- **WHEN** the Apple TV refuses the connect, or resets the connection during the pairing
- **THEN** the setup ends with `CONNECTION_REFUSED` and `The Apple TV could not be reached. Make sure it is on and on the same network.`

### Requirement: Other pairing failures have their own texts
Other pairing errors that the Apple TV reports SHALL end the setup with `AUTHORIZATION_ERROR` and
`The pairing with the Apple TV failed. Try again later.` A pairing that gets no answer SHALL give
`TIMEOUT` with the timeout text. Any other error, for which no other requirement of this spec
gives a text, SHALL give `OTHER` and the text of the UC Rust integration library
(`ucr-integration`) for an unexpected failure.

#### Scenario: Too many tries
- **WHEN** the Apple TV refuses the pairing because it allows no more tries
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and `The pairing with the Apple TV failed. Try again later.`

### Requirement: The device page follows the PIN of a new device
After the PIN of a new device, the page `Apple TV settings` SHALL show the checkbox
`Change volume on all connected devices` (`global_volume`, on for a new device). With the
advanced setup it SHALL also show the IP address field (`address`), filled only with an
entered address, and the Siri protocol (`siri_mode`: `Auto (Companion, else MRP)` or
`MRP only`). A field that the page does not show SHALL keep its value. A new device SHALL have the
Siri mode Auto.

#### Scenario: Normal setup
- **WHEN** a user pairs a new Apple TV without the advanced setup
- **THEN** the device page has only the volume checkbox, and the device is stored with the Siri mode Auto

### Requirement: An address field that is not valid is asked again
A text in the IP address field of the device page or of the options page that is not an IP address
SHALL show the page again with `Invalid IP address`.

#### Scenario: An address that is not valid
- **WHEN** the user enters a text that is not an IP address in the address field of the device page
- **THEN** the device page is shown again with the error `Invalid IP address`

### Requirement: One rule decides the entered address
On every setup path, an address in a shown address field SHALL become the entered (manual)
address. Without one, the address SHALL stay while the Apple TV of the device still has it or
was not found; else the device SHALL take the address of the found Apple TV, if it has one. An
empty field SHALL end the manual address; without the field, it SHALL stay only while the Apple TV
of the device still has the address or was not found.

#### Scenario: The Apple TV moved
- **WHEN** a device with an entered address is configured without the advanced setup and its Apple TV is found at another address
- **THEN** the device takes the found address and the entered address ends

#### Scenario: The Apple TV was not found
- **WHEN** a device with an entered address is configured and the search does not find its Apple TV
- **THEN** the entered address stays

#### Scenario: The Apple TV moved and has no address to store
- **WHEN** a device with an entered address is configured without the advanced setup and its Apple TV is found only with link-local IPv6 addresses
- **THEN** the address stays and the entered address ends

### Requirement: A link to another Apple TV ends the entered address
A link of a device to another Apple TV SHALL take the address of that Apple TV, if it has one, and
SHALL end the entered address, unless the page has an address field with an address in it.

#### Scenario: A link without the advanced setup
- **WHEN** a device with an entered address is linked to another Apple TV on the options page without the advanced setup
- **THEN** the device has the address of that Apple TV and no entered address

### Requirement: The menu offers the own actions
A setup of a configured driver SHALL show a menu with `Add a new device`, `Remove a device`,
`Remove all devices and set up again` and `Configure a device`. With the advanced setup the menu
SHALL also offer the backup when a device is configured, the restore, `Pair a device again`, and
`Change the log level` as its last item. With one device, an own action SHALL use it without the
device page; `Remove a device` SHALL still show the page.

#### Scenario: The advanced menu
- **WHEN** a user starts the setup of a configured driver with the advanced setup
- **THEN** the menu offers add, remove, reset, backup, restore, configure a device, pair a device again and the log level

### Requirement: Configure a device searches and shows the options page
`Configure a device` SHALL show `Searching for Apple TV devices` during a search, and then the
page `Configure <name>`, with the dropdown `Apple TV on the network`, the volume option, and with
the advanced setup the address and the Siri protocol. Apple TVs of other configured devices
SHALL be hidden. When the user chooses another Apple TV, the device SHALL take its identifiers and
keep its name and key, and the log SHALL say `linked to`.

#### Scenario: Another Apple TV after a tvOS update
- **WHEN** the user chooses a found Apple TV that is not the one of the device
- **THEN** the device takes the identifiers of that Apple TV, keeps its name and key, and the log says `linked to`

### Requirement: The options page keeps the link when the device is not found
When the Apple TV of the device is not found, the dropdown SHALL end with the selected item
`Not in the list: no change`, which keeps the identifiers. When the search finds no Apple TV other
than those of other configured devices, the page SHALL have no dropdown. The Apple TV of the device
itself SHALL keep the stored identifiers. The other options SHALL be saved in each case.

#### Scenario: The Apple TV is not found
- **WHEN** the user configures a device whose Apple TV is not found and changes the volume option
- **THEN** the identifiers stay and the new volume option is stored

### Requirement: Pair a device again keeps the device
`Pair a device again` SHALL first look for the configured Apple TV. When it is not found, the setup
SHALL end with `NOT_FOUND` and
`The Apple TV was not found. Make sure it is on and on the same network.` Else it SHALL pair as a
new pairing does, and the device SHALL keep its key, name, options and unknown fields and get the
new pairing key and identifiers.

#### Scenario: A pairing that the Apple TV rejected
- **WHEN** the user pairs a device again that rejected the pairing key
- **THEN** after the PIN the device has a new pairing key and the same entity ids

### Requirement: A device that rejected the pairing is marked
The list of configured devices in the setup SHALL show a device whose Apple TV rejected the
pairing key in its last connect as `! <name> (<key>): Pair again`, and an own action SHALL have
the first marked device selected. A device where another device answers at the address, or that
cannot be reached, SHALL NOT be marked. With one configured device, an own action shows no device
list, so the mark shows only on the page of `Remove a device`.

#### Scenario: A reset of the Apple TV
- **WHEN** an Apple TV was reset and rejects the pairing key of the driver at a connect
- **THEN** the device list of `Pair a device again` shows `! <name> (<key>): Pair again` with that device selected

#### Scenario: Only one configured device
- **WHEN** only one device is configured and its Apple TV rejected the pairing key
- **THEN** an own action shows no device list, so the mark is seen only on the remove page

### Requirement: The mark of a rejected pairing ends
The mark SHALL end with the next other connection status of the device, when the device is
removed, and after a panic of the device.

#### Scenario: The mark ends
- **WHEN** the marked device starts a new connect, is removed, or its actor or link panics
- **THEN** the mark is gone

### Requirement: A first setup and a reset keep matching devices
A first setup and a reset SHALL replace all configured devices, but only when an Apple TV is
paired; an abort SHALL keep them. A paired Apple TV of a configured device SHALL keep the key,
name, volume option, Siri mode and unknown fields of that device, so its entity ids stay.

#### Scenario: An aborted reset
- **WHEN** the user starts a reset and aborts at the PIN page
- **THEN** all configured devices stay

#### Scenario: A reset that pairs a configured Apple TV
- **WHEN** a reset pairs the Apple TV of a configured device
- **THEN** that device keeps its key and its options, and the other devices are removed

### Requirement: A setup keeps what the driver found meanwhile
When a setup stores a device that is stored already, the values that the running driver found
and stored while the setup ran SHALL stay where the setup did not change them: the name always,
the identifiers and the address unless the setup paired the device again or linked it to
another Apple TV, and never an entered address. A restore has its own rule (see
`setup-backup-restore`).

#### Scenario: A new name during the options page
- **WHEN** the Apple TV is renamed while the user is on the options page of its device
- **THEN** the device is stored with the options of the page and the new name

### Requirement: An aborted setup stores nothing
The driver SHALL run one setup at a time. It SHALL abort a setup when its Remote sends
`abort_driver_setup` or disconnects, and when the setup runs longer than `UC_SETUP_TIMEOUT` seconds
(no limit when it is unset or `0`); such a setup SHALL end with `TIMEOUT`. An abort SHALL drop a
running search or pairing. Nothing SHALL be stored before the last page.

#### Scenario: Abort at the PIN page
- **WHEN** the Remote aborts the setup while the PIN page is shown
- **THEN** the pairing ends and nothing is stored

### Requirement: The setup texts are English where the driver gives them
The pages of the driver SHALL be in English. For some pages of the library the driver SHALL give
own English texts (for example the menu title `What do you want to do?` and the reset item
`Remove all devices and set up again`); in other languages these pages SHALL keep the texts of
the library.

#### Scenario: The menu in English
- **WHEN** the Remote shows the setup menu in English
- **THEN** the title is `What do you want to do?`

### Requirement: A wrong PIN asks for the new PIN
For the first two wrong PINs of a setup, the driver SHALL start a new pairing, show the PIN page
again with `The Apple TV did not accept the PIN. Enter the new PIN that it shows now.` and log
`wrong PIN <n> of 3, pairing again: <error>`. Some failed starts of the new pairing SHALL be tried
again (see the requirement `A start after a wrong PIN is tried again for a short time`). Another
error, or an abort, after a wrong PIN SHALL end the setup as it would without the wrong PIN.

#### Scenario: A wrong PIN, then the new PIN
- **WHEN** the user enters a wrong PIN, and then the new PIN that the Apple TV shows
- **THEN** the PIN page is shown again with
  `The Apple TV did not accept the PIN. Enter the new PIN that it shows now.`, the log has
  `wrong PIN 1 of 3, pairing again: <error>`, and the setup goes on with the new PIN

#### Scenario: Another error after a wrong PIN
- **GIVEN** the user entered one wrong PIN
- **WHEN** the Apple TV resets the connection when the next PIN is sent
- **THEN** the setup ends with `CONNECTION_REFUSED` and nothing is stored

#### Scenario: An abort after a wrong PIN
- **GIVEN** the PIN page is shown again after a wrong PIN
- **WHEN** the Remote aborts the setup
- **THEN** the pairing ends and nothing is stored

### Requirement: A start after a wrong PIN is tried again for a short time
After a wrong PIN, a start of the new pairing that fails because the Apple TV is busy, cannot pair
now or asks to wait, the network is down or changes, a connection is refused or lost, or no answer
comes in time SHALL be tried again after 1 s with the log
`pairing start failed, again in 1s: <error>`. No try SHALL begin later than 10 s after the first.
The 30 s limit SHALL cover all tries of one new pairing. Other failures, and the first start of a
setup, SHALL NOT be tried again.

#### Scenario: A new start that the Apple TV refuses for a short time
- **GIVEN** the user entered one wrong PIN
- **WHEN** the Apple TV refuses the next start of a pairing, and accepts the start 1 s later
- **THEN** the log has `pairing start failed, again in 1s: <error>`, and the PIN page is shown
  again with `The Apple TV did not accept the PIN. Enter the new PIN that it shows now.`

#### Scenario: A new start that the Apple TV still refuses after 10 s
- **GIVEN** the user entered one wrong PIN
- **WHEN** the Apple TV refuses each start of the new pairing with a pairing error for over 10 s
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and
  `The pairing with the Apple TV failed. Try again later.`, the log warns
  `pairing failed: <error>`, and nothing is stored

#### Scenario: Too many tries after a wrong PIN
- **GIVEN** the user entered one wrong PIN
- **WHEN** the Apple TV refuses the next start of a pairing because it allows no more tries
- **THEN** the start is not tried again, and the setup ends with `AUTHORIZATION_ERROR` and
  `The pairing with the Apple TV failed. Try again later.`

#### Scenario: A refused first start
- **WHEN** the Apple TV refuses the first start of a pairing in a setup with a pairing error, for
  example because it is busy
- **THEN** the start is not tried again, and the setup ends with `AUTHORIZATION_ERROR` and
  `The pairing with the Apple TV failed. Try again later.`

### Requirement: A pairing that the Apple TV ends has its own text
When the connection to the Apple TV closes while a pairing starts or after the PIN was sent, the
setup SHALL end with the error kind `OTHER` and the text
`The Apple TV ended the pairing. Try again.` Nothing SHALL be stored. The log SHALL warn
`pairing failed: <error>`.

#### Scenario: The Apple TV closes the connection after the PIN
- **WHEN** the Apple TV closes the connection after the user entered the PIN
- **THEN** the setup ends with `OTHER` and `The Apple TV ended the pairing. Try again.`, the log
  warns `pairing failed: <error>`, and nothing is stored

### Requirement: A found name is cleaned and identifiers are not changed
The setup SHALL remove each control character and each line separator (U+2028, U+2029) from the
name and the model of a found Apple TV, and SHALL cut each of them to 255 characters. It SHALL NOT
change an identifier. A found Apple TV whose main identifier is empty, or is not one line of at
most 255 characters, SHALL be left out of the setup. Such a further identifier SHALL NOT be
stored. The log SHALL write a found name and model in quotes, with escapes.

#### Scenario: A name with a line break
- **WHEN** a pairing gives a device whose found name has a line break
- **THEN** the device is stored with the name without the line break

#### Scenario: A name that is too long
- **WHEN** a pairing gives a device whose found name has 300 characters
- **THEN** the device is stored with the first 255 characters as its name

#### Scenario: An Apple TV with an empty identifier
- **WHEN** a search finds an Apple TV whose main identifier is empty
- **THEN** the choice page and the dropdown of the options page do not have it

### Requirement: A found Apple TV without a name gets one
When the name of a found Apple TV is empty after the cleaning, the setup SHALL take the cleaned
model as the name. When the model is empty too, the name SHALL be `Apple TV`. The pages of the
setup SHALL show this name, and a new device SHALL be stored with it.

#### Scenario: An empty name with a model
- **WHEN** a search finds an Apple TV with an empty name and the model `AppleTV14,1`
- **THEN** the choice page shows it as `AppleTV14,1`, and a pairing stores a new device with that
  name

#### Scenario: An empty name without a model
- **WHEN** a search finds an Apple TV with an empty name and no model
- **THEN** its name is `Apple TV`

#### Scenario: A name of only control characters
- **WHEN** a search finds an Apple TV whose name has only control characters
- **THEN** its name is the model, or `Apple TV` without a model

### Requirement: A device that fails the check ends the setup
A device of a setup that would fail the check of a stored device SHALL NOT be stored. The setup
SHALL end with `OTHER` and the library text for a configuration that cannot be stored, and the
log SHALL warn `["<name>"] cannot be stored: <reason>`, without other values. The reasons are
those of the check of a device (see `device-store`).

#### Scenario: A device that fails the check
- **WHEN** a setup gives a device that fails the check of a stored device
- **THEN** the setup ends with `OTHER` and nothing changes

### Requirement: Pair a device again shows the search page
While `Pair a device again` looks for the configured Apple TV, the setup SHALL show the page
`Searching for Apple TV devices`.

#### Scenario: A search that takes long
- **WHEN** the search of `Pair a device again` takes some seconds
- **THEN** the Remote shows `Searching for Apple TV devices` until the search ends

### Requirement: The play/pause option is in the advanced setup
With the advanced setup, the device page and the options page SHALL show the checkbox
`When nothing plays, play/pause goes to the app on the screen` (`play_pause_key`) after the Siri
protocol. It SHALL be on for a new device. A page that does not show it SHALL keep its value.
When a setup changes the value, the device SHALL connect again, so that the new value is used.

#### Scenario: A new device
- **WHEN** a user pairs a new Apple TV without the advanced setup
- **THEN** the device is stored with the play/pause option on

#### Scenario: The option is turned off
- **GIVEN** a configured device with the play/pause option on
- **WHEN** the user unticks the checkbox on the options page of the advanced setup
- **THEN** the device is stored with the option off, and the driver connects to the Apple TV again

#### Scenario: Configure without the advanced setup
- **GIVEN** a configured device with the play/pause option off
- **WHEN** the user configures the device without the advanced setup
- **THEN** the options page has no play/pause checkbox, and the option stays off

### Requirement: An Apple TV that requires an AirPlay password gets the password page
When the found Apple TV announces that it requires an AirPlay password, a pairing SHALL show the
page `AirPlay password` in place of the PIN page, after the page `Connecting to <name>`, with the
password field `airplay_password`, labeled `Enter the AirPlay password of <name>`. The driver SHALL
send no pattern and no value for the field, also when the page shows again. An Apple TV that does
not announce it SHALL get the PIN page.

#### Scenario: Require Password is on
- **WHEN** a user pairs a new Apple TV that announces that it requires an AirPlay password
- **THEN** the page `AirPlay password` follows the page `Connecting to <name>`, no PIN page shows,
  and the device page follows the password

#### Scenario: Require Password is off
- **WHEN** a user pairs a new Apple TV that does not announce it
- **THEN** the PIN page shows, the device page follows the PIN, and the device is stored without
  an AirPlay password

### Requirement: The pairing ends with the AirPlay password
The setup SHALL end the pairing with the entered AirPlay password in place of a PIN, and SHALL
store the password with the device. It SHALL make no other connect to the Apple TV to check the
password: a pairing that ends shows that the Apple TV accepted it.

#### Scenario: The right password
- **WHEN** the user enters the right password on the password page of a new Apple TV
- **THEN** the pairing ends, the device page follows, and the device is stored with the password

### Requirement: The AirPlay password is used as entered
The setup SHALL take the AirPlay password as the user entered it: every character is allowed,
also letters outside ASCII, digits, special characters and spaces, and nothing is trimmed or
changed. This rule holds for the password page and for the password field of `Configure <name>`.

#### Scenario: Letters outside ASCII and special characters
- **WHEN** the user enters `Blåbär & grädde 100%` as the AirPlay password
- **THEN** the setup sends and stores exactly this text

#### Scenario: A space at the end
- **WHEN** the user enters a password that ends with a space
- **THEN** the space is part of the password

### Requirement: An AirPlay password that is empty or too long is asked again
On the password page, an empty or missing password SHALL show the page again with
`Enter the AirPlay password.` On the password page and on `Configure <name>`, a password of more
than 255 characters SHALL show the page again with
`The AirPlay password is too long (255 characters at most).` Nothing SHALL be sent to the Apple
TV for such a password, and the pairing SHALL stay as it is.

#### Scenario: An empty password
- **WHEN** the user confirms the password page with an empty field
- **THEN** the page shows again with `Enter the AirPlay password.`, without a new pairing

#### Scenario: A password that is too long
- **WHEN** the user enters a password of 256 characters
- **THEN** the page shows again with `The AirPlay password is too long (255 characters at most).`

### Requirement: A wrong AirPlay password asks again
For the first two AirPlay passwords of a setup that the Apple TV does not accept, the driver
SHALL start a new pairing, show the password page again with
`The Apple TV did not accept the AirPlay password.` and log
`wrong AirPlay password <n> of 3, pairing again: <error>`, never the password. A failed start of
the new pairing SHALL be tried again as after a wrong PIN. Another error, or an abort, SHALL end
the setup as it would without the wrong password.

#### Scenario: A wrong password, then the right one
- **WHEN** the user enters a wrong password, and then the right one
- **THEN** the password page is shown again with
  `The Apple TV did not accept the AirPlay password.`, the log has
  `wrong AirPlay password 1 of 3, pairing again: <error>`, and the setup goes on with the right
  password

#### Scenario: A new start that the Apple TV refuses for a short time
- **GIVEN** the user entered one wrong password
- **WHEN** the Apple TV refuses the next start of a pairing, and accepts the start 1 s later
- **THEN** the log has `pairing start failed, again in 1s: <error>`, and the password page is
  shown again

#### Scenario: Another error after a wrong password
- **GIVEN** the user entered one wrong password
- **WHEN** the Apple TV resets the connection when the next password is sent
- **THEN** the setup ends with `CONNECTION_REFUSED` and nothing is stored

### Requirement: The third wrong AirPlay password ends the setup
The third AirPlay password of a setup that the Apple TV does not accept SHALL end the setup with
`AUTHORIZATION_ERROR` and `The Apple TV did not accept the AirPlay password.` Nothing SHALL be
stored, and the log SHALL warn `pairing failed: <error>`. So one setup SHALL send at most 3
wrong passwords.

#### Scenario: Three wrong passwords
- **GIVEN** the user entered two wrong passwords in this setup
- **WHEN** the user enters a third password that the Apple TV does not accept
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and
  `The Apple TV did not accept the AirPlay password.`, and nothing is stored

### Requirement: A pairing of a configured Apple TV asks for the AirPlay password each time
When a pairing is for the Apple TV of a configured device (`Pair a device again`, or another
setup that pairs it) and the Apple TV announces that it requires an AirPlay password, the
password page SHALL show, also when the device has a stored password. A stored password SHALL NOT
be used for a pairing. The entered password SHALL replace the stored one. When the Apple TV does
not announce it, the PIN page SHALL show, and the device SHALL keep its stored password.

#### Scenario: A device with a stored password is paired again
- **WHEN** the user pairs a device again that has a stored AirPlay password, and its Apple TV
  announces that it requires one
- **THEN** the password page shows, and the device is stored with the entered password

#### Scenario: The Apple TV does not announce it
- **WHEN** the user pairs a device again whose Apple TV does not announce it
- **THEN** the PIN page shows, and the device keeps its stored password

### Requirement: The PIN page says what to do when no PIN shows
The page `Enter the PIN` SHALL also show the text
`If the Apple TV shows no PIN, "Require Password" is on in its AirPlay settings. Start the setup again, or turn the setting off for the pairing.`
An Apple TV with the setting on shows no PIN, and the setup shows the PIN page for it when the
search did not see that the Apple TV requires a password.

#### Scenario: The search did not see the setting
- **WHEN** the user pairs an Apple TV with `Require Password` on that does not announce it yet
- **THEN** the PIN page shows with the text, and a new setup shows the password page when the
  search sees the setting

### Requirement: Configure a device has the AirPlay password field
The page `Configure <name>` SHALL have the password field `airplay_password`, labeled
`AirPlay password`, when the Apple TV of the device was found and announces that it requires
one, when the device has the mark `AirPlay password needed`, or when the device has a stored
password. The driver SHALL send no pattern and no value for the field. An empty or missing
value SHALL keep the stored password. The setup SHALL make no connect to check the password of
this page.

#### Scenario: A new password
- **WHEN** the user enters a new AirPlay password on the configure page
- **THEN** the device is stored with the new password

#### Scenario: An empty field with a stored password
- **WHEN** the user confirms the configure page with an empty password field
- **THEN** the stored password stays

#### Scenario: No password is needed
- **WHEN** the Apple TV does not announce it, the device has no mark and no stored password
- **THEN** the configure page has no password field

### Requirement: The configure page says that the AirPlay password is needed
While the device has the mark `AirPlay password needed`, the page `Configure <name>` SHALL show
the text `The Apple TV asks for an AirPlay password.` above the password field.

#### Scenario: Only one configured device
- **WHEN** only one device is configured, it is marked, and the user opens `Configure a device`
- **THEN** the page `Configure <name>` shows `The Apple TV asks for an AirPlay password.` and the
  password field

### Requirement: The configure page accepts an empty AirPlay password field
An empty password field on `Configure <name>` SHALL be accepted in every case, also when the
Apple TV announces that it requires a password and the device has no stored password, and also
for a marked device, so that the other options can be stored. A device without a stored password
SHALL then stay without one. An empty field SHALL store no password, SHALL keep the mark and
SHALL start no MRP connect by itself.

#### Scenario: Announced and not stored
- **WHEN** the Apple TV announces that it requires a password, none is stored, and the user
  changes the volume option and leaves the password field empty
- **THEN** the volume option is stored, and the device has no password

#### Scenario: Marked, and the Apple TV is not found
- **WHEN** a marked device without a stored password is not found, and the user changes the
  volume option and leaves the password field empty
- **THEN** the volume option is stored, and the mark stays

### Requirement: A device that needs an AirPlay password is marked
The list of configured devices in the setup SHALL show a device as
`! <name> (<key>): AirPlay password needed` when, in its last MRP connect, the Apple TV asked for
an AirPlay password that the driver did not have, did not accept the stored one, or had locked its
password check. A device that also rejected the pairing key SHALL show `Pair again`, not this
mark. An own action SHALL have the first marked device selected. With one configured device, an
own action shows no device list.

#### Scenario: Require Password is turned on after the setup
- **GIVEN** two configured devices
- **WHEN** the Apple TV of one asks for an AirPlay password and the device has none stored
- **THEN** the device list of `Configure a device` shows
  `! <name> (<key>): AirPlay password needed` with that device selected

#### Scenario: The password check is locked
- **WHEN** the Apple TV of a device with a stored password has locked its password check after
  wrong passwords
- **THEN** the device list shows `! <name> (<key>): AirPlay password needed`

#### Scenario: Both marks
- **WHEN** a device rejected the pairing key after it was marked for the AirPlay password
- **THEN** the device list shows `! <name> (<key>): Pair again`

### Requirement: The mark of a needed AirPlay password ends
The mark SHALL end when MRP connects, when a setup stores an AirPlay password for the device
(also the stored one, entered again), when a setup or a restore stores another AirPlay password,
pairing, address or identifiers for the device, when the device is removed, and after a panic of
the device. A disconnect SHALL keep the mark.

#### Scenario: Another password is entered
- **WHEN** the user stores another AirPlay password for a marked device
- **THEN** the mark is gone, and it comes back when the Apple TV does not accept the new password

#### Scenario: The stored password is entered again
- **WHEN** the user enters the stored password again on the configure page of a marked device
- **THEN** the mark is gone, and it comes back when the Apple TV does not accept the password

#### Scenario: Require Password is turned off, no password is stored
- **WHEN** the user turns `Require Password` off, a Remote asks for a marked device without a
  stored password, and MRP connects
- **THEN** the mark is gone

#### Scenario: The device is paired again
- **WHEN** the user pairs a marked device again while no Remote uses it
- **THEN** the mark is gone, and it comes back when the Apple TV refuses the password at the next
  connect

#### Scenario: A disconnect
- **WHEN** a marked device disconnects because no Remote uses it
- **THEN** the mark stays

### Requirement: A pairing is not started with an Apple TV that allows only its home
When the found Apple TV announces that `Allow Access` in its AirPlay settings is
`Only People Sharing This Home`, a pairing SHALL NOT start. The setup SHALL end with
`AUTHORIZATION_ERROR` and the text
`The Apple TV allows only people of its home. Change "Allow Access" in its AirPlay settings and try again.`
The page `Connecting to <name>` SHALL NOT show, and nothing SHALL be stored. The log SHALL warn
`pairing not started: <name> allows only people of its home`.

#### Scenario: A new Apple TV announces the setting
- **WHEN** the user chooses a found Apple TV that announces the setting
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and the text, no PIN page and no password
  page shows, and nothing is stored

#### Scenario: Pair a device again
- **WHEN** the user starts `Pair a device again` for a device whose Apple TV announces the
  setting in the search of that action
- **THEN** the setup ends with the same kind and text, and the device keeps its stored pairing

#### Scenario: The setting was changed and the setup starts again
- **GIVEN** a setup ended with this text
- **WHEN** the user changes the setting on the Apple TV and starts the setup again
- **THEN** the new search reads the value again, and the pairing starts

### Requirement: A pairing that is refused for home-only access has the same text
When the start of a pairing fails because the Apple TV allows only people of its home, for an
Apple TV that did not announce the setting, the setup SHALL end with `AUTHORIZATION_ERROR` and
the text of the requirement
`A pairing is not started with an Apple TV that allows only its home`. The driver SHALL NOT try
the start again. The log SHALL warn `pairing failed: <error>`. This is an exception to the
requirement `Other pairing failures have their own texts`.

#### Scenario: The setting is on and was not announced
- **WHEN** the Apple TV refuses the start of the pairing because of the setting
- **THEN** the setup ends with `AUTHORIZATION_ERROR` and the text, and nothing is stored

#### Scenario: After a wrong PIN
- **GIVEN** the user entered a wrong PIN in this setup
- **WHEN** the start of the next pairing is refused because of the setting
- **THEN** the setup ends with the text at once, and the start is not tried again

### Requirement: A device whose Apple TV allows only its home is marked
The list of configured devices in the setup SHALL show a device as
`! <name> (<key>): Change Allow Access on the Apple TV` when the Apple TV refused the last MRP
connect of the device because it allows only people of its home. A device that also has the mark
`Pair again` or `AirPlay password needed` SHALL show that mark, not this one. An own action
SHALL have the first marked device selected.

#### Scenario: The setting is turned on after the setup
- **GIVEN** two configured devices
- **WHEN** the Apple TV of one refuses the MRP connect because of the setting
- **THEN** the device list of `Configure a device` shows
  `! <name> (<key>): Change Allow Access on the Apple TV` with that device selected

#### Scenario: Two marks
- **WHEN** a device has this mark and the mark `AirPlay password needed`
- **THEN** the device list shows `! <name> (<key>): AirPlay password needed`

### Requirement: The mark for home-only access ends
The mark SHALL end when MRP connects, when an MRP connect ends with an AirPlay password error,
when a setup or a restore stores another pairing, address or identifiers for the device, when
the device is removed, and after a panic of the device. A disconnect and a new MRP try SHALL
keep the mark.

#### Scenario: The setting is changed
- **WHEN** the user changes the setting on the Apple TV, a Remote asks for the marked device,
  and MRP connects
- **THEN** the mark is gone

#### Scenario: The setting stays
- **WHEN** a Remote asks for the marked device and the Apple TV refuses the MRP connect again
- **THEN** the mark stays the whole time

#### Scenario: The device is removed
- **WHEN** the marked device is removed
- **THEN** the mark is gone

### Requirement: The configure page says that Allow Access blocks the media info
While the device has the mark `Change Allow Access on the Apple TV`, the page `Configure <name>`
SHALL show the text
`The Apple TV allows only people of its home. Change "Allow Access" in its AirPlay settings to get media info, volume and outputs.`
as its first field. A device without the mark SHALL NOT show it, and a device that also has the
mark `AirPlay password needed` SHALL show only the text of that mark.

#### Scenario: Only one configured device
- **WHEN** only one device is configured, it is marked, and the user opens `Configure a device`
- **THEN** the page `Configure <name>` shows the text

#### Scenario: Not marked
- **WHEN** the user opens `Configure a device` for a device without the mark
- **THEN** the page does not show the text

#### Scenario: Two marks
- **WHEN** the user opens `Configure a device` for a device with both marks
- **THEN** the page shows `The Apple TV asks for an AirPlay password.` and not this text
