# Design

## Context

Current State Analysis, measured at commit `df14c7c`. See proposal.md - Why for the motivation.

The driver, `src/device/discovery.rs`:

- `scan_apple_tvs` (`:23-43`) with an address sets `targets` to that host (`:32-33`) and keeps
  the default `bind`. When the host does not answer, the multicast scan follows and keeps the
  devices that have the address.
- `scan_address` (`:45-55`) turns an error that is not `network_down` into an empty list. Its
  comment says that the scan socket cannot send to some addresses, for example IPv6.
- `find` (`:61-84`) asks the stored address of a configured Apple TV in the same way, for 2 s.
- `network_down` (`src/errors.rs:17-27`) is true for the error kinds `NetworkDown` and
  `NetworkUnreachable`. `scan_address` returns such an error, and `find` passes it on to the
  connect. The connect tries again every 50 ms when ratv `Error::is_network_down` is true for
  the error (`src/device/actor/connect.rs:174`; `openspec/specs/device-connection/spec.md`, "A
  network that is not ready is tried again every 50 ms").

ratv at `22809b4`, `crates/ratv/src/discovery.rs` (source read for this change):

- `ScanOptions::bind` (`:52-58`) is the local address of the scan socket. The default is
  `0.0.0.0:0`. A socket at `[::]:0` sends to IPv6 targets, and to IPv4 targets if the system
  allows it (`bind`, `:235-248`).
- A target that cannot be sent to, for example `fe80::` without a scope id, keeps the scan open
  until the timeout (`:45-51`). When every send failed, the scan fails with the last send error.

Not known: whether an Apple TV answers a direct mDNS query to a global IPv6 address. The ratv
rustdoc of `scan` says that a global IPv6 target works. No device run is known.

## Goals / Non-Goals

Goals: an IPv6 address that is not link-local gets a direct query that can reach the host.

Non-Goals: a direct query to a link-local IPv6 address (it needs the scope id of an interface);
a multicast scan over IPv6; a change of the address that is stored.

## Decisions

### 1. An IPv6 host is asked from a socket at `[::]:0`

`ask_host` builds the options of a direct query: the host as the only target, and `bind` at
`[::]:0` when the host is an IPv6 address. Both callers use it. An IPv4-mapped IPv6 address
counts as IPv4 and keeps the IPv4 socket, which ratv sends to as IPv4.

Alternative, not taken: always bind `[::]:0`. A system that does not allow IPv4 on an IPv6
socket would then lose the direct query to an IPv4 address.

### 2. No error of an IPv6 direct query ends the search

`scan_address` gives an empty list for each error when the host is an IPv6 address
(`gives_empty_list`). A computer
without an IPv6 route fails the send with "network unreachable", which `network_down` takes for
a network that is down. The IPv4 network can still work, so the multicast scan must follow. A
network that is really down fails the multicast scan, which reports it.

### Bounds

None new. The direct query has the time limits that exist: 3 s in a setup search, 2 s for a
configured Apple TV.

## Risks / Trade-offs

- [The Apple TV does not answer a direct query over IPv6] → The multicast scan follows, as
  today. The device run of phase 3 shows it.
- [The computer has no IPv6] → The bind fails at once, or the send fails and the query ends at
  its time limit; the error gives an empty list and the multicast scan follows.
- [The Apple TV answers from another of its IPv6 addresses] → ratv does not count the host as
  answered, so the query runs to its time limit (3 s or 2 s) and still returns the Apple TV.
  Not seen on a device; the device run of phase 3 notes the time and the source address.

Failure Mode Analysis (the search for the Apple TV):

- [An IPv6 host does not answer in time] → empty list, then the multicast scan.
- [A link-local IPv6 address] → the send fails, the query ends at its time limit with an error,
  then the multicast scan. Same as before this change.
- [The network is down] → the direct query to an IPv6 host gives an empty list; the multicast
  scan fails with the network error, and the connect tries again every 50 ms as before.

## Migration Plan

Verification target: a unit test of `ask_host` (IPv4, IPv4-mapped, global IPv6 and link-local
IPv6) and one of `gives_empty_list` (which error ends the search); the full check set of README.md, Development; one device run with a global IPv6 address
of an Apple TV (tasks.md, phase 3). No stored data changes.

## Open Questions

None.

## Device runs

remote-sim step `setup_search` on 2026-12-27, tvOS 27.3, with a global IPv6 address of the
Apple TV typed into the setup, two runs:

- The Apple TV was found and the PIN page came 110 ms and 102 ms after the address.
- The driver log has no `no answer from <address>, scanning the network`.
- The direct query took 12 ms in the first run. In the second run, with the ratv discovery
  log on, the answer came 5 ms after the start of the search.
- The source address of the answer was the address that was asked, port 5353. The case "the
  Apple TV answers from another of its IPv6 addresses" was not seen.
- The pairing then used the IPv4 address of the Apple TV from the answer.

