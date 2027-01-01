# ADR 0038 — Siri has no protocol setting

|                |                                                                     |
| -------------- | ------------------------------------------------------------------- |
| **Status**     | Accepted, supersedes part of ADR-0013                               |
| **Supersedes** | [ADR 0013](0013-siri-uses-companion-mrp-is-a-fallback.md), only this part: the second mode MRP only, which uses MRP and waits for the MRP connect, and its setting `Siri protocol (change only to find errors)` of each Apple TV in the advanced setup. |
| **Date**       | 2027-01-01                                                          |
| **Deciders**   | uc-intg-appletv maintainers                                         |
| **Related**    | change `remove-siri-protocol-setting`, capabilities `siri-voice`, `setup-flow`, `device-store`, `setup-backup-restore` and `device-connection`, [ADR 0013](0013-siri-uses-companion-mrp-is-a-fallback.md), [ADR 0019](0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md) |

## Context

[ADR 0013](0013-siri-uses-companion-mrp-is-a-fallback.md) decided two things. Siri starts over
Companion, and over MRP only when Companion is not connected. And each Apple TV has a setting
with a second value, MRP only, to find errors.

The setting was made while Siri over MRP gave no answer on tvOS 27.2 and 27.2.1 and the cause was
not known. Siri over Companion works since then and is the default of each Apple TV. The
maintainers do not use the second value anymore, and no user needs it.

The setting has a cost. The driver has a second way to start Siri, with its own wait, its own
error text and its own tests. The setup has a field that a user should not change. The setup and
the README name it "Siri protocol", while the code, the log and the specs name it "Siri mode", so
one thing has two names.

## Decision

**The driver has no setting for the protocol of Siri.** Siri starts over Companion, as the
iPhone remote does, and over MRP only when Companion is not connected. This is what the value
Auto did, and this part of
[ADR 0013](0013-siri-uses-companion-mrp-is-a-fallback.md) stays in force.

The value `siri_mode` of a device is not stored anymore. The driver drops it without a warning
when it reads a `config.json` or a backup of an earlier version.

Alternatives considered:

- **Keep the setting and use one name for it in the code, the log and the specs.** Rejected: it
  keeps the second Siri path, its tests and a setup field for a value that is not used.
- **Keep the stored value as an unknown field of the device.** Rejected: the driver writes
  unknown fields back, so `config.json` and the backup would keep a value that no version reads
  again.
- **Hide the setting in the setup and keep the value in `config.json`.** Rejected: the second
  Siri path and its tests would stay, and only a user who edits the file could reach it.

## Consequences

**Positive**

- One Siri path for the choice of the protocol, with less code and fewer tests.
- The advanced setup has one field less, and no user can set a value that breaks Siri on tvOS
  27.2 and 27.2.1.
- The docs, the log and the specs do not need a name for the setting.

**Negative / costs**

- A device that was set to MRP only starts Siri over Companion after the update. Users see this
  in `CHANGELOG.md`.
- The setup cannot start Siri over MRP for a test anymore. `siri_direct` of `tools/remote-sim`
  sends the same audio through ratv without the driver; Siri over MRP next to a Companion
  connection needs a probe with ratv.
- A user who goes back to an earlier version of the driver gets the value Auto.
