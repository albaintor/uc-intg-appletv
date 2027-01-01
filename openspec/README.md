# OpenSpec

New here? Start with [docs/workflow.md](../docs/workflow.md).

This project plans non-trivial work with [OpenSpec](https://openspec.dev), a small workflow for
spec-driven development with coding agents: agree on _what_ and _why_ before you write code.
Project and docs: <https://openspec.dev> · <https://github.com/Fission-AI/OpenSpec>.

## What lives here

- **`changes/`** — open change proposals, each a folder of artifacts
  (`proposal → specs → design → adr → tasks`). A completed change is archived into
  `changes/archive/`.
- **`specs/`** — the living capability specs of the driver. They are the reference for what the
  driver does. Archiving a change merges its spec deltas into them. In the specs, changes and
  ADRs, "the library" is the UC Rust integration library
  ([`ucr-integration`](https://github.com/unfoldedcircle/integration-rust-sdk)), which the driver
  is built on. [The specs](#the-specs) lists them.
- **`schemas/spec-driven-with-adr/`** — the project's own copy of the workflow schema (from
  [intent-driven-dev/openspec-schemas](https://github.com/intent-driven-dev/openspec-schemas)).
  Its [README.md](schemas/spec-driven-with-adr/README.md) is the README of the upstream schema.
- **`config.yaml`** — project context and per-artifact rules (bounds, failure modes, device tests,
  verification), injected into every artifact so authors (human or agent) share the same
  conventions.

Outside this folder:

- **[`docs/adr/`](../docs/adr/README.md)** — the durable Architecture Decision Records (ADRs).
  An ADR is immutable: supersede it, never edit it.

## The specs

`specs/` has one folder per capability, 19 in all. Each `spec.md` starts with a `## Purpose` and
then lists the requirements with their scenarios. The terms that the specs use are explained in
[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md#terms). When a change that adds
a capability is archived, add its row to the tables here and update the count.

### Entities

| Spec | What it covers |
| --- | --- |
| [entity-model](specs/entity-model/spec.md) | Which entities the driver offers for each configured Apple TV, how their ids and names are formed, and in which order a Remote gets them |
| [media-player](specs/media-player/spec.md) | The media player entity: its features and simple commands, the attributes it reports, how its commands map to the Apple TV, and media browsing and play media |
| [media-artwork](specs/media-artwork/spec.md) | Which image the media player shows for the current item, where the image comes from, and how the driver keeps and serves images that the Apple TV sends without a URL |
| [media-position](specs/media-position/spec.md) | How the driver reports the playback position and the length of the media player |
| [remote-entity](specs/remote-entity/spec.md) | The remote entity: its features, buttons, UI page and state, the command names it takes in `send_cmd` and `send_cmd_sequence`, and the limits of a button run |
| [selects-and-sensors](specs/selects-and-sensors/spec.md) | The options, the current option and the commands of the select entities, and the values of the sensor entities |
| [siri-voice](specs/siri-voice/spec.md) | Siri with the voice button of the Remote: the voice assistant entity, how the audio reaches Siri, the limits of a session, and the errors |

### Commands

| Spec | What it covers |
| --- | --- |
| [command-execution](specs/command-execution/spec.md) | How the driver takes an entity command from a Remote, answers it, and runs it on the Apple TV: the answer, the order, the limits and the error codes |
| [press-and-hold](specs/press-and-hold/spec.md) | How a held button of the remote entity or the media player acts on the Apple TV when press-and-hold is on, and how a held key or a fast forward or rewind ends |

### Connection

| Spec | What it covers |
| --- | --- |
| [device-connection](specs/device-connection/spec.md) | The connection to each Apple TV: how the driver connects with Companion and MRP, how it connects again after a loss, and which status it keeps |
| [device-discovery](specs/device-discovery/spec.md) | How the driver finds the Apple TVs on the network, for the setup and for a configured device that must be found again |
| [remote-presence](specs/remote-presence/spec.md) | An Apple TV is connected while a Remote uses it, and the connection shows on the Remote as the availability of the entities |
| [device-state-sync](specs/device-state-sync/spec.md) | How the state of each Apple TV comes to the Remote: what changes are sent and when, when the driver reads the state again, and how an old item is cleared |

### Setup and configuration

| Spec | What it covers |
| --- | --- |
| [setup-flow](specs/setup-flow/spec.md) | The setup pages of the Remote: add, pair, configure, pair again and remove Apple TVs, with a text at each failure |
| [setup-backup-restore](specs/setup-backup-restore/spec.md) | A copy of the configured Apple TVs with their pairing keys that a user can put back later, without a new pairing |
| [device-store](specs/device-store/spec.md) | How the configured Apple TVs and their pairing keys are kept across restarts, and the file with the lists of each device |

### Runtime

| Spec | What it covers |
| --- | --- |
| [driver-runtime](specs/driver-runtime/spec.md) | How the driver starts and stops, reads its settings, runs one device actor and one link for each configured Apple TV, and limits what a panic can break |
| [logging-and-diagnostics](specs/logging-and-diagnostics/spec.md) | The log on a terminal and in the journal of the Remote, with a level that the user can raise from the setup, and that never shows secrets |

### Build and release

| Spec | What it covers |
| --- | --- |
| [packaging-and-release](specs/packaging-and-release/spec.md) | The archive that a Remote installs, the binaries for computers and the Docker image, each with its version and licenses, and the release from a tag on `main` |

### Where is ...?

Some topics are spread over several specs:

- **AirPlay password:** the setup pages and the mark in the setup in
  [setup-flow](specs/setup-flow/spec.md), when the password is sent and what a refused password
  does to the connects in [device-connection](specs/device-connection/spec.md), how it is stored
  in [device-store](specs/device-store/spec.md), that it is not logged in
  [logging-and-diagnostics](specs/logging-and-diagnostics/spec.md).
- **Home-only access (_Allow Access_ of the Apple TV):** the setup texts and the mark in
  [setup-flow](specs/setup-flow/spec.md), what a refusal does to the connects in
  [device-connection](specs/device-connection/spec.md).
- **Press-and-hold:** what a held button does in [press-and-hold](specs/press-and-hold/spec.md),
  the switch `UC_PRESS_AND_HOLD` in [driver-runtime](specs/driver-runtime/spec.md), the feature
  of the media player in [media-player](specs/media-player/spec.md), the `hold` parameter and
  the name `stop_send` in `send_cmd` in [remote-entity](specs/remote-entity/spec.md).
- **Shuffle and repeat:** the features, commands and attributes of the media player in
  [media-player](specs/media-player/spec.md), the selects in
  [selects-and-sensors](specs/selects-and-sensors/spec.md), the answer to a command that the app
  does not list in [command-execution](specs/command-execution/spec.md).
- **Volume:** the volume commands, attributes and features of the media player in
  [media-player](specs/media-player/spec.md), the _Volume control_ sensor and the audio output
  select in [selects-and-sensors](specs/selects-and-sensors/spec.md).
- **A sleeping Apple TV:** the wake before a command in
  [command-execution](specs/command-execution/spec.md), the wake for Siri in
  [siri-voice](specs/siri-voice/spec.md), what is cleared while the Apple TV sleeps in
  [media-player](specs/media-player/spec.md), what is cleared and read again at a wake in
  [device-state-sync](specs/device-state-sync/spec.md), the position in
  [media-position](specs/media-position/spec.md), the held Back and Home ends in
  [press-and-hold](specs/press-and-hold/spec.md).
- **Standby of the Remote:** when a device connects and disconnects in
  [remote-presence](specs/remote-presence/spec.md), the changes that a Remote gets when it
  leaves standby in [device-state-sync](specs/device-state-sync/spec.md), the position after
  standby in [media-position](specs/media-position/spec.md), the commands around a standby in
  [command-execution](specs/command-execution/spec.md), the stop of a connect at a standby in
  [device-connection](specs/device-connection/spec.md).
- **Availability of the entities:** the connection status of an Apple TV in
  [device-connection](specs/device-connection/spec.md), how the status sets the availability in
  [remote-presence](specs/remote-presence/spec.md), the state of the selects and sensors in
  [selects-and-sensors](specs/selects-and-sensors/spec.md).

## Working on it

**Reading needs nothing** — it is all Markdown. **Authoring** needs Node 22.20+ and the CLI:

```shell
npx @fission-ai/openspec@2.4.1 new change <slug>      # start a change (or /openspec-propose)
npx @fission-ai/openspec@2.4.1 status --change <slug> # which artifacts are done
npx @fission-ai/openspec@2.4.1 archive <change>       # on completion (or /openspec-archive-change)
npx @fission-ai/openspec@2.4.1 init --tools <tool> --scope project   # skills (untracked)
```

Set `OPENSPEC_TELEMETRY=0` to send no usage statistics. The validate commands that CI runs are in
[docs/development.md, Development](../docs/development.md#development).

## Validation

`--strict` turns warnings into failures. Two of them matter when writing a requirement: its
description (the text between `### Requirement:` and its first scenario) is at most 500 characters,
and every scenario has a WHEN or GIVEN step and a THEN step. CI validates the open changes and the
living specs with `--strict`. It also validates the workflow schema
(`schema validate spec-driven-with-adr`).

## Updating the workflow schema to a new OpenSpec release

`schemas/spec-driven-with-adr/` is a copy. It comes from the community schema in
[intent-driven-dev/openspec-schemas](https://github.com/intent-driven-dev/openspec-schemas), which
is OpenSpec's built-in `spec-driven` schema plus an `adr` step. The CLI reads the copy, so what
OpenSpec changes in the instructions and templates of its built-in schema never reaches this
project by itself: updating the CLI or regenerating the skills does not change them, because the
skills fetch their instructions from the copy. Only the validation follows the CLI.

The CLI is pinned: every command in this repository names the same version, so a new OpenSpec
release changes nothing until it is adopted on purpose. On every push to `main` or pull request
that touches a Markdown file, `.gitignore`, a file in `tools/` or a workflow, the "OpenSpec
version" workflow checks that all commands name the same version. It also fails once a week while
OpenSpec has a newer release, with the steps to adopt it in its job summary
(`python3 tools/openspec-version.py --latest` runs the same check locally). To adopt a release,
read its release notes, compare the copy with its built-in `spec-driven` schema, and then change
the version:

1. `npx @fission-ai/openspec@<new version> schema which spec-driven` prints where the built-in
   schema of that release is. Compare its `schema.yaml` and `templates/` with the copy. The copy has
   an extra `adr` artifact; its other artifacts follow the built-in ones.
2. Port what this project needs into the matching artifact of the copy. A rule the project wants
   whatever the schema says goes into `config.yaml` (`rules`) instead, where a re-sync cannot
   overwrite it.
3. Check the community schema for changes to the `adr` step as well.
4. Keep the local edit: ADRs live in `docs/adr/`, where the community schema writes `<repo>/adr/`.
   Keep the `LICENSE` file of the copy as well: it holds the license notices of both sources.
   Keep the note at the top of the `README.md` of the copy.
5. Change the version in every command: `python3 tools/openspec-version.py --set <new version>`.
   Regenerate your local skills with the new version as well.
6. Check the result with the new version (each command with
   `npx @fission-ai/openspec@<new version>`, as step 1 shows):
   `schema validate spec-driven-with-adr` passes; `instructions <artifact> --change <change>`
   (with no open change, start a scratch change with `new change <slug>` and delete it after)
   shows the expected text and no "could not parse" warning for `config.yaml` (a `config.yaml` the
   CLI cannot parse is ignored with nothing but that warning); `validate --changes --strict` and
   `validate --specs --strict` pass.
7. Update the version in the last paragraph of this section.

The copy currently matches the built-in `spec-driven` schema of OpenSpec 2.4.1 (unchanged since
2.3.0), plus the `adr` step and the ADR paragraphs of the proposal, design and tasks steps.
