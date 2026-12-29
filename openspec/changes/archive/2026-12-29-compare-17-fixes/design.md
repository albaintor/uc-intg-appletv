# Design

## Context

Current State Analysis, measured at commit `a2b02a7`. See proposal.md - Why for the motivation.

- `check_support` (`src/device/commands.rs:333-346`) refuses `Call::PlaybackRate`, `Call::Repeat`
  and `Call::Shuffle` when the command list of the snapshot is empty, with the error
  `Nothing is playing: <name> is not available`. It runs when the call is planned
  (`src/device/commands.rs:237`), after the answer to the Remote, so the error is only logged.
- The command list of the snapshot comes from MRP. It is empty before the first MRP update and
  on a connection without MRP. It is cleared when Companion reports a new item
  (`src/device/state.rs:675`); the next MRP update fills it again. ADR 0035 names the case of an
  app that never sends a command list.
- `app_icons_walked` (`src/device/actor/app_icons.rs:211-239`) starts the next read at once only
  in its `Ok` arm (`:216`). The `Err` arm keeps the changed list for the next app list read
  (`:236`).

## Goals / Non-Goals

- Goal: the log text and the specs say what the code does.
- Non-goal: a change of when the driver refuses. To send shuffle or repeat without a command
  list is a new behavior for a case that no test device has shown (ADR 0019).

## Decisions

### 1. The error text names the empty command list

The text is `No command list from the Apple TV: <name> is not available`, with the same names
(`repeat`, `shuffle`, `playback speed`). It is true in each case in which the list is empty,
also while MRP has sent no list.

### 2. The spec of the app icons follows the code

Only the requirement text changes. Its scenario "The app list changes during a read" already
says "ends without an error".

## Risks / Trade-offs

- ADR 0035 quotes the text `Nothing is playing: shuffle is not available` in its consequences.
  An accepted ADR is not edited. Its decision does not depend on the text.
- A person who looks for the old text in a log does not find it. The text is in no doc for
  users.

## Migration Plan

None: no stored data and no API changes. No feature flag. Verification: the unit tests with
the default features. No device run.

## Open Questions

None.
