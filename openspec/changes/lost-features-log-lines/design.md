# Design

## Context

Current State Analysis, measured at commit `101a01c`. See proposal.md - Why for the motivation.

The driver:

- `src/device/actor/connect.rs:1187-1196` `lost_features` returns one text per protocol:
  `Companion: power state, apps, accounts and swipes are not available` and
  `MRP: volume, outputs, languages, chapters and Up Next are not available`.
- It is logged at a connect with one protocol (`:294`), when one protocol closes (`:464`,
  `:469`) and when the MRP join fails (`:894`).
- `clear_protocol_state` (`:510-532`) clears the volume state without MRP and the power state
  without Companion.
- `src/device/commands.rs`, `Sender::exec`, maps each call of the driver to one ratv call.

ratv at `22809b4`, `crates/ratv/src/apple_tv.rs` (source read for this change):

- Without MRP, these calls fail with `NotConnected(Mrp)`: `set_muted` (`:1759`), `seek`
  (`:1266`), `stop` (`:1242`, it has no Companion fallback), `set_shuffle` (`:1541`),
  `set_repeat` (`:1550`), `set_playback_rate` (`:1732`), `set_liked` and `set_disliked`
  (`:1747`, `:1752`), `enable_language` and `disable_subtitles` (`:1647`, `:1694`),
  `next_chapter` and `previous_chapter` (`:1601`, `:1615`), `play_queue_item` (`:1699`).
  `volume()` (`:872`) gives no receiver. The driver calls `mrp::Client::set_outputs` and
  `set_output_volume` on the MRP client.
- Without MRP, `set_volume` (`:1709-1719`) goes over Companion. Play, pause, next, previous,
  skip, fast forward and rewind have a Companion fallback.
- Without Companion, these calls fail with `NotConnected(Companion)`: `power_state`, `turn_on`
  and `turn_off` (`:1788-1809`), `toggle_captions` (`:1820`), `launch_app`, `apps`,
  `app_details` (`:1834-1894`), `accounts` and `switch_account` (`:1897-1904`), `swipe`
  (`:1912`).
- `Key::button` (`:244-265`) has no MRP button for `Guide`, `PageUp`, `PageDown`, `Power` and
  `Screensaver`. The driver sends `PageUp` and `PageDown` for the channel keys, and
  `control_center` (`:950`) presses `Power`.

## Goals / Non-Goals

Goals: both log texts name what the driver cannot do without the protocol.

Non-Goals: a change of what works with one protocol; reading the volume over Companion; a text
per command; naming the details of an item that only MRP gives (for example artist and album).
The texts name commands and controls.

## Decisions

### 1. The texts

- `Companion: power, apps, accounts, swipes, captions toggle, Control Center, Guide, channel keys
  and Screensaver are not available`
- `MRP: volume state, mute, outputs, languages, chapters, Up Next, seek, stop, shuffle, repeat,
  playback speed, like and dislike are not available`

"power" stands for the power state and for power on and off. "volume state" stands for the
volume level and the mute state that the Remote shows; setting the volume still works. The
owner chose the full list on 2026-12-27 over a shorter text with group words.

### 2. The join requirement points to the MRP line

The requirement of the MRP join repeated the MRP text. With the longer text it would pass the
500 characters of a requirement, so it names the MRP line of `A connection can have only one
protocol` instead. The text is in the scenarios of that requirement.

### Bounds

None. Two constant texts.

## Risks / Trade-offs

- [A ratv update moves a call to the other protocol] → The texts are checked against the ratv
  source at each pin move that changes the routing of a call.

Failure Mode Analysis (the connection to the Apple TV): the change touches no connect step. The
lines are logged at the same places as before.

## Migration Plan

Verification target: the two texts, read against the list in Context. No test: the function
returns constants. The full check set of README.md, Development, runs once. No remote-sim step
and no device run. No stored data changes.

## Open Questions

None.
