# device-connection Specification

## Purpose

Keeps the connection of the driver to each Apple TV: how it connects with Companion and MRP, how
it connects again after a loss, and which status it keeps for each Apple TV. The entity
availability is in `remote-presence`.

## Requirements

### Requirement: Each Apple TV has one connection status
The driver SHALL keep one connection status for each Apple TV: disconnected, connecting, connected,
or a pairing error. A new device SHALL start disconnected. A connect starts only while the device
is wanted: while a Remote uses the device (see `remote-presence`) or a command needs it (see
`command-execution`). The status sets the availability of the entities (see `remote-presence`).

#### Scenario: A new device starts disconnected
- **WHEN** the driver adds a configured Apple TV
- **THEN** its status is disconnected and no connect runs until a Remote uses the device or a
  command comes

### Requirement: A connect tries the last address first, then searches
A connect SHALL first use the endpoints of the last connect that worked. When there are none, or
they fail while the network of the driver is up, the driver SHALL search the network for the device
by its identifiers and connect at the found endpoints. The log line of a connect names the time it
took and how the address was found: `[<name>] connected in <ms> ms (last address)` or `(scan)`.
When only Companion connects, the line is
`[<name>] Companion connected in <ms> ms (<how>), MRP next`.

#### Scenario: The Apple TV has a new IP address
- **GIVEN** the Apple TV got a new IP address since the last connect
- **WHEN** the connect at the last endpoints fails
- **THEN** the driver searches the network, finds the Apple TV by its identifiers and connects at
  the new address

### Requirement: A pairing error at the last address searches for the device
When the last endpoints answer with a pairing error, the driver SHALL search for the device. When
the search finds it at another IP address, the driver SHALL log
`[<name>] another device is at <old address>, using the new address` and connect there. When the
search does not find it, the connect SHALL count as a failed try, not as a pairing error, and the
driver SHALL forget the last endpoints.

#### Scenario: Another device has the old address
- **GIVEN** the last endpoints answer with a pairing error
- **WHEN** the search finds the Apple TV at another IP address
- **THEN** the driver logs `[<name>] another device is at <old address>, using the new address`
  and connects at the new address

#### Scenario: Another device has the old address and the Apple TV is gone
- **GIVEN** the last endpoints answer with a pairing error
- **WHEN** the search does not find the Apple TV
- **THEN** the connect counts as a failed try, not as a pairing error, and the next connect starts
  with the search

### Requirement: Values found by a connect are used at once
When the search of a connect or of a missing-protocol try finds a new name, new identifiers or a new
address of the Apple TV, the driver SHALL use them at once and give them to the device store (see
`device-store`).

#### Scenario: A new address is found
- **WHEN** a connect finds the Apple TV at a new address
- **THEN** the driver uses the new address for later connects and the device store gets it

### Requirement: Companion connects first and MRP joins after it
The driver SHALL connect Companion first. When Companion connects alone, the status SHALL become
connected at once, and MRP SHALL connect next in the background (the MRP join). When Companion
fails for a reason other than a network that is not ready, the driver SHALL then try MRP alone.
When Companion takes longer than 0.5 s, it SHALL also start MRP alone at the same time. So a device
with only MRP still connects. When both connect during that race, both are used and there is no
join.

#### Scenario: Companion is fast
- **WHEN** Companion connects in about 30 ms
- **THEN** the status is connected, and MRP connects after it

#### Scenario: Companion is slow
- **WHEN** Companion has not connected after 0.5 s
- **THEN** the driver also starts an MRP connect at the same time

#### Scenario: Companion fails
- **WHEN** the Companion connect fails for a reason other than a network that is not ready
- **THEN** the driver tries MRP alone, and the device is connected with MRP only if that works

### Requirement: Commands and Siri in Auto wait at most 0.5 s for the MRP join
While MRP joins after a connect with Companion only, a command, and a Siri start in the Siri mode
Auto, SHALL wait for MRP at most 0.5 s from the start of the join, and then run with the protocols
that are open. A failed join SHALL log a line that starts with
`[<name>] MRP did not connect: <error>.` and ends with the MRP line of
`A connection can have only one protocol`, and clear the MRP state, as a connect without MRP does.

#### Scenario: MRP is slow
- **GIVEN** Companion connected and MRP joins
- **WHEN** a command comes and MRP is still not open after 0.5 s
- **THEN** the command runs over Companion

### Requirement: A connect step that stalls is started again once
When a required connect step of a protocol gets no answer in 0.5 s, the connect of that protocol
SHALL start again once. After the Remote leaves standby, its Wi-Fi can drop packets for a short
time, and a lost packet would otherwise wait for the TCP resend.

#### Scenario: A lost packet during the connect
- **WHEN** a connect step of a protocol gets no answer in 0.5 s
- **THEN** the connect of that protocol starts again once, and does not wait for the TCP resend

### Requirement: The wait between failed connects grows
After a failed connect, the driver SHALL connect again after a wait of 0.5 s, doubled for each
further failed try, at most 5 s, shortened at random by up to a fifth. The wait SHALL count from
the start of the failed connect, or from the end of a connection that was not stable, and SHALL be
at least 50 ms. The wait SHALL run only while the device is wanted.

#### Scenario: Three failed connects in a row
- **WHEN** three connects in a row fail at once
- **THEN** the waits before the next connects are at most 0.5 s, 1 s and 2 s

#### Scenario: Many failed connects in a row
- **WHEN** ten connects in a row fail at once
- **THEN** the wait before the next connect is at most 5 s

### Requirement: A Remote use, a command or a standby ends the wait
When a Remote starts to use the device or a command comes while the next connect waits, the driver
SHALL connect at once, and the waits SHALL start again from 0.5 s. A disconnect that a Remote asks
for (standby) SHALL stop a running or waiting connect and plan no further connect. A standby that
the driver finds together with its end has its own rule (see `remote-presence`).

#### Scenario: A Remote or a command ends the wait
- **GIVEN** a connect failed and the next connect waits
- **WHEN** a Remote leaves standby or a command comes
- **THEN** the driver connects at once, and the waits start again from 0.5 s

#### Scenario: The Remote goes to standby
- **WHEN** the Remote goes to standby while a connect runs or the next connect waits
- **THEN** the connect stops and no further connect is planned

### Requirement: A failed connect plans the next connect
When a connect fails, or a connection that was up for less than 30 s is lost, the driver SHALL plan
the next connect after the wait, except as the requirements on a network that is not ready, a Remote
that asks during a connect and a pairing that is not valid say. The driver SHALL log
`[<name>] connect failed: <error>`, or `[<name>] not found on the network` when the search does not
find the device.

#### Scenario: A short connection is lost
- **WHEN** a connection that was up for 10 s closes on both protocols while the device is wanted
- **THEN** the next connect waits

#### Scenario: The device is not found
- **WHEN** the search does not find the Apple TV
- **THEN** the driver logs `[<name>] not found on the network` and the connect counts as a failed
  try

### Requirement: A lost connection is logged
When both protocols close while the driver did not ask for it, the driver SHALL log
`[<name>] connection closed: <error>`, or `[<name>] connection closed` when the close has no reason.
What follows depends on how long the connection was up, as the requirements on a lost connection
say.

#### Scenario: The Apple TV loses power
- **WHEN** both protocols close with an error
- **THEN** the log has `[<name>] connection closed: <error>`

### Requirement: A stable connection that is lost connects again at once
When both protocols of a connection that was up for 30 s or more close while the device is wanted,
the driver SHALL log `[<name>] connection was stable, reconnecting at once` and connect again at
once, with the status connecting. When that connect fails, the next connect SHALL wait as after a
failed connect.

#### Scenario: The connect at once fails
- **WHEN** the connect at once after a stable loss fails
- **THEN** the next connect waits

### Requirement: Three timeouts in 60 s connect again or close
When 3 commands or state reads time out within 60 s while the device is wanted, the driver SHALL log
`[<name>] 3 timeouts in 60 s, reconnecting` and connect again at once, as after a stable loss.
During the wait of a requested disconnect, it SHALL log `[<name>] 3 timeouts in 60 s, closing` and
close at once. Commands that work in between do not reset the count, because they can use the other
protocol.

#### Scenario: One protocol stops answering
- **WHEN** the third command in 40 s times out
- **THEN** the driver closes the connection and connects again at once

#### Scenario: Timeouts during the wait of a requested disconnect
- **GIVEN** the Remote went to standby, and the driver waits for a running command before it closes
- **WHEN** the third timeout in 60 s comes
- **THEN** the driver logs `[<name>] 3 timeouts in 60 s, closing` and closes the connection at once

### Requirement: A new pairing, address or identifiers connect again
When a wanted device gets another pairing, credentials, address, set of identifiers or
play/pause option, the driver SHALL log `[<name>] configuration changed, reconnecting` and
connect again at once with the new values. Waiting commands and Siri starts from before are
dropped (see `command-execution`, `siri-voice`). A device that is not wanted uses the new values
at its next connect. A new play/pause option alone SHALL NOT end the pairing error status.

#### Scenario: The device is paired again
- **GIVEN** the device is connected and a Remote uses it
- **WHEN** a setup stores new credentials for it
- **THEN** the driver closes the connection and connects with the new credentials at once

#### Scenario: The play/pause option changes
- **GIVEN** the device is connected and a Remote uses it
- **WHEN** a setup stores another play/pause option for it
- **THEN** the driver logs `[<name>] configuration changed, reconnecting` and connects again at once

#### Scenario: The play/pause option changes with a pairing error
- **GIVEN** the device has the pairing error status
- **WHEN** a setup stores another play/pause option for it
- **THEN** the status stays and the driver does not connect

### Requirement: A network that is not ready is tried again every 50 ms
When a connect fails because the network is not ready or has no route to the Apple TV, for example
right after the Remote left standby, the driver SHALL try again every 50 ms, for up to 3 s from the
first such failure, and keep the status connecting during these tries. After the 3 s the driver
SHALL log the warning `[<name>] connect failed: <error>` once, log `[<name>] network not ready` at
debug level, and use the normal wait.

#### Scenario: Wi-Fi comes up after 400 ms
- **WHEN** the network of the Remote is ready 400 ms after it left standby
- **THEN** a connect within about 50 ms after that works, and the status stayed connecting

#### Scenario: The network stays down
- **WHEN** a connect still fails because the network is not ready 3 s after the first such failure
- **THEN** the log has one warning for that connect, `[<name>] connect failed: <error>`

### Requirement: A Remote that asks during a connect gets a connect at once
When a Remote asks for the device while a connect runs, the driver SHALL start the count of failed
tries again, and open the 3 s window for a network that is not ready again when it has ended. If
that connect fails for a reason other than a pairing error or a network that is not ready, the
driver SHALL log `[<name>] connect asked during the failed connect, connecting again`, set the
status disconnected, and start the next connect at once. A command SHALL NOT do this.

#### Scenario: The Remote leaves standby during a slow connect
- **GIVEN** a connect runs
- **WHEN** a Remote leaves standby and the running connect then fails
- **THEN** the next connect starts at once and not after the wait

### Requirement: A pairing that is not valid stops the connects
When the Apple TV rejects the credentials or another device answers, at found endpoints or at last
endpoints that a search confirms, the driver SHALL log
`[<name>] pairing is not valid anymore, pair again: <error>`, set the pairing error status, and not
connect again until a Remote asks to connect or a new pairing, address or identifiers come. The
status SHALL stay after a disconnect. A command in this status SHALL start no connect and gets an
error (see `command-execution`).

#### Scenario: The Apple TV was reset
- **WHEN** the Apple TV rejects the stored credentials
- **THEN** the log tells to pair again, and no connect is tried until a Remote asks for the device
  again or the device is paired again

### Requirement: A connection can have only one protocol
A connection SHALL count as connected with only Companion or only MRP open. The driver SHALL log
what is missing, as `[<name>] not connected: <features>` at a connect, or as
`[<name>] Mrp closed. <features>` or `[<name>] Companion closed. <features>` when one protocol
closes, with `: <error>` after `closed` when the close has a reason. It SHALL clear the state that
came from the closed protocol, and connect the missing protocol again while the other stays open.

#### Scenario: MRP closes
- **GIVEN** both protocols are open
- **WHEN** MRP closes and Companion stays open
- **THEN** the status stays connected, the volume and the outputs are cleared, the log line ends
  with the MRP line,
  `MRP: artist, album, some images, volume state, mute, outputs, languages, chapters, Up Next, seek, stop, shuffle, repeat, playback speed, like and dislike are not available`,
  and the driver connects MRP again

#### Scenario: Companion closes
- **WHEN** Companion closes and MRP stays open
- **THEN** the power state becomes unknown, the log line ends with the Companion line,
  `Companion: power, apps, accounts, swipes, captions toggle, Control Center, Guide, channel keys and Screensaver are not available`,
  and the driver connects Companion again

### Requirement: Missing protocols are tried again with growing waits
The driver SHALL try a missing protocol at once, then after 1, 2, 5, 10 and 30 s, and then every
30 s. A try SHALL use the known endpoints first, and search the network when the device refuses
the connect or an endpoint is not known. A try that connects SHALL keep the open protocol and its
requests, log `[<name>] <protocols> connected in <ms> ms`, and start the waits again from 1 s.

#### Scenario: MRP comes back after an app change
- **WHEN** MRP closes and its port refuses connects for a few seconds
- **THEN** the tries go on with growing waits, and the first try that works opens MRP while
  Companion stays connected

### Requirement: Missing-protocol tries pause while the device is busy
No missing-protocol try SHALL start while a Siri session runs or a fast forward or rewind is active,
because a new handle starts the connection tasks again. The MRP join is not skipped. While the
network is not ready, a try SHALL run every 50 ms for up to 3 s.

#### Scenario: Siri runs
- **WHEN** the wait for a missing-protocol try ends while Siri listens
- **THEN** the try is skipped, and the next wait starts

### Requirement: A pairing error stops the missing-protocol tries
A pairing error of a missing-protocol try SHALL stop the tries until the next connect. Outside the
MRP join, the driver SHALL log a line that starts with
`[<name>] missing protocols not connected, pairing not accepted: <error>.` and ends with
`No more tries until the next connect`. In the MRP join, it SHALL log the line of a failed join and
then `[<name>] no more tries until the next connect`.

#### Scenario: A pairing error during the MRP join
- **GIVEN** Companion connected and MRP joins
- **WHEN** the MRP connect of the join fails with a pairing error
- **THEN** the driver logs the line that starts with `[<name>] MRP did not connect: <error>.`,
  then `[<name>] no more tries until the next connect`, and tries no missing protocol until the
  next connect

### Requirement: A requested disconnect waits for a running command
When the driver closes a connection because it is not wanted anymore, for example at Remote standby,
it SHALL first wait up to 2 s for a single command that is running, and then close. A long remote
run is ended and not waited for (see `command-execution`). Commands that wait behind it are dropped
(see `command-execution`). A connect or command that comes during the wait SHALL keep the
connection.

#### Scenario: Power off before standby
- **GIVEN** a power off command runs
- **WHEN** the Remote goes to standby
- **THEN** the power off is sent first, then the connection closes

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

### Requirement: A refusal for home-only access stops the missing-protocol tries
An access refusal is an MRP connect that fails because `Allow Access` in the AirPlay settings of
the Apple TV is `Only People Sharing This Home`. After an access refusal the driver SHALL stop
the missing-protocol tries, keep the Companion connection, and mark the device (see
`setup-flow`). The status SHALL stay connected. This is an exception to the requirements
`Companion connects first and MRP joins after it` and
`Missing protocols are tried again with growing waits`.

#### Scenario: The MRP join is refused
- **GIVEN** Companion connected and MRP joins
- **WHEN** the MRP connect fails with an access refusal
- **THEN** the status stays connected, the keys and the power commands work, no missing protocol
  is tried, and the device is marked

#### Scenario: A later try is refused
- **GIVEN** a device that is connected with Companion only and tries MRP with growing waits
- **WHEN** a try fails with an access refusal
- **THEN** the tries stop, and the device is marked

### Requirement: MRP is tried again after an access refusal at a connect and when a Remote asks
After an access refusal the driver SHALL make no MRP connect until the device starts a new connect,
a Remote asks for the device, a setup stores an AirPlay password for it, or a setup or a restore
stores another AirPlay password, pairing, address or identifiers for it. Then MRP SHALL be tried
again, and an access refusal SHALL stop the tries again. A command that finds the end of a standby
counts as a Remote that asks.

#### Scenario: A Remote wakes and the setting stays
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** a Remote asks for the device, for example after its standby
- **THEN** one MRP try starts, the same refusal stops the tries again, and Companion stays
  connected

#### Scenario: The setting is changed
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the user changes the setting on the Apple TV, and a Remote asks for the device
- **THEN** MRP connects

#### Scenario: The connection is lost and comes back
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the connection is lost and the device connects again on its own
- **THEN** that connect tries MRP

#### Scenario: An AirPlay password is stored
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the user stores an AirPlay password for the device in the setup
- **THEN** one MRP try starts with that password

#### Scenario: No Remote asks
- **GIVEN** a device that is connected with Companion only after an access refusal
- **WHEN** the connection stays open and no Remote asks for the device
- **THEN** no MRP connect starts

### Requirement: An access refusal is logged once per refusal
An access refusal that stops the tries and is not the end of an MRP join SHALL log one warning
that names the device, the error, what the Remote does not show without MRP, and that
`Allow Access` in the AirPlay settings of the Apple TV must be changed. After a failed MRP join,
the warning of the join has the error, and the driver SHALL log one info line that names the
device and the setting. While no MRP connect is made, no line SHALL repeat.

#### Scenario: The MRP join is refused
- **WHEN** the MRP join fails with an access refusal
- **THEN** the log has the warning of the failed join with the error, and one info line that
  names the setting

#### Scenario: A later try is refused
- **WHEN** a missing-protocol try that is not the join fails with an access refusal
- **THEN** the log has one warning that names the error and the setting

#### Scenario: No tries
- **WHEN** the device stays connected with Companion only for an hour and no Remote asks
- **THEN** the log has no new line about the setting

### Requirement: An access refusal without Companion is a failed connect
When a connect of the device ends with an access refusal and without a Companion connection, the
driver SHALL handle it as a failed connect: the status and the wait before the next connect
follow the rules of a failed connect, and the device SHALL be marked.

#### Scenario: Only MRP can be reached
- **WHEN** Companion cannot connect and the MRP connect fails with an access refusal
- **THEN** the log has one warning that names the setting and the line of the failed connect,
  the next connect follows after its wait, and the device is marked

#### Scenario: Only the AirPlay service is known
- **GIVEN** the driver knows only the AirPlay service of the device from its last connect
- **WHEN** the connect there fails with an access refusal, and the search finds no Companion
  service
- **THEN** the connect ends as for a device that is not found, and the device is marked
