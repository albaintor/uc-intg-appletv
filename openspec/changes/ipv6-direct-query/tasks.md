# Tasks

Rules for all phases: run no cargo command while code is still edited; run the checks once when
the edits of a phase are done. Make no new target folder.

## 1. The direct query

- [x] 1.1 `src/device/discovery.rs`: `ask_host` sets the host as the only target and binds `[::]:0` for an IPv6 host; `scan_apple_tvs` and `find` use it
- [x] 1.2 `src/device/discovery.rs`: `scan_address` gives an empty list for each error of an IPv6 host
- [x] 1.3 Unit tests: `ask_host` (IPv4, IPv4-mapped, global IPv6, link-local IPv6) and `gives_empty_list` (which error ends the search)

## 2. Docs and checks

Phase 2 depends on phase 1.

- [x] 2.1 `docs/ARCHITECTURE.md`: the discovery text names the IPv6 socket
- [x] 2.2 `CHANGELOG.md`: one line under `## [Unreleased]`, `### Fixed`
- [x] 2.3 Run `openspec validate --changes --strict --no-interactive` and `openspec validate --specs --strict --no-interactive` with the pinned CLI and `OPENSPEC_TELEMETRY=0`
- [x] 2.4 Run the full check set of README.md, Development, once

## 3. Device run

Phase 3 depends on phase 2 and needs the approval of the maintainer for the run.

- [x] 3.1 Search with a global IPv6 address of an Apple TV: the log has no `no answer from <address>, scanning the network`, and the Apple TV is listed. Note how long the direct query took and the source address of the answer. Write the result into design.md

## Workflow follow-up

- Archive in its own commit after task 3.1.
