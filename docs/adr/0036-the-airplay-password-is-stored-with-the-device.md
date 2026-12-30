# ADR 0036 — The AirPlay password is stored with the device, and a missing one is not an error state

|                |                                                                                    |
| -------------- | ---------------------------------------------------------------------------------- |
| **Status**     | Proposed, until change `airplay-password` is implemented (its task 6.4). Then: accepted, supersedes part of ADR-0006 |
| **Supersedes** | [ADR 0006](0006-companion-connects-first-and-mrp-joins-after.md), only this part: while the Apple TV refused the AirPlay password of the device, MRP does not join in the background, and MRP alone is not tried when Companion fails or is slow. |
| **Date**       | 2026-12-30                                                                         |
| **Deciders**   | uc-intg-appletv maintainers                                                        |
| **Related**    | change `airplay-password`, capabilities `device-store`, `device-connection`, `setup-flow`, `setup-backup-restore` and `logging-and-diagnostics`, ADR 0004, 0006 and 0019 |

## Context

An Apple TV with `Require Password` on in its AirPlay settings asks for the AirPlay password at
every MRP connect of a paired client. A connect without the password failed right after a connect
with it, and again 20 s later (ratv run of 2026-12-30, Apple TV 4K, tvOS 27.3.1). Companion
connects without the password.

The Apple TV announces the setting in mDNS: bit `0x80` of the TXT value `flags` of
`_airplay._tcp` (browse of 2026-12-30, same device: `0x18644` with the setting off, `0x184c4`
with it on).

While the setting is on, the Apple TV shows no PIN for a new pairing. A pairing that ends with
the AirPlay password in place of the PIN works (runs of 2026-12-30, same device).

The Apple TV locks its password check after wrong passwords: 7 wrong passwords at MRP connects
were each refused, and the next connect got status 453 (run of 2026-12-30, same device). The
Apple TV shows nothing on its screen. How long the lock lasts and what ends it are not known.

The password is set anew each time the setting is turned on, so a stored one can be an old one.

The driver connects on its own, many times a day. It cannot show a page at a connect.

## Decision

**The driver stores the AirPlay password with the device**, in `config.json` next to the pairing
key, as plain text. It is part of the backup. The driver never writes it in its own log lines.

Reason: the driver connects with no user present, so it must have the password itself. The
pairing key in the same file is as secret.

**A setup that pairs an Apple TV asks for the password in place of the PIN when the Apple TV
announces that it requires one**, and ends the pairing with it. It asks each time, also when a
password is stored. It makes no other connect to check the password. `Configure a device` never
requires the password, so that a user without it can still change the other options.

Reason: the Apple TV shows no PIN in this case, and a pairing that ends shows that the password
is right. A stored password can be an old one.

**A missing or wrong password is not an error state of the device.** A device with
Companion stays connected, and its entities stay available. The driver marks the device in the
setup and logs the reason. A locked password check is handled as a wrong password.

**The driver does not send a stored password again that the Apple TV did not accept**, until the
setup stores a password for the device (also the same one, entered again), a setup or a restore
stores another password, pairing, address or identifiers, or the driver or the device starts
again. A device without a stored password tries MRP again when a Remote asks for it; that
connect sends no password. Between these, the driver connects without MRP: it leaves out the MRP
join and the MRP connect alone of ADR 0006.

Reason: keys, power and apps work over Companion without the password. Wrong passwords lock the
password check, and a Remote asks for the device many times a day. An action of the user in the
setup is the sign that the password may be right now.

The maintainer chose these on 2026-12-30.

Alternatives considered:

- **Ask at each connect.** Not possible: no user is there.
- **Keep the password out of the backup.** Rejected: the pairing key in the same text is as
  secret, and a restore would leave each such device without media info.
- **The pairing error status for a missing password.** Rejected: it stops all connects and makes
  commands fail, while keys, power and apps work over Companion.
- **Try the password at every connect.** Rejected: a device that loses its connection often
  would send a refused password every few seconds.
- **Try a stored password again when a Remote asks for the device.** Rejected: 7 wrong passwords
  lock the password check.
- **Read the mDNS flag in the driver.** Rejected: the meaning of the bit is Apple TV knowledge and
  belongs in ratv (ADR 0004).

## Consequences

**Positive**

- A user with `Require Password` on can pair the Apple TV and gets the media info, the volume
  state and the outputs.
- A device without the password keeps its keys, power and app commands.
- While the driver and the device run without a restart, the driver sends a stored password that
  the Apple TV did not accept at most two times on its own, unless a connect is stopped right
  after it sent the password.

**Negative / costs**

- `config.json` and backups hold one more secret. On Unix the file stays readable only by its
  owner, and the backup note names the passwords.
- A user who changes the password on the Apple TV, or turns the setting off and on, has to enter
  the password again in the setup. The mark and a text on the page `Configure <name>` show it.
- A user who does not know the password cannot pair an Apple TV that announces the setting.
- An Apple TV that requires a password without the mDNS flag gets the PIN page and shows no
  PIN. The PIN page says what to do.
- A password that is stored with `Configure a device` is not checked by the setup. A device that
  is connected without MRP and is wanted tries it at once; another device uses it at its next
  connect, or when it is wanted again while still connected. A wrong text may count toward the
  lock of the Apple TV.
- After the setting is turned off, a device with a stored password that the Apple TV did not
  accept gets the media info back only after a visit to the setup or a start of the driver.
- After a lock of the password check has ended, the user has to enter the password again in the
  setup or start the driver again, also when the stored password is right.
- Each start of the driver or of the device sends a stored password once or twice, also one that
  the Apple TV did not accept before. Several starts in a short time can reach the 7 wrong
  passwords that lock the password check.
- Each time a Remote asks for a device without a stored password whose Apple TV requires one,
  and the Apple TV can be reached, at least one MRP connect fails.
- No setup page deletes a stored password.
- While the Apple TV refused the password, a device that can be reached only over MRP does not
  connect.
- The evidence is from one model and one tvOS version (ADR 0019).
