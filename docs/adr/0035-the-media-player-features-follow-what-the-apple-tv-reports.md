# ADR 0035 — The media player features follow what the Apple TV reports

|                |                                                                                    |
| -------------- | ---------------------------------------------------------------------------------- |
| **Status**     | Accepted, supersedes part of ADR-0032 and part of ADR-0033                         |
| **Supersedes** | [ADR 0032](0032-mute-toggle-presses-the-mute-key-when-the-apple-tv-cannot-set-mute.md), only these parts: the decision that the media player always lists its five volume features and that the list does not change; the word "only" in the decision on the volume control sensor; the positive consequence that the controls stay the same; the costs that the volume controls are shown without CEC and that `mute` and `unmute` do nothing with HDMI-CEC. [ADR 0033](0033-shuffle-and-repeat-that-the-app-does-not-list-answer-ok.md), only these parts: the paragraph that the media player keeps its `shuffle` and `repeat` features; the rejected alternative to remove them; the cost that the buttons stay on the Remote. |
| **Date**       | 2026-12-29                                                                         |
| **Deciders**   | uc-intg-appletv maintainers                                                        |
| **Related**    | change `media-player-features-follow-the-apple-tv`, capability `media-player`, ADR 0008, 0019, 0032, 0033 |

## Context

ADR 0032 and ADR 0033 fixed the feature list of the media player. So the Remote shows controls
that do nothing:

- Without HDMI-CEC the Apple TV cannot change the volume. The volume slider, the volume keys and
  the mute buttons do nothing.
- With HDMI-CEC, as seen on tvOS 27.3, the Apple TV reports volume capabilities without
  `ABSOLUTE` and without `MUTE`, and no volume level. The slider stays at 0 or at an old value,
  and a move of it does nothing. `mute` and `unmute` do nothing.
- While an item without shuffle or repeat plays, for example a station in the Music app, the
  shuffle and repeat buttons do nothing.

ADR 0033 rejected a change of the feature list because a test showed a wrong volume slider after a
change. A test build on 2026-12-28 (Remote 3, firmware 2.15.0, tvOS 27.3) showed:

- The library gives an entity a new definition (`EntityHandle::redefine`), and the Remote core
  takes it about 10 ms later. The attributes and the subscriptions stay.
- Without the volume features the Remote sent no volume command. With them back, the slider and
  the keys sent commands again. The shuffle and repeat buttons followed the change.
- The build saw a wrong slider only in the HDMI-CEC case: without a level the slider stays at 0,
  and set volume has no effect. With the rule below the slider is not shown in that case.
- An open media player screen does not redraw until it is opened again. This is a fault of the
  Remote UI.
- At a connect without MRP the build listed the volume features and removed them 240 ms later.

## Decision

**The volume features follow the volume control of the Apple TV.** While the Apple TV reports that
it can change the volume, the media player lists `volume_up_down` and `mute_toggle`. It lists
`volume` only while the volume capabilities have `ABSOLUTE`, and `mute` and `unmute` only while
they have `MUTE`. While the Apple TV reports that it cannot change the volume, the media player
lists none of the five volume features.

**`shuffle` and `repeat` follow the command list of the app.** The media player lists `shuffle`
while the app lists the command that sets the shuffle mode, and `repeat` while it lists the
command that sets the repeat mode. While the app lists no commands, both keep their value: an
empty list can mean that nothing plays, or that MRP has not sent the list yet. ratv has a flag
that tells them apart. The driver can wait for the flag one time at a connect, but it gets no
event for later changes of the flag.

**A feature changes only when the Apple TV reports its value.** While the Apple TV is not
connected, while MRP is not connected, and while the value is not known yet, the media player keeps
the features it has. When the driver adds the Apple TV, it has all features. A rename and a
restart of a device after a panic (ADR 0008) keep the features that the Apple TV reported last.

**Commands stay accepted.** A volume command without volume control, and shuffle or repeat that
the app does not list, can still come, for example from an activity or a select. They are answered
as ADR 0032 and ADR 0033 say. The Mute key rule and the hidden mute state of ADR 0032 stay. The
volume control sensor stays as ADR 0032 says, but it is not the only sign of whether volume
control works: the volume features show it too. The remote entity and the selects keep their
commands.

Reason: choice of the maintainer on 2026-12-29, on the test build above. The Remote shows only the
controls that work.

Alternatives considered:

- **Keep the fixed list (ADR 0032, ADR 0033).** Rejected: the Remote shows controls that do
  nothing, and the user cannot see why.
- **Show the slider with a placeholder level under HDMI-CEC.** The test build sent 50. Rejected:
  the slider then moves, but set volume does nothing.
- **Show the slider under HDMI-CEC while speakers of the AirPlay group report a level.** Rejected:
  more rules, and the list changes each time a speaker joins or leaves, for a rare setup.
- **Keep `mute` and `unmute` while the volume keys are listed.** Rejected: under HDMI-CEC they do
  nothing.
- **Change the features at each value, also an unknown one.** Rejected: the test build showed a
  change and its undo 240 ms apart at a connect without MRP.
- **List `shuffle` and `repeat` while nothing plays, as ratv sends them on an empty list.**
  Rejected: the driver would need to know whether ratv has the now playing state. ratv has a flag
  for that, but the driver can wait for it only one time at a connect and gets no event for later
  changes, so the features could stay wrong. While
  nothing plays, the driver refuses shuffle and repeat anyway (`Nothing is playing`).

## Consequences

**Positive**

- The Remote hides the volume and mute controls that cannot work, and hides shuffle and repeat
  while the item that plays does not have them.
- Under HDMI-CEC the Remote shows no slider that sticks at 0.

**Negative / costs**

- While nothing plays, `shuffle` and `repeat` show what the last item with a command list had. When
  they are shown, a press only logs the error `Nothing is playing: shuffle is not available`, or
  with `repeat`.
- An open media player screen shows the old controls until it is opened again (Remote UI fault).
- An activity or a page that uses a feature that is gone shows no control for it, until the
  Apple TV reports it again.
- Each change sends a new definition to the Remotes. `shuffle` and `repeat` can change with each
  item. The driver has no hold against quick changes: one is added only if a device run shows
  them (ADR 0019).
- An activity that sends `mute` or `unmute` under HDMI-CEC still changes nothing.
- An item that plays while its app never sends a command list keeps the last `shuffle` and
  `repeat` features, also when they are hidden and ratv would send the commands.
- The features of the last connection are kept while the Apple TV is away. After a change of the
  audio setup they are wrong until MRP reports again.
