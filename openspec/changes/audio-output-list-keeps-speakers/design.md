# Design

## Context

Current State Analysis, measured at commit `0077d66` (`main`). See proposal.md - Why for the
motivation.

- `src/device/discovery.rs` (373 lines). `scan_airplay_outputs` (`:201`) scans for `SCAN_TIMEOUT`
  (`:15`, 3 s). mDNS uses UDP, and a speaker in power save can miss the queries.
- `src/device/actor/playing.rs` (1264 lines). `scan_outputs` (`:699`) runs at a connect and at each
  poll (`POLL_INTERVAL`, `:18`, 300 s) when `poll_due` (`:787`) is true for the last scan. Each scan
  without an error replaces the list and stores the time (`:715`), also a scan that nobody answered.
- `src/device/state.rs` (3094 lines). `rebuild_output_combos` (`:1147`) makes the groups from the
  list and from the speakers in the current group. So a speaker that is not in the list leaves the
  select when it leaves the group.
- The Python integration scans for 5 s (pyatv default) and scans again after a change of the
  outputs.

## Goals / Non-Goals

**Goals:**

- One lost answer does not remove a speaker.
- A speaker that is gone leaves the list within about 1 minute of use.
- A new speaker that joins the group stays in the list.

**Non-Goals:**

- The volume of the speakers.
- A command or a button that starts a scan.

## Decisions

- **A known speaker leaves after 3 missed scans in a row.** `MissedOutputs` counts the missed scans
  of each known speaker, and an answer ends the count. Alternatives: keep each speaker forever (a
  speaker that was sold stays in the list); drop it by time (a Remote that sleeps for hours would
  drop it at the first missed scan).
- **While a speaker misses, the next scan comes after 15 s.** The time of the last scan is not
  stored then, so a connect also starts a scan. Alternative: wait for the next poll (a speaker that
  is gone stays for 10 minutes of use, and the Remote is rarely awake for so long).
- **The scan takes 5 s.** It sends its query each second, so 5 s gives 2 more queries.
- **Only a speaker that is not in the list starts a scan at a change of the group.** The list
  already has the speakers that the user chooses on the Remote, so a scan would find nothing new.
  Alternative: scan at each change, as the Python integration does.

## Risks / Trade-offs

- [A speaker that is gone stays for up to 2 more scans] → Selecting it does nothing on the Apple
  TV. It leaves after about 40 s while the Apple TV is connected.
- [More mDNS queries on the network of the Remote] → At most 2 extra scans of 5 s for a speaker
  that is gone. While scans fail and a speaker misses, one scan each 15 s until the connection
  closes: a failed scan does not count as a miss.
- [A speaker in the group never answers a scan, for example on another subnet] → Each change of the
  group can start one scan, at least 15 s after the last scan that found all known devices.
- [Failure mode: the connection closes while a scan or the 15 s wait runs] → Both are canceled with
  the other timers of the connection, and the next connect scans.
- [Failure mode: the network is not ready after the Remote wakes, so nobody answers or the scan
  fails] → The list stays. While a known speaker misses, the next scan comes after 15 s.

Bounds: the count holds only known speakers and at most 2 missed scans for each. One scan and one
15 s wait run at a time.

## Migration Plan

- Verification: the unit tests named in tasks.md, default features; then a check on a Remote with
  AirPlay speakers (tasks.md 2.4).
- Nothing to migrate: the cache file keeps its format.

## Open Questions

None.
