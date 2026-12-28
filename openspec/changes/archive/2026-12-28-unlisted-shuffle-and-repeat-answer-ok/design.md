# Design

## Context

Current State Analysis, measured at commit `d8cfe46` (`main`). See proposal.md - Why for the
motivation.

- `src/device/commands.rs:331`: `check_listed` gives `ratv::Error::NotListed` for a shuffle or
  repeat action whose command the live list does not have; `:352`: `listed_command` names the
  command of an action. One test (`:1348`).
- `src/device/actor/run.rs:136`: `queue_command` calls `refuse_unlisted` (`:558`) before the queue
  limit. It reads the list only while MRP is open, now playing is known and no command waits or
  runs. One test (`:1739`).
- `src/errors.rs:160`: `NotListed` maps to `ServiceError::NotSupported` with the text
  `The app does not support <command>`; the answer is code 501.
- `src/device/actor/run.rs:832`: a refusal in a run is logged at info level as
  `[<name>] <command> not run: <error>`. A run stops at its first error
  (`src/device/commands.rs:484`).
- `src/device/commands.rs:592-593`: the run calls `AppleTv::set_repeat` and `set_shuffle` of ratv,
  which return `NotListed` and send nothing when the list lacks the command.
- `tools/remote-sim/src/checks.rs:6143`: the step `unlisted` expects code 501 and the text.
- Not checked: the maintainer reports code 503 in the error on the Remote. The driver gives 501
  for this case, and no path of the driver gives 503 for shuffle or repeat on a connected Apple
  TV. The cause of the 503 was not found, and no log of the press was read. This change removes
  only the 501 answer. Task 3.3 reads the log of a press on the Remote.

## Goals / Non-Goals

**Goals:**

- No error on the Remote for shuffle or repeat that the app does not list.

**Non-Goals:**

- A change of the `shuffle` and `repeat` features while the driver runs (ADR 0033).
- A change of the answer when nothing plays: it is OK with a log line already (spec
  `media-player`, "Repeat and shuffle need something that plays").

## Decisions

- **Remove the check before the answer; the run decides.** The run calls ratv, ratv returns
  `NotListed` without sending, and the driver logs the refusal at info level. This path exists and
  is used today when another command waits or runs. Alternative: keep the check and answer OK from
  it. Rejected by the maintainer on 2026-12-28: more code, a pass over the actions of each
  command and a read of the list for shuffle and repeat, for the same answer.
- **No new unit test.** The change removes a decision of the driver and adds none. The log text
  of the refusal is tested in `src/errors.rs` (`not_listed_text`), and that ratv does not send is
  a test of ratv. The step `unlisted` of tools/remote-sim checks the whole path on a device.

## Risks / Trade-offs

- [A `send_cmd_sequence` has the name `shuffle` or `repeat`] → Not changed: both need a
  parameter, so the name is answered with code 400 before a run starts.
- [The user presses shuffle and nothing happens] → The reason is in the log at info level. The
  Remote shows no error. Accepted (ADR 0033).
- [Such a command runs as a command until ratv refuses it] → It ends a long remote run, wakes an
  Apple TV that sleeps and waits for the command before it. Before, the check refused it first
  when it could run. Accepted (ADR 0033).
- [The error on the Remote has another cause than the 501 answer] → Task 3.3 finds it in the
  log; a fix for it is its own change.

Bounds: none new.

## Migration Plan

- Verification: the unit tests with the default features. tools/remote-sim step `unlisted`
  against a real Apple TV with an app that does not list shuffle or repeat (task 3.2, needs the
  maintainer's approval).
- Nothing to migrate: no stored data changes.

## Device results

2026-12-28, tvOS 27.3, remote-sim with the driver of this change.

- `unlisted` (tasks.md 3.2): the playing app listed neither shuffle nor repeat. The driver
  answered `shuffle` with OK in 0 ms and `repeat` with OK in 3 ms. The log had
  `shuffle not run: Not supported: The app does not support shuffle` and the same line for
  `repeat`, both at info level. The modes on the Apple TV did not change. The run had 0 warnings
  and no errors in the driver log.
- Real Remote (tasks.md 3.3), Remote 3 with the driver `0.0.4-pre05gcffc822` installed, as the
  maintainer reports it: a press of shuffle and a press of repeat did nothing and showed no
  error. No log of the presses was read. The error that the maintainer saw before this change
  was the refusal of the driver: the command was not valid for what played, and the driver
  answered it as a failure. This change removes that answer. The maintainer is not sure whether
  the Remote showed code 503 or code 501.

## Open Questions

None.
