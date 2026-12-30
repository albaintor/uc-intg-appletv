# Spec Delta

## ADDED Requirements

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
