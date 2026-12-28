# ADR 0033 — Shuffle and repeat that the app does not list answer OK and are logged

|                |                                                                          |
| -------------- | ------------------------------------------------------------------------ |
| **Status**     | Accepted, supersedes part of ADR-0011 and part of ADR-0028               |
| **Supersedes** | [ADR 0011](0011-a-command-is-answered-when-the-device-accepts-it.md), only the check of shuffle and repeat before the answer (in point 1 of its decision, and the note on it under its costs); [ADR 0028](0028-a-command-without-an-apple-tv-command-answers-ok.md), only the sentence that shuffle and repeat that the app does not list stay 501 |
| **Date**       | 2026-12-28                                                               |
| **Deciders**   | uc-intg-appletv maintainers                                              |
| **Related**    | change `unlisted-shuffle-and-repeat-answer-ok`, capability `command-execution`, ADR 0014 and 0032 |

## Context

An app on the Apple TV lists the commands that it can run now. The list changes with the item
that plays. A read of the list of the Music app on tvOS 27.3.1 (2026-12-28) showed: with an album,
the list has the shuffle and repeat commands; with a station, it has neither. ratv does not send
shuffle or repeat that the list does not have.

ADR 0011 made the driver check the list before the answer and refuse such a command, and ADR 0028
kept code 501 for it. The Remote shows each answer that is not OK as an error that the user must
close. The media player of the Remote always has its shuffle and repeat buttons, so a press while
a station plays showed this error. The user can do nothing about it: the item has no shuffle and
no repeat.

Reason: the maintainer chose on 2026-12-28 that a press of shuffle or repeat shows no error when
the app or the item that plays does not have the command.

## Decision

**Shuffle and repeat that the app does not list are accepted, are not sent to the Apple TV and
are logged at info level.** The driver has no check of the command list before the answer. ratv
refuses the command when it runs, and the log line is
`[<name>] <command> not run: Not supported: The app does not support shuffle`, or with `repeat`
at its end. `<command>` is the command of the Remote. The same holds for the shuffle and repeat
selects, where it is the select command, for example `select_option`.

The media player keeps its `shuffle` and `repeat` features, whatever the app lists. The feature
list does not change while the driver runs, as for the volume features (ADR 0032).

The rest of ADR 0011 and ADR 0028 stays in force.

Alternatives considered:

- **Keep the check and answer OK from it.** Rejected by the maintainer: more code, a pass over
  the actions of each command and a read of the command list for shuffle and repeat, for a case
  that the run handles already when another command waits or runs.
- **Remove the `shuffle` and `repeat` features while the app does not list the commands.**
  Rejected: a test with the volume features showed a wrong volume slider on the Remote after a
  change of the feature list.

## Consequences

**Positive**

- A press of shuffle or repeat while a station plays shows no error on the Remote.
- One path for these commands: the run decides, with the list of the moment it runs.
- No pass over the actions of each command, and no read of the command list for shuffle and
  repeat, before the answer.

**Negative / costs**

- The buttons stay on the Remote and do nothing while the app does not list the commands. The
  reason is only in the log.
- Such a command is a command like any other until ratv refuses it: it ends a long remote run,
  wakes an Apple TV that sleeps, and waits for the command before it.
