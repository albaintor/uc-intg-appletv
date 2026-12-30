# ADR 0037 — An Apple TV that allows only its home is not an error state, and the setup trusts the search value

|                |                                                                                    |
| -------------- | ---------------------------------------------------------------------------------- |
| **Status**     | Accepted, supersedes part of ADR-0006                                              |
| **Supersedes** | [ADR 0006](0006-companion-connects-first-and-mrp-joins-after.md), only this part: after the Apple TV refused an MRP connect because it allows only people of its home, MRP does not join in the background and is not tried again with growing waits, until the next connect of the device, until a Remote asks for it, or until a setup or a restore stores an AirPlay password, pairing, address or identifiers for it. |
| **Date**       | 2026-12-30                                                                         |
| **Deciders**   | uc-intg-appletv maintainers                                                        |
| **Related**    | change `home-only-access`, capabilities `device-connection` and `setup-flow`, ADR 0004, 0006, 0019 and 0036 |

## Context

`Allow Access` in the AirPlay settings of an Apple TV can be `Only People Sharing This Home`.
The Apple TV then refuses a client that is not in the home, and the driver is such a client. The
start of a pairing failed over Companion and over AirPlay, and the Apple TV showed nothing. With
a pairing key from before, Companion connected and MRP did not. With `Everyone` set again, both
connected (ratv runs of 2026-12-30, Apple TV 4K, tvOS 27.3.1).

The Apple TV announces the setting in mDNS. ratv reads it (`Device::pairing_disabled`) and has a
check for an error that the setting causes (`Error::is_access_denied`). ratv keeps no cache:
each scan asks again. The value of a scan followed a change of the setting in about 1.5 s in
both directions (one run with 4 changes, same device, ratv `43abb91`). In one
run the setting was on and both pairing starts still worked; the cause is not known.

A new try does not help until the user changes the setting on the Apple TV. The driver gets no
message when the setting changes. No lock after refused connects was seen.

## Decision

**The setting is not an error state of the device.** A device with Companion stays connected,
and its entities stay available. The driver marks the device in the setup and logs the reason.

Reason: keys, power and apps work over Companion. The pairing key is still valid, so the pairing
error status would be wrong.

**After the Apple TV refused an MRP connect because of the setting, the driver makes no MRP
connect until the next connect of the device, until a Remote asks for the device, until a
setup stores an AirPlay password for the device, or until a setup or a restore stores another
AirPlay password, pairing, address or identifiers.** Between these, it leaves
out the MRP join and the missing-protocol tries of ADR 0006.

Reason: a try every 30 s fails until the user acts. A Remote that asks is a sign that a user is
there, and a try costs one failed connect.

**The setup does not start a pairing with an Apple TV whose search value says that the setting
is on.** It ends with a text that names the setting. When the value is not known or says that
the setting is off, the pairing starts, and an error that the setting causes ends the setup with
the same text.

Reason: users rarely change the setting, each search asks the Apple TV again, and the text shows
sooner without the start.

The maintainer chose these on 2026-12-30.

Alternatives considered:

- **Keep the MRP tries every 30 s.** Rejected: a failed connect every 30 s without end.
- **The pairing error status.** Rejected: it stops all connects, and pairing again does not
  help.
- **Try MRP only when a Remote asks, as for a device without a stored AirPlay password (ADR
  0036).** Rejected: no lock after refused connects is known for this setting, so the next
  connect may try too.
- **Start the pairing each time and use only the error.** Rejected: the user waits for a start
  that fails.
- **Read the mDNS values in the driver.** Rejected: their meaning is Apple TV knowledge and
  belongs in ratv (ADR 0004).

## Consequences

**Positive**

- A user whose pairing fails because of the setting reads on the Remote what to change.
- A paired device keeps its keys, power and app commands, and the setup names the cause of the
  missing media info.
- After the user changed the setting, MRP comes back without a visit to the setup.

**Negative / costs**

- A search value that says that the setting is on, while the Apple TV would accept the pairing,
  blocks the pairing until a new search reads another value.
- After the user changed the setting, a connected device gets the media info back only when a
  Remote asks next or at its next connect.
- Each time a Remote asks for a marked device whose Apple TV still has the setting, one MRP
  connect fails and one log line is written.
- A third mark set next to the marks of ADR 0036.
- A device that can be reached only over MRP does not connect while the setting is on.
- The evidence is from one model and one tvOS version (ADR 0019). Another tvOS version may give
  an error that ratv does not know; the driver then behaves as before this decision.
