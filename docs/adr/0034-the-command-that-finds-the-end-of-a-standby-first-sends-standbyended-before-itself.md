# ADR 0034 — The command that finds the end of a standby first sends `StandbyEnded` before itself

|                |                                                                          |
| -------------- | ------------------------------------------------------------------------ |
| **Status**     | Accepted                                                                 |
| **Supersedes** | — (none)                                                                 |
| **Date**       | 2026-12-29                                                               |
| **Deciders**   | uc-intg-appletv maintainers                                              |
| **Related**    | change `the-wake-press-follows-the-standby-end`, capability `command-execution`, ADR 0003, ADR 0008 |

## Context

A driver that runs on the Remote is suspended with it. When it goes on, it can find
`enter_standby`, `exit_standby` and the command of the press that woke the Remote at once. The
link then sends one message `StandbyEnded` to the device actor. The actor ends each long remote
run that has started to send, and a kept hold whose run started.

The command handler and the link run as two tasks, and nothing orders their messages to the
actor. The library knows the release and the wake before it gives the command to the handler,
but the link often looks later than the handler. When the command comes first and its run has
started, the `StandbyEnded` of the link ends it after its first step: a repeat, a sequence or a
held button that wakes the Remote loses its steps after the first. A test of the link with the
real command handler showed this order. The same code shape lost the steps on a Denon receiver
in its first device test.

## Decision

**The first that finds the end of the standby, the link or a command handler, sends
`StandbyEnded`, and a handler sends it before its command.**

1. The link and the command handlers of an Apple TV share a release gate. The gate has its own
   count of the releases of the device (`Wanted::released`), apart from the counts of the link.
2. A command handler holds the gate while it queues its command. When the gate has a release
   and the device is wanted, the handler takes the release and queues `StandbyEnded` before the
   command. A command that is refused before it is sent does not look at the gate.
3. The link sends `StandbyEnded` only when the gate still has the release, and while it holds
   the gate. So the actor gets one `StandbyEnded` for a standby with its end, and no command
   from after the wake comes before it.
4. A handler takes no release while the device is not wanted. While the standby goes on, the
   release stays in the gate. If the link looks first, it sends `Disconnect` from its own count
   (point 5). If a wake comes first, the first handler after it, or the link, finds the release.
5. The link takes the releases of the gate as seen when it sends `Disconnect`, and at a wake
   while it has no open `Connect`, which is also its start.

Alternatives considered:

- **The actor holds each command back for a short time after a wake.** Rejected: a new time
  bound, and each press after a wake is late by it.
- **The actor does not end a run that is younger than a short time.** Rejected: a new bound,
  and the clock of the driver may not count the suspend.
- **A standby number in the command and in `StandbyEnded`, so that the actor ends only older
  runs.** Rejected: the handler still needs a shared value to know of a pending release, and the
  actor gets more code on the stop and hold paths.
- **The link forwards the commands, so that one task orders both.** Rejected: each command gets
  one more channel hop and waits while the link waits for the library.
- **`ucr-integration` orders the release before the command.** Rejected: the driver can order the
  two with what the library gives.

## Consequences

**Positive**

- A repeat, a sequence or a held button that wakes the Remote is sent in full, also when the
  Apple TV is still connected.
- The device actor does not change: it gets the same messages, in an order that it handles.

**Negative / costs**

- Each command takes one lock that nothing else holds at that time and reads the use of the
  device once. It allocates nothing.
- A command from before the standby whose handler runs after the wake also gets `StandbyEnded`
  before it, and is sent in full, as a command that waits in the actor is.
- A handler can send `StandbyEnded` before the link has an open `Connect`, for example before the
  start of a new link after a panic. The actor then ends the runs that send and starts a connect,
  as for `Connect`, and the `Connect` of the link follows.
- The link and the handlers share one more value, and each new place of the link that sends
  `Connect`, `Disconnect` or `StandbyEnded` has to say what it does with the gate.
