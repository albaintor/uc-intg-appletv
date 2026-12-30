# Spec Delta

## ADDED Requirements

### Requirement: The stored AirPlay password is sent at each connect
A device with a stored AirPlay password SHALL send it when the Apple TV asks for it, at each
connect of MRP: the connect of the device, the MRP join and each missing-protocol try. A device
without a stored password SHALL send none.

#### Scenario: Require Password is on and the password is stored
- **WHEN** a device with the right stored AirPlay password connects
- **THEN** MRP connects, and the media info, the volume state and the outputs are shown

### Requirement: An AirPlay password error stops the missing-protocol tries
A password error is an MRP connect that fails because the Apple TV asks for an AirPlay password
that the device does not have, does not accept the stored one, or has locked its password check
after wrong passwords. After a password error the driver SHALL stop the missing-protocol tries,
keep the Companion connection, and mark the device (see `setup-flow`). The status SHALL stay
connected.

#### Scenario: No password is stored
- **GIVEN** Companion connected and MRP joins
- **WHEN** the MRP connect fails because the Apple TV asks for a password
- **THEN** the status stays connected, the keys and the power commands work, no missing protocol
  is tried, and the device is marked

#### Scenario: The stored password is not accepted
- **GIVEN** Companion connected and MRP joins
- **WHEN** the MRP connect fails because the Apple TV does not accept the stored password
- **THEN** the status stays connected, no missing protocol is tried, and the device is marked

#### Scenario: The Apple TV locked the password check
- **GIVEN** Companion connected and MRP joins with a stored password
- **WHEN** the MRP connect fails because the Apple TV has locked its password check
- **THEN** the status stays connected, no missing protocol is tried, and the device is marked

### Requirement: A stored AirPlay password that was not accepted is not sent again
After a password error of a device with a stored password, the driver SHALL make no MRP connect
until a setup stores an AirPlay password for the device (also the same one, entered again), a
setup or a restore stores another AirPlay password, pairing, address or identifiers for it, or
the driver or the device starts again. A Remote that asks for the device, a command, a lost
connection, a failed connect, a disconnect and a search SHALL NOT start one.

#### Scenario: A Remote wakes
- **GIVEN** a device whose Apple TV did not accept the stored password
- **WHEN** a Remote asks for the device, for example after its standby
- **THEN** only Companion is used, and no password is sent

#### Scenario: The connection is lost and comes back
- **GIVEN** a device whose Apple TV did not accept the stored password
- **WHEN** the connection is lost and the device connects again on its own
- **THEN** only Companion connects, and no password is sent

#### Scenario: Require Password is turned off
- **GIVEN** a device whose Apple TV did not accept the stored password
- **WHEN** the user turns `Require Password` off, and a Remote asks for the device
- **THEN** MRP stays not connected until the user enters the password again in the setup, or
  the driver starts again

#### Scenario: The lock of the password check ends
- **GIVEN** a device whose Apple TV locked its password check
- **WHEN** the lock ends
- **THEN** MRP stays not connected until the user enters the password again in the setup, or
  the driver starts again, also when the stored password is the right one

### Requirement: A device without a stored AirPlay password tries MRP when a Remote asks
After a password error of a device without a stored password, the driver SHALL make no MRP
connect until a Remote asks for the device, or one of the events of the requirement
`A stored AirPlay password that was not accepted is not sent again` comes. Then the MRP tries
SHALL start again, and a password error SHALL stop them again. A lost connection, a failed
connect, a disconnect, a search and a command that starts a connect SHALL NOT start them.

#### Scenario: A Remote wakes
- **GIVEN** a device without a stored password that is connected with Companion only after a
  password error
- **WHEN** a Remote asks for the device, for example after its standby
- **THEN** the MRP tries start again, and the same error stops them again

#### Scenario: A command finds the end of a standby
- **GIVEN** a device without a stored password that is connected with Companion only after a
  password error
- **WHEN** a command comes before the Remote has told that its standby ended
- **THEN** this counts as a Remote that asks for the device, and the MRP tries start again

#### Scenario: The connection is lost and comes back
- **GIVEN** a device without a stored password that is connected with Companion only after a
  password error
- **WHEN** the connection is lost and the device connects again on its own
- **THEN** only Companion connects, and MRP is not tried

#### Scenario: Require Password is turned off
- **GIVEN** a device without a stored password that is connected with Companion only after a
  password error
- **WHEN** the user turns `Require Password` off, and a Remote asks for the device
- **THEN** MRP connects

### Requirement: A refused AirPlay password is remembered only while the device runs
The driver SHALL remember a password error only while the device runs. After a start of the
driver, and after a new start of the device (after a panic, or when a setup or a restore starts a
device that did not run), the first connect of the device SHALL try MRP again, with the stored
password if there is one, also when a command starts that connect.

#### Scenario: The driver starts again
- **GIVEN** a device whose Apple TV did not accept the stored password
- **WHEN** the driver starts again and a command starts the first connect of the device
- **THEN** MRP is tried, and the same error stops the tries and marks the device again

#### Scenario: A panic of the device
- **WHEN** the device starts again after a panic while the Apple TV still refuses the password
- **THEN** MRP is tried once more, and the device is marked again

### Requirement: MRP is left out while the AirPlay password is refused
While the driver makes no MRP connect after a password error, it SHALL leave out the MRP join and
the MRP connect alone. This is an exception to the requirement
`Companion connects first and MRP joins after it`. A device that can be reached only over MRP
SHALL then not connect: its connect fails and is logged as for a device that is not found.

#### Scenario: Companion is slow after a password error
- **GIVEN** the Apple TV refused the AirPlay password of the device
- **WHEN** a connect of the device runs and Companion has not connected after 0.5 s
- **THEN** no MRP connect starts

#### Scenario: Companion connects after a password error
- **GIVEN** the Apple TV refused the AirPlay password of the device
- **WHEN** the device connects again on its own and Companion connects
- **THEN** the status is connected, and no MRP join starts

### Requirement: A password error without Companion keeps the connects for Companion
When the Companion connect fails and the MRP connect of the same connect fails with a password
error, the device SHALL be marked, and the connects after a failed connect SHALL go on without
MRP. After a password error, the same connect of the device SHALL send no password again, also
when it searches the network and connects a second time.

#### Scenario: Companion cannot connect and the password is wrong
- **GIVEN** a device whose Companion connect fails
- **WHEN** the MRP connect fails with a password error
- **THEN** the device is marked, the connect sends no password again after the error, and the
  next connects try Companion only

#### Scenario: Companion comes back
- **GIVEN** the connects go on for Companion only after a password error
- **WHEN** a Companion connect works
- **THEN** the status is connected, and MRP is not tried

#### Scenario: Only the AirPlay service is known
- **WHEN** the device knows only the AirPlay service of the Apple TV and the MRP connect fails
  with a password error
- **THEN** the device is marked, and the next connects search for the device and send no password

### Requirement: An AirPlay password error is logged once per error
Outside the MRP join, the driver SHALL log one warning for a password error:
`[<name>] MRP not connected, <case>: <error>.`, then the text of the lost features as in the
warning of a failed join, then the advice of the case. In the MRP join, it SHALL log the warning
of a failed join and then, at info level, `[<name>] <case>. <advice>`. The requirement
`The log line of a password error names the case` has the texts.

#### Scenario: A password error during the MRP join
- **GIVEN** Companion connected and MRP joins
- **WHEN** the MRP connect of the join fails because the stored password is not accepted
- **THEN** the driver logs the line that starts with `[<name>] MRP did not connect: <error>.`,
  then
  `[<name>] AirPlay password not accepted. Enter it again in the setup. No more tries until then`

#### Scenario: A password error without Companion
- **WHEN** the Companion connect fails and the MRP connect fails because the Apple TV asks for a
  password that the device does not have
- **THEN** the log has one warning that starts with
  `[<name>] MRP not connected, AirPlay password needed:`, and the line of the failed connect

### Requirement: The log line of a password error names the case
Without a stored password, `<case>` SHALL be `AirPlay password needed` and `<advice>`
`Set it in the setup. No more tries until a Remote asks for the device`. For a stored password
that is not accepted: `AirPlay password not accepted` and
`Enter it again in the setup. No more tries until then`. For a locked check:
`the Apple TV locked the AirPlay password check after wrong passwords` and
`Enter the password again in the setup later. No more tries until then`.

#### Scenario: No password is stored
- **GIVEN** Companion connected and MRP joins, and the device has no stored password
- **WHEN** the MRP connect of the join fails because the Apple TV asks for a password
- **THEN** the info line is
  `[<name>] AirPlay password needed. Set it in the setup. No more tries until a Remote asks for the device`

#### Scenario: The Apple TV locked the password check
- **GIVEN** Companion connected and MRP joins with a stored password
- **WHEN** the MRP connect of the join fails because the Apple TV has locked its password check
- **THEN** the info line is
  `[<name>] the Apple TV locked the AirPlay password check after wrong passwords. Enter the password again in the setup later. No more tries until then`

### Requirement: A connect that leaves out MRP logs no password line
A connect that leaves out MRP because the password is refused SHALL log the line of a connection
without MRP, `[<name>] not connected: <features>`, as each connect without MRP does, and no line
about the password.

#### Scenario: The connection is lost and comes back after a password error
- **GIVEN** the Apple TV refused the AirPlay password of the device
- **WHEN** the device connects again on its own with Companion only
- **THEN** the log has `[<name>] not connected:` with the MRP line, and no new line about the
  password

### Requirement: A stored AirPlay password tries MRP at once
When a setup stores an AirPlay password (also the stored one, entered again), or a restore stores
another one, for a device that is connected without MRP and wanted, the driver SHALL start a
missing-protocol try for MRP with it, and start the waits of the tries again. A device with MRP
open SHALL keep its connection. A device that is not connected or not wanted SHALL start no
connect because of the password; its next connect uses it, or a try when it is wanted again
while still connected.

#### Scenario: The password is entered for a marked device
- **GIVEN** a device that is connected with Companion only and stopped its tries after a password
  error
- **WHEN** the user stores the right password
- **THEN** MRP connects at once while Companion stays connected

#### Scenario: The same password is entered again
- **GIVEN** a device that is connected with Companion only, whose Apple TV did not accept the
  stored password
- **WHEN** the user enters the stored password again on the configure page
- **THEN** the driver tries MRP with it at once; a password error of that try stops the tries
  again, and after another error the tries go on with their waits

#### Scenario: An empty password field
- **GIVEN** a device that is connected with Companion only after a password error
- **WHEN** the user confirms the configure page with an empty password field
- **THEN** no MRP connect starts

#### Scenario: A new password in the wait of a disconnect
- **GIVEN** a device that is connected with Companion only and is in the wait of a disconnect
- **WHEN** the user stores another password, and a command then keeps the connection
- **THEN** MRP is tried with the new password

#### Scenario: A password that was refused before is stored again
- **GIVEN** a device whose Apple TV refused a password, and another password stored after it
- **WHEN** the user stores the first password again
- **THEN** the driver tries MRP with it at once

#### Scenario: A new password together with a new address
- **WHEN** the user stores another password and another address in one step
- **THEN** the device connects again as for a new address, with the new password, and the mark is
  gone

#### Scenario: A new password while MRP is open
- **WHEN** the user stores another password for a device with MRP open
- **THEN** the connection stays, and the next connect uses the new password

### Requirement: A password error of an earlier password is ignored
When an MRP connect that started with an earlier password, or with none, ends with a password
error after another password was stored, the driver SHALL NOT mark the device and SHALL NOT stop
the tries. It SHALL try MRP with the new password. A change of another option of the device
during an MRP connect SHALL NOT send a refused password again.

#### Scenario: A new password while a try runs
- **GIVEN** an MRP try runs with the earlier password
- **WHEN** the user stores the right password and the running try then fails with a password error
- **THEN** the device is not marked, and MRP is tried again with the new password

#### Scenario: A new password while the device connects
- **GIVEN** a connect of the device runs with the earlier password
- **WHEN** the user stores the right password, and the connect ends with Companion and a password
  error of MRP
- **THEN** the device is not marked, and MRP joins with the new password

#### Scenario: Another option changes while a try runs
- **GIVEN** an MRP try runs
- **WHEN** the user changes the volume option and the try then fails with a password error
- **THEN** the device is marked, and the password is not sent again
