# ADR 0032 — The media player keeps its volume features, and mute toggle presses the Mute key when the Apple TV cannot set mute

|                |                                                                                    |
| -------------- | ---------------------------------------------------------------------------------- |
| **Status**     | Accepted, supersedes ADR-0014                                                      |
| **Supersedes** | [ADR 0014](0014-the-media-player-keeps-its-volume-features.md)                     |
| **Date**       | 2026-12-27                                                                         |
| **Deciders**   | uc-intg-appletv maintainers                                                        |
| **Related**    | change `mute-toggle-presses-the-mute-key`, capability `media-player`, ADR 0016 and 0019 |

## Context

ADR 0014 fixed the five volume features of the media player, made the volume control sensor the
only sign of whether volume control works, and accepted a volume command that does nothing. Its
context and its reasons still hold and are not repeated here.

A device run on 2026-12-27 (tvOS 27.3, audio over HDMI-CEC) showed a case that ADR 0014 does not
cover. The Apple TV reported that volume control is available, with volume capabilities that have
only the relative flag and not the mute flag:

- `mute` and `unmute` of the media player were answered with code 200. The sound did not change.
- The Mute key, the key of the Mute button of the iPhone remote, stopped the sound at the first
  press and brought it back at the second press.
- The Apple TV reported `muted` false after every command, also while the sound was off.

So with HDMI-CEC the mute command does nothing, the Mute key works, and the Apple TV does not
report the mute state. The Mute key is a toggle: a press needs no mute state.

## Decision

The three decisions of ADR 0014 stay as they are:

**The media player always lists its five volume features** (`volume`, `volume_up_down`,
`mute_toggle`, `mute`, `unmute`), for every Apple TV, whatever the Apple TV reports. The feature
list does not change while the driver runs.

**Only the volume control sensor shows whether volume control works.** It is `on` or `off` as the
Apple TV reports, and has no value while this is not known.

**A volume command without volume control is accepted, and the error is logged.** The command
answer tells only that the driver accepted the command. Set volume and set mute are accepted.
While the Apple TV reports that volume control is not available, ratv refuses them before
sending, and the driver logs `Volume control is not available on this Apple TV`. A command that
presses a key is sent: the volume keys, and the Mute key of the rule below. Nothing is logged as
an error for it.

With HDMI-CEC as in the run above, the Apple TV reports that volume control is available. ratv
then sends set mute, the Apple TV ignores it, and nothing is logged as an error.

Two decisions are new:

**Mute toggle presses the Mute key when the Apple TV cannot set mute.** When the volume
capabilities of the Apple TV are known and lack the mute flag, `mute_toggle` of the media player,
and `MUTE_TOGGLE` of the remote entity, press the Mute key one time. `mute` and `unmute` still
set mute: they are accepted and do nothing in that case. While the capabilities are not known, or
have the mute flag, `mute_toggle` sets mute. The rule reads only the capabilities, not whether
volume control is available.

**No mute state is shown while the Apple TV cannot report it.** While the rule above holds, the
media player sends no `muted` attribute, as for an unknown value: the Remote keeps what it has.
The driver never guesses the mute state. When the Apple TV reports capabilities with the mute
flag, `muted` is the value that the Apple TV reports.

Reason: choices of the maintainer on 2026-12-27, on the device run above. The Mute key works
without a mute state, and neither HDMI-CEC nor the Apple TV gives one.

Alternatives considered:

- **`mute` and `unmute` press the Mute key too, by a guessed state.** Rejected: the key is a
  toggle, so a wrong guess would turn `mute` into an unmute.
- **Show what the Apple TV reports.** Rejected: it reports `muted` false while the sound is off.
- **Show a guess of the driver that changes with each Mute key press.** Rejected: the guess is
  wrong after a mute by another remote or by the receiver, and it is lost each time the driver
  closes the connection, which it does when the Remote sleeps.

## Consequences

**Positive**

- The controls on the Remote stay the same, and activities that use them keep working when CEC
  comes back.
- The volume control sensor gives a clear signal that can be shown on a page or used in a
  condition.
- With HDMI-CEC, the mute button of the Remote mutes and unmutes.
- The Remote never shows a mute state that the driver made up.

**Negative / costs**

- Without CEC, the volume controls are shown but do nothing. The user sees no error on the
  Remote; the README lists this under the known limits, and the log has the error.
- With HDMI-CEC, `mute` and `unmute` do nothing, and nothing is logged for them. An activity
  that needs a fixed mute state cannot set it.
- With HDMI-CEC, the Remote does not show whether the sound is muted. The README lists this
  under the known limits.
