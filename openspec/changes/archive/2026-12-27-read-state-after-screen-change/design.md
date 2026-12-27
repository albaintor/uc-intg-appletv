# Design

## Context

Current State Analysis, measured at commit `a725de5` (`main`). See proposal.md - Why for the
motivation.

The Home Screen check:

- `src/device/actor/mod.rs:813` calls `screen_changed` for each Companion `ScreenChanged` event.
  `src/device/actor/playing.rs:424-433` `check_no_player` calls it at each new handle when the
  media control flags are empty. It has no other caller (2 callers).
- `src/device/actor/playing.rs:370-404` `screen_changed` restarts one timer of 1.5 s
  (`SCREEN_SETTLE`, `:29`). When it fires, it clears now playing (`clear_for_home`, `:409-419`)
  only when Companion is open on the same connection, no clear is active, the playback state is
  not `Playing` and `player_shown` (`:450-455`) is false. With flags that are not empty it does
  nothing.
- tvOS 27.3 keeps the flags of a paused app after Home (handover of 2026-12-26, device facts), so
  `player_shown` stays true and the clear does not run.

The read:

- `src/device/actor/playing.rs:215-227` `refresh` calls `AppleTv::refresh` once: it does nothing
  when a read runs or the device is not connected. `:232-250` `refresh_done` counts a timeout as a
  command timeout (`src/device/actor/connect.rs:702-724`). It has 2 callers: the wake
  (`playing.rs:208`) and a Remote that starts to use a connected device (`mod.rs:840`).
- The answers come on the paths that pushed changes use: a now playing watch change
  (`mod.rs:776`, `update_now_playing`, `playing.rs:252-312`) and a media control event
  (`mod.rs:817-820`, `leave_home`, `playing.rs:458-466`).
- ratv, rustdoc of `AppleTv::refresh` at `26a3ee7`: MRP sends one playback queue request and
  Companion one now playing fetch and one media control fetch. An MRP answer without an item
  clears the item.

Commands:

- `src/device/actor/run.rs:1348-1364` `Expect::from_calls` collects what a command changes, and
  `:1469-1492` applies it when the run ended well. A Home key is `Call::Press(Key::Home)`,
  `Call::Hold(Key::Home, _)` (a hold of a set length) or `Call::KeyDown(Key::Home)` (a key that
  stays down until the Remote releases it) (`src/device/commands.rs:32-40`).

Device facts (ratv runs and remote-sim runs of 2026-12-26, tvOS 27.3, build 24K330):

- Telia Play, paused, then Home: an open connection keeps the paused item and gets no message. A
  `refresh` on it removes the item. Play on the Home Screen does not resume. The `refresh` calls
  of these first runs came 6 s, 8 s and 10 s after Home.
- The screen event comes two times after the Home key: after about 0.4 s and about 1.5 s (4
  runs). So the settle timer fires about 3 s after Home.
- Telia Play, playing, then Home (ratv run of 2026-12-26 23:08 UTC, 4 rounds): the open
  connection gets the change to `Paused` 2.37 to 2.43 s after Home, 0.9 to 1.0 s after the second
  screen event, and no screen event near it. A `refresh` 0.51 s, 1.48 s and 2.95 s after that
  change removes the item.
- Telia Play, paused, then Home (ratv runs of 2026-12-26 23:03 and 23:08 UTC, one round per
  delay): a `refresh` up to 1.77 s after Home keeps the item, and no later message removes it;
  only one more `refresh` does. A `refresh` 2.01 s or more after Home removes it.
- One `refresh` returns after about 10 ms (9 calls) and gives one media control event, also with
  the same flags. With an empty player it brings no item (2 calls).
- Music and the TV app keep the paused item after Home, also after a `refresh`. Play resumes.
- A `refresh` with the paused app in front keeps the item, in all three apps.

## Goals / Non-Goals

Goals: the Remote stops showing a paused item that the Apple TV no longer has, without a poll.

Non-Goals: a Home Screen signal (the read does not tell which screen is in front); a change of
the Home Screen clear or of the wake clear; any rule for one app.

## Decisions

### 1. The settle timer asks for the state when it does not clear

When the timer of `screen_changed` fires and its guards pass (same Companion connection,
Companion open, no clear active, state not `Playing`):

- `player_shown` is false: clear, as today.
- Else, when an item shows (a title or a playback state): call `refresh` with the reason
  `the screen changed`.
- Else: nothing. With no item there is nothing that the read could remove, and a new item comes
  as a pushed change.

The item of an app that plays audio behind the Home Screen has the state `Playing`, so it is not
asked.

No read starts while the Companion connection reported the Apple TV asleep (owner, 2026-12-27):
screen events also come while the Apple TV wakes, and the wake starts its own read. The Home
Screen clear of the same timer is not changed by this.

A read that is asked for while one runs logs `<reason>: a read of the state runs` at debug, so
the log shows each ask.

Alternative, not taken: a read at each screen event. Screen events come in bursts; the settle
timer already gives one action per burst.

### 2. The answers need no new rule

The read starts only when no clear is active (`home` is `None`). So the answers pass
`update_now_playing` and `leave_home` as any pushed change does: an empty now playing value
removes the item, the same value changes nothing. No `HomeClear` is set: the Apple TV itself
reports that there is no item, so nothing must be held back. A wake clear is not touched: while
it is active the settle timer returns early, and the wake starts its own read. A wake while a
read of the settle timer runs starts no second read; the answers of the running read then pass
the rules of the wake clear.

### 3. A Home press of the driver counts as a screen change

`Expect` gets a flag for `Call::Press(Key::Home)` and `Call::KeyDown(Key::Home)`. When the run
ends well, the actor calls `screen_changed`. A screen event after it restarts the same timer, so
one Home press gives one check. The run of a `KeyDown` ends after the key up, so the timer
starts at the release.

`Call::Hold(Key::Home, _)` does not count (owner, 2026-12-27): a hold of a set length can open
Control Center, and the app then stays in front. A `KeyDown` counts also when the Remote holds it
long, because its length is not known when the run is planned.

The timer is the one of the Home Screen check, so a Home press of the driver also runs that
check and the check of the opened app (capability `selects-and-sensors`, "App select after a
screen change"), also when the Apple TV sends no screen event.

Known gap: a run that sent Home and did not end well (a stopped sequence, a later call that
failed) starts no timer. Only a screen event of the Apple TV starts it then. Back from the first
screen of an app also opens the Home Screen; it starts the timer only through the screen event
of the Apple TV. The same holds for a Home command with a short `hold` value: it is a
`Call::Hold`, opens the Home Screen and starts no timer.

Alternative, not taken: a read right after the Home answer. A ratv run of 2026-12-26 shows that
a read up to 1.77 s after Home keeps the item, and that no later message removes it; a read
2.01 s or more after Home removes it. The settle timer fires about 3 s after Home.

### Bounds

- One read at a time (`refreshing`), as today. A read that is asked for while one runs is
  dropped and logged at debug.
- At most one read per settle: 1.5 s without a screen event (`SCREEN_SETTLE`, not changed).
- No new queue, cache or retry. A failed read is not tried again; the next settle asks again.

## Risks / Trade-offs

- [A paused item that the Apple TV keeps (Music, TV app) gives one read after each screen burst
  while the user moves through screens] → Three small requests per burst end; no read with no
  item and none while it plays. See Open Questions, 2.
- [A read gets no answer while the Apple TV is busy, and three timeouts in the window reconnect
  the device] → Not seen on a device. The rule is the one for the two reads that exist. See Open
  Questions, 3.
- [Without MRP the read removes nothing: Companion alone may not send a paused item, and its
  value then stays] → Accepted; the item stays as it does today.
- [Only Telia Play was tested as the app that drops its item] → The read shows what the Apple TV
  answers, for every app (ADR 0016). An app whose item the Apple TV keeps stays as it is.
- [The read comes too soon and keeps the item, or an item that plays at Home is paused after the
  settle timer fired. No later message removes the item then; it stays until the next settle]
  → Not seen: in the ratv runs the read comes about 1.2 s after the latest read that kept the
  item, and 0.5 to 0.6 s after the pause (the shortest tested read after a pause, 0.51 s,
  removed the item). The numbers are from one app and one round per delay. The owner
  chose no second read (ADR 0019). The sim step `home_playing` shows the case on the device.

Failure Mode Analysis (the read uses the connection to the Apple TV):

- [The connection closes while the read runs] → `close` resets `refreshing`; the result of the
  old handle is dropped (`refresh_done`).
- [Companion closes between the screen event and the timer] → the timer returns early, as today.
- [One protocol does not answer] → the error is logged at debug and counts as one command
  timeout; the other protocol is still asked (ratv).
- [The Apple TV sleeps before the timer fires] → no read starts when the Companion connection
  reported the sleep (Decision 1); the wake starts its own read. Before that report the read is
  sent; an Apple TV that does not answer counts as above.

## Migration Plan

Verification target: unit tests in `src/device/actor/playing.rs` and `src/device/actor/run.rs`
for the timer decision and the Home flag; the full check set of README.md, Development, with the
default features; then remote-sim against a real Apple TV, `--only home_playing`, once with a
third-party app and once with Music or the TV app. No step needs the physical Remote. No stored
data changes.

## Open Questions

1. Which settles ask: answered 2026-12-27. Only when an item shows that does not play
   (Decision 1). The ratv runs show no item that a read with an empty player brings.
2. A limit for reads beyond the settle time: answered 2026-12-26. No extra limit.
3. Whether a timeout of this read counts toward the reconnect rule: answered 2026-12-26. It
   counts, as for the reads that exist.
4. Whether a Home press of the driver feeds the settle timer (Decision 3) or reads at once:
   answered 2026-12-27 by the ratv run of question 5. A read at once keeps the item, so it
   feeds the settle timer.
5. The time of the read: answered 2026-12-27 by the ratv runs (Context, device facts). The
   settle timer fires about 3 s after Home: about 1.2 s after the latest read that kept the
   item, and 1.0 s after the earliest read that removed it.
6. Home while the item plays: answered 2026-12-27. The change to `Paused` comes about 2.4 s
   after Home, 0.5 to 0.6 s before the settle timer fires, so the timer sees an item that does
   not play and reads. The owner chose no second trigger and no second read.

## Device runs

remote-sim on 2026-12-27 (local time), tvOS 27.3, `--only home_playing`:

- Third-party app (Telia Play, live stream, playing): passed. The screen events came, the change
  to `Paused` came 0.84 s after the last one, and the read started 0.66 s after that change,
  1.5 s after the last screen event. The answer removed the item 11 ms later; the media control
  flags stayed `0x703`. The sim saw no item 3242 ms after HOME.
- The same case a second time (Telia Play was still the playing app): passed, no item 3045 ms
  after HOME.
- Music, playing: skipped by the step, because Music keeps playing on the Home Screen. The
  driver started no read, as the item played.
- A paused item that the Apple TV keeps after Home (TV app): not run with remote-sim; the owner
  skipped it. The ratv runs show that such an item stays after a read.

Full remote-sim run on 2026-12-27 with `ebf7682`: 40 passed, 3 failed, 4 skipped.

- `home_playing` and `quick_wake` passed.
- `suspended_wake` failed: the read of the settle timer ran when the Remote asked for the
  connect, so the read of the connect was skipped and logged nothing. The skipped read now logs
  a line, and the step takes either line.
- `power` failed, also in a run of its own: the Apple TV did not wake in 15 s after the second
  wake command of the step. Three reads of the settle timer ran during one wake of 14.7 s, the
  same time as a wake in a run before this change (14.8 s), so they do not slow the wake; they
  led to the rule for a sleeping Apple TV (Decision 1). The step waits 30 s for each wake.
- `driver_restart` failed after `power`: the Apple TV woke during the step, and the wake clear
  hid a paused item that a new second connection shows. `wake_home` skipped: no Home Screen
  clear with media control flags `0x733`. Both come from tvOS 27.3 keeping paused items, not
  from this change, and need their own change.

remote-sim on 2026-12-27 with the changes of phase 3 (tasks.md):

- `--only suspended_wake`: passed. The log has `connect asked: a read of the state runs`.
- `--only power`: failed with the limit of 30 s. The first wake (off, then HOME) took 14.1 s.
  After `toggle` (off) and `toggle` (on) 6 ms later, the Apple TV did not wake in 30 s. No read
  of the settle timer ran while the Apple TV slept.
- `--only power` with the driver of `a725de5`, before this change: failed too, the Apple TV did
  not wake in 15 s after off and HOME. So the failure does not come from this change. Its cause
  is not known: a wake command right after a sleep command on tvOS 27.3.
