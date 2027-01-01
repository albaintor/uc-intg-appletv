# AGENTS.md

Rules for people and AI agents that change this repository, the Apple TV integration driver for
the Unfolded Circle Remote Two/3. `CLAUDE.md` links to this file; edit `AGENTS.md` only.
Read [README.md](README.md), [CONTRIBUTING.md](CONTRIBUTING.md),
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/workflow.md](docs/workflow.md) and the project
context in [openspec/config.yaml](openspec/config.yaml) first. The durable decisions are in
[docs/adr/](docs/adr/README.md).

## Rules & Boundaries

### Working with the user

These rules are for work with AI agents.

- Do only what was asked; questions get answers, not edits. Be brief. Say so when you think the
  user is wrong.
- Commit, push or open a pull request only when asked.
- Run the checks of a piece of work in the checkout that holds it.
- Flag real risks. When the user has decided, follow the decision.
- Report results as they are, including failed or skipped checks.

### Always

- Keep changes small, focused, and traceable to a single feature, bug, or explicit request.
- Match the existing code style. The lints in `Cargo.toml` and `clippy.toml` must pass.
- Keep performance high and allocations low. A change on a hot path keeps its allocation tests
  passing (the tests with `alloc_` in their name).
- Use `ucr-integration` and `ratv` first
  ([ADR 0002](docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md),
  [ADR 0004](docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md)); a change that belongs in a
  library is reported, not built in the driver, unless the user asks for a workaround in the
  driver.
- Run the check commands in [docs/development.md](docs/development.md#development) (not its
  install lines) before you say that code work is ready.
- Add a line under `## [Unreleased]` in `CHANGELOG.md` for a change that users notice, in the
  same commit: one short line, in words that users of the Remote understand.
- Update the docs in the same commit when a change makes them wrong or adds something that
  belongs in them: the doc comments, `README.md`, `docs/ARCHITECTURE.md`, `docs/development.md`,
  `docs/device-notes.md`, `tools/remote-sim/README.md` and each other doc that the change makes
  wrong (for example `CONTRIBUTING.md` when a check changes). ADRs, OpenSpec changes and
  `openspec/specs/` have their own rules ([docs/workflow.md](docs/workflow.md)).
- Follow
  [ADR 0019](docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md) for a
  fix for an Apple TV or tvOS case.
- Write code, comments, docs, issues, pull request texts and reviews in short, simple American
  English. Comments describe the code as it is; they never refer to chats or to earlier versions
  of the code.
- In issues, pull request texts and reviews, start each point with what goes wrong and why, then
  the ask. Write each paragraph of them as one line: GitHub wraps the text.
- Use modern language features that `rust-version` in `Cargo.toml` allows.
- Make one commit per logical change. [Commit Messages](CONTRIBUTING.md#commit-messages) has the
  form of the message.
- A pull request says so when AI was used to write the change. Whether a commit message says so
  is the choice of the developer.
- When the work is done, delete what you made for it: scratch clones, temporary probe files,
  helper scripts, temporary target folders, finished worktrees. Delete only what you made.
- Test what the driver decides. Do not test again what `ucr-integration` or `ratv` do; their own
  tests cover it.

### Ask First

- New crates and dependencies. Name the license.
- Large refactors or changes that touch many modules.
- Breaking changes for users (`config.json`, backups, entity ids, simple command names). Describe
  them in the pull request and explain why they are needed
  ([CONTRIBUTING.md](CONTRIBUTING.md#breaking-changes)).
- Any contact with a real Apple TV or a real Remote: a run of `tools/remote-sim` or
  `tools/manual_test.sh`, a run of the driver against one, or any other connect, command or
  pairing. A run changes the power and the playback of the Apple TV, and each pairing command adds
  a paired device on it.

### Never

- Introduce dependencies with licenses that `deny.toml` does not allow.
- Run a step that can lock the Apple TV without its opt-in option:
  [`--siri-hold`](tools/remote-sim/README.md#siri-checks) can leave the Apple TV blocked, and
  [`--wrong-password`](tools/remote-sim/README.md#airplay-password) sends wrong AirPlay
  passwords, which can lock the password check of the Apple TV.
- Put IP addresses, device names or other details of a test setup into tracked files.
- Enable the `sensitive-logs` feature in a build that is released (release archive, Docker image),
  or share a log made with it.
- Edit an accepted ADR; supersede it with a new one instead.
- Put a link to a session of a coding agent, or the id of one, into a commit message, a pull
  request or a comment.

### Reviews

The first rule, the review checklist, and the last rule, the stop rule, are for every review. The
other rules are for work with AI agents; for a contributor, the review of the pull request is
the review.

- Review Rust code for: bugs, inconsistencies (docs and comments against code, parallel code
  paths), edge cases, whether fuzzing is needed or a fuzz target needs an update, APIs that are
  hard to use, performance and allocations. Read the full diff, tests included. Report each point,
  also a point with no findings. This covers driver code, tests and fake devices. A change to a
  test tool gets the smaller review in [Tests and test tools](#tests-and-test-tools).
- Get a review before you offer a commit. After each fix round, get a full review again, until a
  full review finds nothing new. Each review is done by a reviewer who did not write the change.
  When the same kind of finding comes again, find and fix its cause. A change that only touches
  a test tool gets one review and no more rounds.
- A reviewer changes no file and runs no build or test. The reviewer checks each finding against
  the spec and the code before reporting it.
- Reviews of ADRs, docs and specs have a
  [stop rule](docs/workflow.md#reviews-of-adrs-docs-and-specs).

### Checks

These rules are for work with AI agents. For a contributor, step 6 of the
[Suggested Workflow](CONTRIBUTING.md#suggested-workflow) has the checks.

- Do not run cargo build, test or clippy while code is still being edited. During review rounds,
  run only the checks for what changed. Run the full check set
  ([docs/development.md](docs/development.md#development)) once, after a full review finds
  nothing new. A failure there starts one more fix round.
- Build with the dev profile. Use a release build only when the result depends on it. Run the
  touched tests in one call per crate.
- A change that only touches comments or docs needs no build or test run, except for the checks
  in this table. Run the checks of each row that applies. The commands are in
  [docs/development.md](docs/development.md#development).

  | The change touches | Run |
  | --- | --- |
  | A `.md` file | `python3 tools/openspec-version.py` |
  | `CHANGELOG.md` | `tools/release.sh --check-notes` |
  | A file under `openspec/` | The OpenSpec validate commands |
  | A comment in a `.rs` file | `tools/fmt-comments.sh --check` (the wrap), `cargo clippy` and `cargo doc` (the lints and the links of doc comments) |
  | A comment in test code | `cargo test`: `waits_use_the_wait_limit` checks the labels of waits |
  | The header comment of a `.rs` file | `tools/spdx-check.sh` |
- A git worktree uses the target folder of the main checkout (`CARGO_TARGET_DIR`).

---

## Tests and test tools

- Treat `tools/remote-sim`, `tools/manual_test.sh` and other test scripts and probes as test tools,
  not production code: they get no edge-case hardening and no review rounds of their own. A review
  of a change to them checks that they still test the driver behavior and that their device safety
  guards still hold, for example that a step that can lock the Apple TV runs only with its opt-in
  option (`--siri-hold` and `--wrong-password` in tools/remote-sim/README.md). Tests and fake
  devices are reviewed like driver code.
- A new or changed device test script sends each action itself when a command can do it, and logs
  each command with its time. A person acts only where no command can do it, and only on a cue from
  the script, because a person cannot time an action to the second.

---

## Specification workflow

Non-trivial work is planned as an **OpenSpec change** under
[`openspec/changes/<slug>/`](openspec/README.md) before it is implemented. Read
[docs/workflow.md](docs/workflow.md) before creating one.

- **Implementing a change:** read its `proposal.md`, `design.md`, `specs/**/spec.md`, `adr.md` and
  `tasks.md` in full first, and the ADRs in [docs/adr/](docs/adr/README.md). Work through `tasks.md`
  in order and do not exceed its scope. Re-verify every `file:line` reference in `design.md`
  against the current source.
- **Blocked?** If an Open Question in `design.md` blocks you, or an approval a task needs is
  missing, stop and report it. When the code must differ from the artifacts, change the artifacts
  in the same pull request; do not only change the code.
- **Do not archive a change in its implementation pull request.** Archiving happens after the
  merge to `main`: it merges the requirements into the living specs under `openspec/specs/`.
- **Durable decisions** become new, immutable ADRs in [docs/adr/](docs/adr/README.md). Anything
  narrower belongs in the change's `design.md`.
- **Authoring needs Node 22.20+** and the pinned CLI (`npx @fission-ai/openspec@2.4.1`). The skills
  for a coding agent are installed per developer
  (`npx @fission-ai/openspec@2.4.1 init --tools <tool> --scope project`) and are not tracked.

`openspec/config.yaml` holds the project's conventions and the CLI injects them into every
artifact.

---

## General Engineering Rules

### Think Before Coding

- State your assumptions. If uncertain, ask.
- Check a claim before you state it or act on it, also a claim from another agent, a README or a
  doc. Until then, mark it as "not checked" and name its source.
- If there are several readings of a request, present them; do not pick one silently.
- If a simpler approach exists, say so and propose it.

### Simplicity First

- No features beyond what was requested.
- No abstractions for single-use code.
- No options or configuration that were not requested.

### Surgical Changes

- Touch only what the request needs. Do not change nearby code, comments, or formatting.
- Do not refactor code that works.
- Report a problem that you find outside the request; do not fix it unless asked.
- Never remove a comment unless what it says is resolved.
- Remove imports, variables, or functions that **your** changes made unused. Mention other unused
  code in the pull request; do not delete it unless asked.
