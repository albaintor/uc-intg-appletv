**Copyright notice**
This template is based on https://github.com/dotnet/runtime/blob/main/CONTRIBUTING.md

# Contributing to `uc-intg-appletv`

You can contribute with issues and PRs. File an issue for a problem you find. Code contributions are welcome.

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

Rules for changes and tests, for people and AI agents, are in [AGENTS.md](AGENTS.md). The "Ask First" rule on device tests is for coding agents: you may test with your own Apple TV and Remote without asking.

## What is merged

Maintainers merge changes that improve the project.

Maintainers do not merge changes that only change style or make the code harder to read. A change can be reverted if it breaks something.

Contributions must also follow the other rules in this document.

## DOs and DON'Ts

Please do:

- **DO** follow the style of the file you change, even if it differs from the general guidelines.
- **DO** run the checks in [Development](docs/development.md#development) before you push, for
  example `tools/fmt-comments.sh` (needs nightly rustfmt) and `cargo clippy`.
- **DO** keep discussions focused. For a new topic, open a new issue.
- **DO** update the docs in the same commit when a change makes them wrong or adds something that
  belongs in them: the doc comments, `README.md`, `docs/ARCHITECTURE.md`, `docs/development.md`,
  `docs/device-notes.md`, `tools/remote-sim/README.md` and each other doc that the change makes
  wrong (for example this file when a check changes). ADRs, OpenSpec changes and
  `openspec/specs/` have their own rules ([docs/workflow.md](docs/workflow.md)).

Please do not:

- **DON'T** make PRs for style changes only.
- **DON'T** send big PRs without warning. Open an issue first, so we can agree on a direction before you spend a lot of time.
- **DON'T** commit code that you did not write. If you find code that fits this project, open an issue and discuss it first.
- **DON'T** change license files or headers. If you see a problem with them, open an issue.
- **DON'T** add new features without an issue and a discussion first.

## Breaking Changes

Ask in an issue before you make a breaking change. Describe breaking changes in the PR and explain
why they are needed.

## Suggested Workflow

1. Create an issue for your work.
    - You can skip this for small changes.
    - Use an existing issue on the topic if there is one.
    - Get agreement that the change is a good one.
    - Say if you plan to implement it. You can ask to be assigned to the issue.
2. Create a fork of the repository on GitHub, if you do not have one.
3. In your fork, create a branch from `main` (`git checkout -b mybranch`).
    - Use a name that shows the purpose, for example `githubhandle/bug-description` or `githubhandle/feat-issue_id`.
4. Make your changes on the branch.
    - Non-trivial work: plan a change first, see [docs/workflow.md](docs/workflow.md).
    - See [Build](docs/development.md#build) for how to build.
    - Add the changes for users to `CHANGELOG.md` under `[Unreleased]`: one short line each, in
      words that users of the Remote understand.
5. Add tests for your change, if applicable.
    - In a test that waits for something that must come, use the `until` helpers and `WAIT_LIMIT`
      from `src/test_support.rs`. A test that talks to the driver as a Remote uses `TestDriver`,
      except `tests/process.rs`, which starts the built binary.
      See [Waits in tests](#waits-in-tests).
    - Commit new files in `proptest-regressions/`. A property test that fails makes this folder
      and writes the case there, and the test runs it first after that.
6. Run the checks in [Development](docs/development.md#development).
    - All checks must pass. CI sets `RUSTFLAGS="-D warnings"`, so a compiler warning also fails
      the test and coverage steps there.
7. Commit your changes.
    - Follow [Commit Messages](#commit-messages).
8. Create a PR against the **main** branch.
    - Describe the issue or improvement, the type of change and linked issues.
    - If AI was used to write the change, say so in the PR. Whether a commit message says so is
      your choice.
    - Check that all CI checks pass.
9. Wait for feedback from the maintainers.
10. When the maintainers approve and all checks pass, the PR is merged.
    - You can delete your branch after the merge.

## Writing tests

### Allocation tests

The allocation tests (`alloc_…`) run with the other tests. They count only the allocations of the
calling thread. To add one, measure with `util::alloc_count::measure`. Set the blocks limit to the
measured value and the bytes limit about 5 % above it, because other targets and Rust versions can
allocate a little more. Each run of the measured code must do the work of one real event: when it
changes state that later runs read, change its input in each run.

### Waits in tests

A test that waits until something happens uses `test_support::until` (or `until_with`,
`until_async`, `until_async_within`) in `src/test_support.rs`.

- These helpers use `WAIT_LIMIT` as the time limit, because a loaded CI machine with coverage can
  be many times slower than a local run.
- `WAIT_LIMIT` is also used in `timeout(WAIT_LIMIT, ..)`, in `set_read_timeout(Some(WAIT_LIMIT))`,
  and as a `Duration` limit in real time given to the code under test that the test does not
  expect it to reach.
- A test without real IO in its time checks uses paused tokio time (`tokio::time::pause()` or
  `start_paused = true`).
- With paused time, each poll of the helpers moves the clock, so timers of the code under test can
  fire during the wait. Such a wait uses `until_async_within` with a bound below each timer that
  can give the same state. The other helpers fail when paused time moved faster than real time in
  the wait (not when a poll takes more than `POLL` of real time).

A fixed `sleep` in a test is only used in the classes of this table. A comment on the line of the
sleep, or on the 3 lines above it, starts with the label of the class and gives a reason.

| Class                                                                                                        | Label                                               |
|--------------------------------------------------------------------------------------------------------------|-----------------------------------------------------|
| Order steps where nothing depends on an async result. With paused time: let all ready tasks run first.       | `// Only orders the steps:`                         |
| Give time for a check that nothing more happens, after the wait for the positive part.                       | `// Time for ... that must not come` (on one line)  |
| A time that the test checks or gives to the code.                                                            | `// Part of the time check:`                        |
| No state shows the end of a step. The test then checks less when that end comes late.                        | `// No state shows this end:`                       |
| The poll step of a wait-until loop.                                                                          | `// Poll step:`                                     |
| A delay of a fake or of the code under test.                                                                 | `// Fake delay:`                                    |
| A sleep in a loop with its own limit.                                                                        | `// Own limit:`                                     |

Each limit that is not `WAIT_LIMIT` has its own value and a `// Own limit: <reason>` comment on
its line or on the 3 lines above it: a deadline, a limit in paused time, and any other limit in a
`timeout`, a read timeout or an `elapsed() >` check outside an `assert`. Such a limit is one that
the test checks, a time given to the code under test, or a limit of a fake.

Tests that talk to the driver as a Remote use `TestDriver` in `src/test_support.rs` and run in real
time.

- Only `TestDriver::remote` builds a test Remote. It gives the test Remote `WAIT_LIMIT` for each
  wait for a message. `tests/process.rs` starts the built binary, so it cannot use `TestDriver`:
  it builds its own test Remote with the same `WAIT_LIMIT`.
- `expect_silence` of the test Remote waits a fixed time. It needs the label
  `// Time for ... that must not come`, as a sleep of that class.

The test `waits_use_the_wait_limit` checks the forms that it can find, the labels of the sleeps
(not whether the class is right), and where a test Remote is built. See
`src/wait_limit_tests.rs`.

## Lock files

The repository has two lock files: `Cargo.lock` and `tools/remote-sim/Cargo.lock`.
`tools/remote-sim` is its own workspace, so `cargo update` in the root does not update its lock
file.

Run `tools/update-locks.sh` to update both. Each lock file gets only the crates it has, for
example `tools/update-locks.sh -p serde_json` or `tools/update-locks.sh serde_json`. A lock file
that has none of them is not updated. Without crates, the script updates all crates in both
files. Each crate must be in at least one lock file, else the script fails. The script accepts only
a few `cargo update` options; the comment at the top of the script lists them.

## Third-party licenses

`THIRD-PARTY-LICENSES.md` lists the licenses of the crates in the driver. The release archives
and the Docker image contain it, and CI fails when it is not up to date.
`tools/third-party-licenses.sh` writes it. The comment at the top of the script says when to run
it and how to install [cargo-about](https://github.com/EmbarkStudios/cargo-about).

## Testing with real devices

Some changes need a real Apple TV and Remote. `tools/manual_test.sh` runs the manual tests step by step. Run `tools/remote-sim` for the automatic checks; it asks on the terminal when it needs you. In your PR, say which devices and software versions you tested with.

A new or changed device test script sends each action itself when a command can do it, and logs each command with its time. A person acts only where no command can do it, and only on a cue from the script, because a person cannot time an action to the second.

Before a manual test run or a device test run, tell the person who runs it what to watch for and
when. A longer manual run uses a guided script: the script shows one step at a time and waits for
the person before it goes on.

## Commit Messages

Format commit messages like this (based on [A Note About Git Commit Messages](https://tbaggery.com/2008/04/19/a-note-about-git-commit-messages.html)):

```
Summarize change in 50 characters or less

Add more detail after the first line. Leave one blank line below the
summary and wrap all lines at 72 characters or less.

If the change fixes an issue, leave another blank line after the last
paragraph and write the issue in the format below.

Fix #42
```

Keep commits focused. Do not mix unrelated changes in one commit. Do not split one change into many small commits.

## PR - CI Process

CI runs the build, tests and checks for each PR. They must pass.

If CI fails, fix your changes or ask for help.

## PR Feedback

Maintainers and community members review PRs. Community feedback is valued. At least one maintainer reviews every PR before merge.

A review of Rust code uses the review checklist in [AGENTS.md](AGENTS.md#reviews).

Be clear and explicit in your feedback. Be patient with people who do not understand your approach at first.
